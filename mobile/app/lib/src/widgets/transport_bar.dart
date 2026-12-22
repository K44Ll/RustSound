import 'package:flutter/material.dart';

import '../backend/music_backend.dart';
import '../theme.dart';

/// Persistent transport at the bottom of the shell.
///
/// It is presentational: playback state and actions live in the screen that
/// owns the player, so the bar can be reused by any screen unchanged.
class TransportBar extends StatelessWidget {
  const TransportBar({
    super.key,
    required this.current,
    required this.playing,
    required this.onTogglePlay,
    required this.onPrevious,
    required this.onNext,
  });

  final Track? current;
  final bool playing;
  final VoidCallback onTogglePlay;
  final VoidCallback onPrevious;
  final VoidCallback onNext;

  @override
  Widget build(BuildContext context) {
    final tokens = context.tokens;
    final track = current;
    return Material(
      color: tokens.raised,
      child: SafeArea(
        top: false,
        child: Padding(
          padding: const EdgeInsets.all(AppSpacing.sm),
          child: Row(
            children: [
              Icon(Icons.album, color: tokens.muted),
              const SizedBox(width: AppSpacing.sm),
              Expanded(
                child: track == null
                    ? Text(
                        'Nada tocando',
                        style: context.textTheme.bodyMedium?.copyWith(
                          color: tokens.muted,
                        ),
                      )
                    : Column(
                        crossAxisAlignment: CrossAxisAlignment.start,
                        mainAxisSize: MainAxisSize.min,
                        children: [
                          Text(
                            track.title,
                            maxLines: 1,
                            overflow: TextOverflow.ellipsis,
                            style: context.textTheme.titleSmall,
                          ),
                          Text(
                            track.artist,
                            maxLines: 1,
                            overflow: TextOverflow.ellipsis,
                            style: context.textTheme.bodySmall,
                          ),
                        ],
                      ),
              ),
              IconButton(
                icon: const Icon(Icons.skip_previous),
                tooltip: 'Anterior',
                onPressed: onPrevious,
              ),
              IconButton(
                icon: Icon(playing ? Icons.pause : Icons.play_arrow),
                tooltip: playing ? 'Pausar' : 'Tocar',
                onPressed: onTogglePlay,
              ),
              IconButton(
                icon: const Icon(Icons.skip_next),
                tooltip: 'Próxima',
                onPressed: onNext,
              ),
            ],
          ),
        ),
      ),
    );
  }
}
