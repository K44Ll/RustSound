import 'package:flutter/material.dart';
import 'package:just_audio/just_audio.dart';

import '../../audio_handler.dart';
import '../backend/music_backend.dart';
import '../theme.dart';
import '../widgets/track_tile.dart';
import '../widgets/transport_bar.dart';
import 'library_screen.dart';
import 'player_screen.dart';
import 'settings_screen.dart';

/// Root screen: search, results and the persistent transport.
///
/// The playback/search logic is unchanged from the single-file shell; only the
/// visual pieces were extracted into widgets.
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

class _HomeScreenState extends State<HomeScreen> {
  final _query = TextEditingController();
  List<Track> _results = const [];
  Track? _current;
  bool _searching = false;
  bool _playing = false;
  String _status = 'Busque uma música para começar.';

  // Created on first use so widget tests never touch platform channels.
  AudioPlayer? _localPlayer;

  AudioPlayer get _player =>
      widget.audioHandler?.player ?? (_localPlayer ??= AudioPlayer());

  @override
  void dispose() {
    _query.dispose();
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
      if (mounted) setState(() => _playing = true);
    } catch (error) {
      if (!mounted) return;
      setState(() => _status = 'Falha ao resolver o stream: $error');
    }
  }

  Future<void> _search() async {
    final query = _query.text.trim();
    if (query.isEmpty || _searching) return;
    setState(() {
      _searching = true;
      _status = 'Pesquisando…';
    });
    try {
      final tracks = await widget.backend.search(query);
      if (!mounted) return;
      setState(() {
        _searching = false;
        _results = tracks;
        _status = tracks.isEmpty
            ? 'Nenhum resultado para “$query”.'
            : '${tracks.length} resultado(s) para “$query”.';
      });
    } catch (error) {
      // A failed search must always end the busy state and be visible.
      if (!mounted) return;
      setState(() {
        _searching = false;
        _results = const [];
        _status = 'Falha na busca: $error';
      });
    }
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

  @override
  Widget build(BuildContext context) {
    final tokens = context.tokens;
    return Scaffold(
      appBar: AppBar(
        title: const Text('RustSound'),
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
      body: Column(
        children: [
          Padding(
            padding: const EdgeInsets.all(AppSpacing.sm),
            child: Row(
              children: [
                Expanded(
                  child: TextField(
                    controller: _query,
                    textInputAction: TextInputAction.search,
                    onSubmitted: (_) => _search(),
                    decoration: const InputDecoration(
                      labelText: 'Buscar no YouTube',
                    ),
                  ),
                ),
                const SizedBox(width: AppSpacing.xs),
                FilledButton(
                  onPressed: _searching ? null : _search,
                  child: const Text('Buscar'),
                ),
              ],
            ),
          ),
          Padding(
            padding: const EdgeInsets.symmetric(horizontal: AppSpacing.sm),
            child: Align(
              alignment: Alignment.centerLeft,
              child: Text(
                _status,
                style: context.textTheme.bodySmall?.copyWith(color: tokens.muted),
              ),
            ),
          ),
          const SizedBox(height: AppSpacing.xs),
          Expanded(
            child: ListView.builder(
              itemCount: _results.length,
              itemBuilder: (context, index) {
                final track = _results[index];
                return TrackTile(
                  key: ValueKey(track.id),
                  track: track,
                  selected: _current?.id == track.id,
                  onTap: () => setState(() => _current = track),
                );
              },
            ),
          ),
        ],
      ),
      bottomNavigationBar: TransportBar(
        current: _current,
        playing: _playing,
        onTogglePlay: _togglePlay,
        // Wired to the queue in wave 2; kept enabled to match today's UI.
        onPrevious: () {},
        onNext: () {},
      ),
    );
  }
}
