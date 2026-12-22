import 'package:flutter/material.dart';

import '../backend/music_backend.dart';
import '../theme.dart';

/// One row in a track list. Selection is shown by color *and* a leading icon,
/// so state never depends on color alone.
class TrackTile extends StatelessWidget {
  const TrackTile({
    super.key,
    required this.track,
    required this.selected,
    required this.onTap,
  });

  final Track track;
  final bool selected;
  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) {
    final tokens = context.tokens;
    return ListTile(
      selected: selected,
      leading: Icon(selected ? Icons.graphic_eq : Icons.music_note),
      title: Text(track.title, maxLines: 1, overflow: TextOverflow.ellipsis),
      subtitle: Text(track.artist, maxLines: 1, overflow: TextOverflow.ellipsis),
      trailing: Text(
        track.durationLabel,
        style: context.textTheme.labelMedium?.copyWith(color: tokens.muted),
      ),
      onTap: onTap,
    );
  }
}
