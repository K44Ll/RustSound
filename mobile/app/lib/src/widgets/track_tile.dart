import 'package:flutter/material.dart';

import '../backend/music_backend.dart';
import '../theme.dart';

/// One row in a track list.
///
/// Selection is carried by three signals at once, never color alone: the tile
/// state, a filled equalizer icon and the selected background. The positional
/// number is optional because only genuinely ordered lists (search results)
/// should show one; the same widget also serves unordered queues.
class TrackTile extends StatelessWidget {
  const TrackTile({
    super.key,
    required this.track,
    required this.selected,
    required this.onTap,
    this.index,
  });

  final Track track;
  final bool selected;
  final VoidCallback onTap;

  /// 1-based position in the list, shown as `01`, `02`, … when present.
  final int? index;

  @override
  Widget build(BuildContext context) {
    final tokens = context.tokens;
    final number = index;
    return Semantics(
      selected: selected,
      child: ListTile(
        selected: selected,
        leading: SizedBox(
          width: 32,
          child: Center(
            child: selected
                ? Icon(
                    Icons.graphic_eq,
                    // colorScheme.primary is `accentFill`, which is signalDeep
                    // in the light theme where plain signal misses AA.
                    color: Theme.of(context).colorScheme.primary,
                  )
                : number == null
                    ? Icon(Icons.music_note, color: tokens.muted)
                    : Text(
                        number.toString().padLeft(2, '0'),
                        style: context.textTheme.labelMedium?.copyWith(color: tokens.muted),
                      ),
          ),
        ),
        title: Text(track.title, maxLines: 1, overflow: TextOverflow.ellipsis),
        subtitle: Text(track.artist, maxLines: 1, overflow: TextOverflow.ellipsis),
        trailing: Text(
          track.durationLabel,
          style: context.textTheme.labelMedium?.copyWith(color: tokens.muted),
        ),
        onTap: onTap,
      ),
    );
  }
}
