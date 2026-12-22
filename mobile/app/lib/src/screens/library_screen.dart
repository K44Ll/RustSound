import 'package:flutter/material.dart';

import '../backend/music_backend.dart';
import '../theme.dart';
import '../widgets/empty_state.dart';
import '../widgets/section_label.dart';
import '../widgets/track_tile.dart';

/// Width at which the library switches the track list to two columns.
const double _wideBreakpoint = 720;

/// Cap so rows do not stretch across a whole tablet or desktop window.
const double _maxContentWidth = 960;

/// A saved album or playlist.
///
/// Albums and playlists share this shape today. [subtitle] arrives already
/// formatted so the widget does not have to guess pt-BR plural rules.
@immutable
class LibraryCollection {
  const LibraryCollection({required this.title, this.subtitle = ''});

  final String title;
  final String subtitle;
}

/// Everything the library can show.
///
/// Empty by default: the Rust core does not expose saved items yet, so the
/// screen has to stay useful with no data and light up when the backend can
/// fill it. Nothing here reaches the backend on its own.
@immutable
class LibraryData {
  const LibraryData({
    this.tracks = const <Track>[],
    this.albums = const <LibraryCollection>[],
    this.playlists = const <LibraryCollection>[],
  });

  final List<Track> tracks;
  final List<LibraryCollection> albums;
  final List<LibraryCollection> playlists;

  bool get isEmpty => tracks.isEmpty && albums.isEmpty && playlists.isEmpty;
}

enum _LibraryFilter {
  all('Tudo'),
  tracks('Faixas'),
  albums('Álbuns'),
  playlists('Playlists');

  const _LibraryFilter(this.label);

  final String label;
}

/// Library and browsing surface: saved tracks, albums and playlists.
///
/// It renders whatever [LibraryData] it is given. With the current backend it
/// shows the empty state; the list, filters and tablet layout are ready for
/// when the library API exists.
class LibraryScreen extends StatefulWidget {
  const LibraryScreen({
    super.key,
    this.data = const LibraryData(),
    this.onRefresh,
    this.onTrackTap,
    this.playingTrackId,
  });

  final LibraryData data;

  /// Pull-to-refresh is offered only when a caller can actually reload.
  final Future<void> Function()? onRefresh;

  final ValueChanged<Track>? onTrackTap;

  /// Highlights the track currently loaded in the player.
  final String? playingTrackId;

  @override
  State<LibraryScreen> createState() => _LibraryScreenState();
}

class _LibraryScreenState extends State<LibraryScreen> {
  _LibraryFilter _filter = _LibraryFilter.all;

  List<_LibraryFilter> get _availableFilters => <_LibraryFilter>[
    _LibraryFilter.all,
    if (widget.data.tracks.isNotEmpty) _LibraryFilter.tracks,
    if (widget.data.albums.isNotEmpty) _LibraryFilter.albums,
    if (widget.data.playlists.isNotEmpty) _LibraryFilter.playlists,
  ];

