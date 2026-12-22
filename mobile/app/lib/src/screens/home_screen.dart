import 'package:flutter/material.dart';
import 'package:just_audio/just_audio.dart';

import '../../audio_handler.dart';
import '../backend/music_backend.dart';
import '../theme.dart';
import '../widgets/empty_state.dart';
import '../widgets/search_field.dart';
import '../widgets/section_label.dart';
import '../widgets/track_tile.dart';
import '../widgets/transport_bar.dart';
import 'library_screen.dart';
import 'player_screen.dart';
import 'settings_screen.dart';

/// Root screen: search, results and the persistent transport.
///
/// Search and playback still call [MusicBackend] exactly as before; this file
/// only decides what each state looks like and how it adapts to width.
class HomeScreen extends StatefulWidget {
  const HomeScreen({
    super.key,
    required this.backend,
    this.audioHandler,
    required this.theme,
    required this.onThemeChanged,
  });

  final MusicBackend backend;
  final RustSoundAudioHandler? audioHandler;
  final AppTheme theme;
  final ValueChanged<AppTheme> onThemeChanged;

  @override
  State<HomeScreen> createState() => _HomeScreenState();
}

enum _Destination { player, library, settings }

/// What the results area is showing.
///
/// A single enum replaces the old free-form status string so "loading" can
/// never be rendered as "no results" (the old code showed an empty list while
/// the request was still running).
enum _SearchPhase { idle, loading, results, empty, error }

class _HomeScreenState extends State<HomeScreen> {
  final _query = TextEditingController();
  final _searchFocus = FocusNode();

  List<Track> _results = const [];
  Track? _current;
  bool _playing = false;
  _SearchPhase _phase = _SearchPhase.idle;
  String _submittedQuery = '';
  String? _searchError;
  String? _playbackNotice;

  // Created on first use so widget tests never touch platform channels.
  AudioPlayer? _localPlayer;

  AudioPlayer get _player =>
      widget.audioHandler?.player ?? (_localPlayer ??= AudioPlayer());

  @override
  void dispose() {
    _query.dispose();
    _searchFocus.dispose();
    _localPlayer?.dispose();
    super.dispose();
  }

  Future<void> _togglePlay() async {
    if (_current == null) return;
    final player = _player;
    if (player.playing) {
      await player.pause();
      if (mounted) setState(() => _playing = false);
      return;
    }
    try {
      final url = await widget.backend.resolveStream(_current!.id);
      if (url == null) {
        // Demo backend: local tone so the transport remains testable.
        if (player.audioSource == null) {
          await player.setAsset('assets/tone.wav');
        }
      } else {
        await player.setUrl(url);
      }
      await player.play();
      if (mounted) {
        setState(() {
          _playing = true;
          _playbackNotice = null;
        });
      }
    } catch (error) {
      if (!mounted) return;
      setState(() => _playbackNotice = 'Falha ao resolver o stream: $error');
    }
  }

  /// Searches [rawQuery] or whatever is typed. Retry passes the last query so
  /// the error state still works after the field was cleared.
  Future<void> _search([String? rawQuery]) async {
    final query = (rawQuery ?? _query.text).trim();
    if (query.isEmpty || _phase == _SearchPhase.loading) return;
    _searchFocus.unfocus();
    setState(() {
      _phase = _SearchPhase.loading;
      _searchError = null;
      _submittedQuery = query;
    });
    try {
      final tracks = await widget.backend.search(query);
      if (!mounted) return;
      setState(() {
        _results = tracks;
        _phase = tracks.isEmpty ? _SearchPhase.empty : _SearchPhase.results;
      });
    } catch (error) {
      // A failed search must always end the busy state and stay visible.
      if (!mounted) return;
      setState(() {
        _results = const [];
        _phase = _SearchPhase.error;
        _searchError = error.toString();
      });
    }
  }

