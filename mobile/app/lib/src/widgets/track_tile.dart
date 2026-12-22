import 'package:flutter/material.dart';

import '../backend/music_backend.dart';
import '../theme.dart';

/// One row in a track list.
///
/// State is carried by more than color: the leading icon changes shape, a
/// fixed-width accent rule marks the current row and the title switches to the
/// accent. That survives grayscale, color blindness and low-contrast screens.
/// The positional number is optional because only genuinely ordered lists
/// (search results) should show one; the same widget also serves queues.
class TrackTile extends StatelessWidget {
  const TrackTile({
    super.key,
    required this.track,
    required this.selected,
    this.playing = false,
    this.index,
    this.onTap,
  });

  final Track track;

  /// The track is the current item in the player (loaded or playing).
  final bool selected;

  /// Audio is actually playing; draws the equalizer instead of the play mark.
  final bool playing;

  /// Null renders a non-interactive row (e.g. a read-only preview).
  final VoidCallback? onTap;

  /// 1-based position in the list, shown as `01`, `02`, … when present.
  final int? index;

  @override
  Widget build(BuildContext context) {
    final tokens = context.tokens;
    final accent = Theme.of(context).colorScheme.primary;
    final hasDuration = track.duration > Duration.zero;
    final icon = playing
        ? Icons.graphic_eq
        : selected
        ? Icons.play_arrow
        : Icons.music_note;

    return MergeSemantics(
      child: Semantics(
        // Null instead of false so idle rows do not announce "not selected".
        selected: selected ? true : null,
        child: InkWell(
          onTap: onTap,
          child: Ink(
            decoration: BoxDecoration(
              color: selected ? accent.withValues(alpha: 0.06) : null,
              border: Border(bottom: BorderSide(color: tokens.line)),
            ),
            child: ConstrainedBox(
              constraints: const BoxConstraints(minHeight: 64),
              child: Padding(
                padding: const EdgeInsets.symmetric(
                  horizontal: AppSpacing.md,
                  vertical: AppSpacing.xs,
                ),
                child: Row(
                  children: [
                    // Always present, transparent when idle, so selecting a
                    // row never shifts the text.
                    Container(
                      width: 2,
                      height: 28,
                      color: selected ? accent : Colors.transparent,
                    ),
                    const SizedBox(width: AppSpacing.xs),
                    if (index != null && !playing && !selected)
                      SizedBox(
                        width: 20,
                        child: Text(
                          index!.toString().padLeft(2, '0'),
                          textAlign: TextAlign.center,
                          style: context.textTheme.labelMedium
                              ?.copyWith(color: tokens.muted),
                        ),
                      )
                    else
                      Icon(
                        icon,
                        size: 20,
                        color: selected ? accent : tokens.muted,
                        semanticLabel: playing ? 'Tocando' : null,
                      ),
                    const SizedBox(width: AppSpacing.sm),
                    Expanded(
                      child: Column(
                        mainAxisSize: MainAxisSize.min,
                        crossAxisAlignment: CrossAxisAlignment.start,
                        children: [
                          Text(
                            track.title,
                            maxLines: 1,
                            overflow: TextOverflow.ellipsis,
                            style: context.textTheme.titleSmall
                                ?.copyWith(color: tokens.ink),
                          ),
                          const SizedBox(height: 2),
                          Text(
                            track.artist,
                            maxLines: 1,
                            overflow: TextOverflow.ellipsis,
                            style: context.textTheme.bodySmall
                                ?.copyWith(color: tokens.muted),
                          ),
                        ],
                      ),
                    ),
                    if (hasDuration) ...[
                      const SizedBox(width: AppSpacing.sm),
                      Text(
                        track.durationLabel,
                        maxLines: 1,
                        style: context.textTheme.labelMedium
                            ?.copyWith(color: tokens.muted),
                      ),
                    ],
                  ],
                ),
              ),
            ),
          ),
        ),
      ),
    );
  }
}