  @override
  Widget build(BuildContext context) {
    final tokens = context.tokens;
    final filters = _availableFilters;
    // Data can change while the screen is open; fall back to "Tudo" instead of
    // showing an empty section for a filter that no longer exists.
    final filter = filters.contains(_filter) ? _filter : _LibraryFilter.all;
    final data = widget.data;
    final showTracks =
        data.tracks.isNotEmpty &&
        (filter == _LibraryFilter.all || filter == _LibraryFilter.tracks);
    final showAlbums =
        data.albums.isNotEmpty &&
        (filter == _LibraryFilter.all || filter == _LibraryFilter.albums);
    final showPlaylists =
        data.playlists.isNotEmpty &&
        (filter == _LibraryFilter.all || filter == _LibraryFilter.playlists);

    return Scaffold(
      appBar: AppBar(title: const Text('Biblioteca')),
      body: SafeArea(
        top: false,
        child: LayoutBuilder(
          builder: (context, constraints) {
            final wide = constraints.maxWidth >= _wideBreakpoint;
            final scrollView = CustomScrollView(
              physics: const AlwaysScrollableScrollPhysics(),
              slivers: [
                SliverPadding(
                  padding: const EdgeInsets.fromLTRB(
                    AppSpacing.md,
                    AppSpacing.md,
                    AppSpacing.md,
                    AppSpacing.sm,
                  ),
                  sliver: SliverToBoxAdapter(
                    child: Column(
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: [
                        const SectionLabel(
                          index: '01',
                          label: 'Biblioteca',
                          rule: true,
                        ),
                        if (!data.isEmpty) ...[
                          const SizedBox(height: AppSpacing.xs),
                          Text(
                            _summary(data),
                            style: context.textTheme.bodySmall?.copyWith(
                              color: tokens.muted,
                            ),
                          ),
                          const SizedBox(height: AppSpacing.sm),
                          _FilterBar(
                            filters: filters,
                            selected: filter,
                            onSelected: (value) =>
                                setState(() => _filter = value),
                          ),
                        ],
                      ],
                    ),
                  ),
                ),
                if (data.isEmpty)
                  const SliverFillRemaining(
                    hasScrollBody: false,
                    child: EmptyState(
                      icon: Icons.library_music_outlined,
                      title: 'Nada salvo ainda',
                      message:
                          'As músicas, álbuns e playlists que você salvar vão '
                          'aparecer aqui.',
                    ),
                  )
                else ...[
                  if (showTracks) ...[
                    _sectionHeader('02', 'Faixas'),
                    _trackSliver(wide: wide),
                  ],
                  if (showAlbums) ...[
                    _sectionHeader('03', 'Álbuns'),
                    _collectionSliver(
                      collections: data.albums,
                      icon: Icons.album_outlined,
                      wide: wide,
                    ),
                  ],
                  if (showPlaylists) ...[
                    _sectionHeader('04', 'Playlists'),
                    _collectionSliver(
                      collections: data.playlists,
                      icon: Icons.queue_music,
                      wide: wide,
                    ),
                  ],
                  const SliverToBoxAdapter(
                    child: SizedBox(height: AppSpacing.xxl),
                  ),
                ],
              ],
            );

            return Center(
              child: ConstrainedBox(
                constraints: const BoxConstraints(maxWidth: _maxContentWidth),
                child: widget.onRefresh == null
                    ? scrollView
                    : RefreshIndicator(
                        onRefresh: widget.onRefresh!,
                        color: Theme.of(context).colorScheme.primary,
                        backgroundColor: tokens.raised,
                        child: scrollView,
                      ),
              ),
            );
          },
        ),
      ),
    );
  }

  /// One-line inventory for the header, e.g. `12 faixas · 3 álbuns`.
  String _summary(LibraryData data) {
    final tracks = data.tracks.length;
    final albums = data.albums.length;
    final playlists = data.playlists.length;
    return <String>[
      if (tracks > 0) '$tracks ${tracks == 1 ? 'faixa' : 'faixas'}',
      if (albums > 0) '$albums ${albums == 1 ? 'álbum' : 'álbuns'}',
      if (playlists > 0) '$playlists ${playlists == 1 ? 'playlist' : 'playlists'}',
    ].join(' · ');
  }

  Widget _sectionHeader(String index, String label) {
    return SliverPadding(
      padding: const EdgeInsets.fromLTRB(
        AppSpacing.md,
        AppSpacing.lg,
        AppSpacing.md,
        AppSpacing.xs,
      ),
      sliver: SliverToBoxAdapter(
        child: SectionLabel(index: index, label: label, rule: true),
      ),
    );
  }

  Widget _trackSliver({required bool wide}) {
    final tracks = widget.data.tracks;
    final onTrackTap = widget.onTrackTap;
    final playingTrackId = widget.playingTrackId;

    TrackTile tile(Track track) {
      final active = track.id == playingTrackId;
      return TrackTile(
        key: ValueKey<String>(track.id),
        track: track,
        selected: active,
        playing: active,
        onTap: onTrackTap == null ? null : () => onTrackTap(track),
      );
    }

    if (!wide) {
      return SliverList.builder(
        itemCount: tracks.length,
        itemBuilder: (context, index) => tile(tracks[index]),
      );
    }

    // Tablets get two columns. Rows are paired and stretched to a shared
    // height so the hairline under each pair stays aligned even when one
    // title wraps or the user scales text.
    return SliverList.builder(
      itemCount: (tracks.length + 1) ~/ 2,
      itemBuilder: (context, index) {
        final left = tracks[index * 2];
        final rightIndex = index * 2 + 1;
        final right = rightIndex < tracks.length ? tracks[rightIndex] : null;
        return IntrinsicHeight(
          child: Row(
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: [
              Expanded(child: tile(left)),
              if (right != null) ...[
                Container(width: 1, color: context.tokens.line),
                Expanded(child: tile(right)),
              ] else
                const Expanded(child: SizedBox.shrink()),
            ],
          ),
        );
      },
    );
  }