  void _clearSearch() {
    _query.clear();
    _searchFocus.requestFocus();
    if (_phase == _SearchPhase.empty || _phase == _SearchPhase.error) {
      setState(() {
        _phase = _SearchPhase.idle;
        _searchError = null;
        _submittedQuery = '';
      });
    }
  }

  void _retry() {
    final typed = _query.text.trim();
    final query = typed.isEmpty ? _submittedQuery : typed;
    if (query.isEmpty) {
      _searchFocus.requestFocus();
      return;
    }
    if (typed.isEmpty) {
      // Put the retried query back in the field so what runs matches what is
      // shown; a silent search for text the user cannot see would be a lie.
      _query.value = TextEditingValue(
        text: query,
        selection: TextSelection.collapsed(offset: query.length),
      );
    }
    _search(query);
  }

  void _open(_Destination destination) {
    final route = switch (destination) {
      _Destination.player => MaterialPageRoute<void>(
          builder: (_) => const PlayerScreen(),
        ),
      _Destination.library => MaterialPageRoute<void>(
          builder: (_) => const LibraryScreen(),
        ),
      _Destination.settings => MaterialPageRoute<void>(
          builder: (_) => SettingsScreen(
            theme: widget.theme,
            onThemeChanged: widget.onThemeChanged,
          ),
        ),
    };
    Navigator.of(context).push(route);
  }

  /// Short line under the field; the results area carries the detail.
  String get _searchSummary {
    final count = _results.length;
    return switch (_phase) {
      _SearchPhase.idle => 'Música ou artista.',
      _SearchPhase.loading => 'Pesquisando…',
      _SearchPhase.results => count == 1 ? '1 resultado.' : '$count resultados.',
      _SearchPhase.empty => 'Nada encontrado para “$_submittedQuery”.',
      _SearchPhase.error => 'A busca falhou.',
    };
  }

  @override
  Widget build(BuildContext context) {
    final tokens = context.tokens;
    return Scaffold(
      appBar: AppBar(
        title: const Text('RustSound'),
        bottom: PreferredSize(
          preferredSize: const Size.fromHeight(1),
          child: Divider(height: 1, color: tokens.line),
        ),
        actions: [
          PopupMenuButton<_Destination>(
            tooltip: 'Mais',
            icon: const Icon(Icons.more_vert),
            onSelected: _open,
            itemBuilder: (context) => const [
              PopupMenuItem(value: _Destination.player, child: Text('Tocando agora')),
              PopupMenuItem(value: _Destination.library, child: Text('Biblioteca')),
              PopupMenuItem(value: _Destination.settings, child: Text('Configurações')),
            ],
          ),
        ],
      ),
      body: SafeArea(
        top: false,
        bottom: false,
        child: LayoutBuilder(
          builder: (context, constraints) {
            // Below 720 a second column would leave the results too narrow to
            // read, so the search stays stacked above them.
            final wide = constraints.maxWidth >= 720;
            return Center(
              child: ConstrainedBox(
                constraints: const BoxConstraints(maxWidth: 1080),
                child: wide ? _buildWide(context, tokens) : _buildCompact(context, tokens),
              ),
            );
          },
        ),
      ),
      bottomNavigationBar: Column(
        mainAxisSize: MainAxisSize.min,
        children: [
          if (_playbackNotice != null)
            _NoticeBanner(
              message: _playbackNotice!,
              onDismiss: () => setState(() => _playbackNotice = null),
            ),
          TransportBar(
            current: _current,
            playing: _playing,
            onTogglePlay: _togglePlay,
            // Wired to the queue in wave 2; kept enabled to match today's UI.
            onPrevious: () {},
            onNext: () {},
          ),
        ],
      ),
    );
  }

  Widget _buildCompact(BuildContext context, RustSoundTokens tokens) {
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        Padding(
          padding: const EdgeInsets.fromLTRB(
            AppSpacing.md,
            AppSpacing.md,
            AppSpacing.md,
            AppSpacing.sm,
          ),
          child: _searchHeader(context),
        ),
        Divider(height: 1, color: tokens.line),
        Expanded(child: _resultsArea(context)),
      ],
    );
  }

  /// Tablet/landscape split: search on its own rail, results in the rest.
  Widget _buildWide(BuildContext context, RustSoundTokens tokens) {
    return Row(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        SizedBox(
          width: 360,
          child: SingleChildScrollView(
            padding: const EdgeInsets.fromLTRB(
              AppSpacing.lg,
              AppSpacing.md,
              AppSpacing.lg,
              AppSpacing.lg,
            ),
            child: _searchHeader(context),
          ),
        ),
        VerticalDivider(width: 1, thickness: 1, color: tokens.line),
        Expanded(
          child: Padding(
            padding: const EdgeInsets.fromLTRB(
              AppSpacing.lg,
              AppSpacing.sm,
              AppSpacing.lg,
              0,
            ),
            child: _resultsArea(context),
          ),
        ),
      ],
    );
  }

  Widget _searchHeader(BuildContext context) {
    final tokens = context.tokens;
    final busy = _phase == _SearchPhase.loading;
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        const SectionLabel(index: '01', label: 'Buscar'),
        const SizedBox(height: AppSpacing.sm),
        SearchField(
          controller: _query,
          focusNode: _searchFocus,
          onSubmit: () => _search(),
          onClear: _clearSearch,
        ),
        const SizedBox(height: AppSpacing.xs),
        Row(
          children: [
            Expanded(
              child: Semantics(
                liveRegion: true,
                child: Text(
                  _searchSummary,
                  maxLines: 2,
                  overflow: TextOverflow.ellipsis,
                  style: context.textTheme.bodySmall?.copyWith(color: tokens.muted),
                ),
              ),
            ),
            const SizedBox(width: AppSpacing.sm),
            FilledButton(
              onPressed: busy ? null : () => _search(),
              child: const Text('Buscar'),
            ),
          ],
        ),
      ],
    );
  }

  Widget _resultsArea(BuildContext context) {
    return switch (_phase) {
      _SearchPhase.idle => const EmptyState(
          icon: Icons.headphones_outlined,
          title: 'Busque uma música',
          message: 'Digite o nome da faixa ou do artista para ver resultados do YouTube.',
        ),
      _SearchPhase.loading => const _ResultsSkeleton(),
      _SearchPhase.results => _resultsList(context),
      _SearchPhase.empty => EmptyState(
          icon: Icons.search_off,
          title: 'Nenhum resultado',
          message: 'Nada encontrado para “$_submittedQuery”. '
              'Tente outra grafia ou só o nome do artista.',
          action: TextButton(
            onPressed: _clearSearch,
            child: const Text('Limpar busca'),
          ),
        ),
      _SearchPhase.error => EmptyState(
          icon: Icons.cloud_off_outlined,
          title: 'Não foi possível buscar',
          message: _searchError == null
              ? 'A busca falhou. Verifique a conexão e tente de novo.'
              : 'A busca falhou: $_searchError',
          action: OutlinedButton.icon(
            onPressed: _retry,
            icon: const Icon(Icons.refresh),
            label: const Text('Tentar de novo'),
          ),
        ),
    };
  }

  Widget _resultsList(BuildContext context) {
    final tokens = context.tokens;
    final count = _results.length;
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        Padding(
          padding: const EdgeInsets.symmetric(vertical: AppSpacing.xs),
          child: Row(
            children: [
              const SectionLabel(index: '02', label: 'Resultados'),
              const Spacer(),
              Text(
                count == 1 ? '1 faixa' : '$count faixas',
                style: context.textTheme.labelMedium?.copyWith(color: tokens.muted),
              ),
            ],
          ),
        ),
        Divider(height: 1, color: tokens.line),
        Expanded(
          child: ListView.separated(
            padding: const EdgeInsets.only(bottom: AppSpacing.lg),
            itemCount: count,
            separatorBuilder: (context, index) => Divider(height: 1, color: tokens.line),
            itemBuilder: (context, index) {
              final track = _results[index];
              return TrackTile(
                key: ValueKey(track.id),
                index: index + 1,
                track: track,
                selected: _current?.id == track.id,
                onTap: () => setState(() => _current = track),
              );
            },
          ),
        ),
      ],
    );
  }
}