  Widget _collectionSliver({
    required List<LibraryCollection> collections,
    required IconData icon,
    required bool wide,
  }) {
    Widget row(LibraryCollection collection) =>
        _CollectionRow(collection: collection, icon: icon);

    if (!wide) {
      return SliverList.builder(
        itemCount: collections.length,
        itemBuilder: (context, index) => row(collections[index]),
      );
    }

    return SliverList.builder(
      itemCount: (collections.length + 1) ~/ 2,
      itemBuilder: (context, index) {
        final left = collections[index * 2];
        final rightIndex = index * 2 + 1;
        final right = rightIndex < collections.length
            ? collections[rightIndex]
            : null;
        return IntrinsicHeight(
          child: Row(
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: [
              Expanded(child: row(left)),
              if (right != null) ...[
                Container(width: 1, color: context.tokens.line),
                Expanded(child: row(right)),
              ] else
                const Expanded(child: SizedBox.shrink()),
            ],
          ),
        );
      },
    );
  }
}

/// Single-select chips that narrow the library. The selected chip changes
/// border, fill and checkmark, not just color.
class _FilterBar extends StatelessWidget {
  const _FilterBar({
    required this.filters,
    required this.selected,
    required this.onSelected,
  });

  final List<_LibraryFilter> filters;
  final _LibraryFilter selected;
  final ValueChanged<_LibraryFilter> onSelected;

  @override
  Widget build(BuildContext context) {
    final tokens = context.tokens;
    final textTheme = context.textTheme;
    return SingleChildScrollView(
      scrollDirection: Axis.horizontal,
      child: Row(
        children: [
          for (final filter in filters)
            Padding(
              padding: const EdgeInsets.only(right: AppSpacing.xs),
              child: ChoiceChip(
                label: Text(filter.label),
                selected: filter == selected,
                onSelected: (_) => onSelected(filter),
                showCheckmark: true,
                checkmarkColor: tokens.inkSoft,
                backgroundColor: Colors.transparent,
                selectedColor: tokens.raised,
                side: BorderSide(
                  color: filter == selected ? tokens.inkSoft : tokens.line,
                ),
                labelStyle: textTheme.labelLarge?.copyWith(
                  color: filter == selected ? tokens.ink : tokens.inkSoft,
                  fontWeight: filter == selected
                      ? FontWeight.w700
                      : FontWeight.w500,
                ),
                shape: RoundedRectangleBorder(
                  borderRadius: BorderRadius.circular(AppRadii.pill),
                ),
              ),
            ),
        ],
      ),
    );
  }
}

/// Informational album/playlist row. No chevron until there is a destination.
class _CollectionRow extends StatelessWidget {
  const _CollectionRow({required this.collection, required this.icon});

  final LibraryCollection collection;
  final IconData icon;

  @override
  Widget build(BuildContext context) {
    final tokens = context.tokens;
    return MergeSemantics(
      child: Container(
        constraints: const BoxConstraints(minHeight: 56),
        padding: const EdgeInsets.symmetric(
          horizontal: AppSpacing.md,
          vertical: AppSpacing.xs,
        ),
        decoration: BoxDecoration(
          border: Border(bottom: BorderSide(color: tokens.line)),
        ),
        child: Row(
          children: [
            Icon(icon, size: 20, color: tokens.muted),
            const SizedBox(width: AppSpacing.sm),
            Expanded(
              child: Column(
                mainAxisSize: MainAxisSize.min,
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Text(
                    collection.title,
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                    style: context.textTheme.titleSmall,
                  ),
                  if (collection.subtitle.isNotEmpty)
                    Text(
                      collection.subtitle,
                      maxLines: 1,
                      overflow: TextOverflow.ellipsis,
                      style: context.textTheme.bodySmall?.copyWith(
                        color: tokens.muted,
                      ),
                    ),
                ],
              ),
            ),
          ],
        ),
      ),
    );
  }
}