/// Static placeholder rows shown while a search is in flight.
///
/// Deliberately not shimmering: the app never animates while it could instead
/// be quiet, and a pulsing skeleton is a continuous repaint for no information.
class _ResultsSkeleton extends StatelessWidget {
  const _ResultsSkeleton();

  @override
  Widget build(BuildContext context) {
    final tokens = context.tokens;
    return ListView(
      padding: const EdgeInsets.symmetric(vertical: AppSpacing.xs),
      children: [
        Padding(
          padding: const EdgeInsets.symmetric(vertical: AppSpacing.xs),
          child: Text(
            'Pesquisando…',
            style: context.textTheme.labelMedium?.copyWith(color: tokens.muted),
          ),
        ),
        for (var i = 0; i < 6; i++)
          Padding(
            padding: const EdgeInsets.symmetric(
              horizontal: AppSpacing.md,
              vertical: AppSpacing.sm,
            ),
            child: Row(
              children: [
                Container(
                  width: 24,
                  height: 24,
                  decoration: BoxDecoration(
                    color: tokens.line,
                    borderRadius: BorderRadius.circular(AppRadii.control),
                  ),
                ),
                const SizedBox(width: AppSpacing.md),
                Expanded(
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: [
                      FractionallySizedBox(
                        alignment: Alignment.centerLeft,
                        widthFactor: i.isEven ? 0.62 : 0.48,
                        child: Container(
                          height: 12,
                          decoration: BoxDecoration(
                            color: tokens.line,
                            borderRadius: BorderRadius.circular(2),
                          ),
                        ),
                      ),
                      const SizedBox(height: AppSpacing.xs),
                      FractionallySizedBox(
                        alignment: Alignment.centerLeft,
                        widthFactor: 0.3,
                        child: Container(
                          height: 10,
                          decoration: BoxDecoration(
                            color: tokens.line.withValues(alpha: 0.6),
                            borderRadius: BorderRadius.circular(2),
                          ),
                        ),
                      ),
                    ],
                  ),
                ),
                const SizedBox(width: AppSpacing.md),
                Container(
                  width: 28,
                  height: 10,
                  decoration: BoxDecoration(
                    color: tokens.line,
                    borderRadius: BorderRadius.circular(2),
                  ),
                ),
              ],
            ),
          ),
      ],
    );
  }
}

/// Persistent, dismissible playback error. A banner, not a toast: it stays
/// until the user acts on it or dismisses it.
class _NoticeBanner extends StatelessWidget {
  const _NoticeBanner({required this.message, required this.onDismiss});

  final String message;
  final VoidCallback onDismiss;

  @override
  Widget build(BuildContext context) {
    final tokens = context.tokens;
    return Material(
      color: tokens.raised,
      child: Column(
        mainAxisSize: MainAxisSize.min,
        children: [
          Divider(height: 1, color: tokens.line),
          Padding(
            padding: const EdgeInsets.fromLTRB(
              AppSpacing.md,
              AppSpacing.xs,
              AppSpacing.xs,
              AppSpacing.xs,
            ),
            child: Row(
              children: [
                Icon(Icons.error_outline, color: tokens.danger),
                const SizedBox(width: AppSpacing.sm),
                Expanded(
                  child: Semantics(
                    liveRegion: true,
                    child: Text(
                      message,
                      style: context.textTheme.bodySmall?.copyWith(color: tokens.danger),
                    ),
                  ),
                ),
                IconButton(
                  icon: const Icon(Icons.close),
                  tooltip: 'Dispensar aviso',
                  onPressed: onDismiss,
                ),
              ],
            ),
          ),
        ],
      ),
    );
  }
}
