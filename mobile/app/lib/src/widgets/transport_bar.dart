import 'package:flutter/material.dart';

import '../backend/music_backend.dart';
import '../theme.dart';
import 'cover_art.dart';

/// Persistent transport at the bottom of the shell.
///
/// It is presentational: playback state and actions live in the screen that
/// owns the player, so the bar can be reused by any screen unchanged. Every
/// playback field beyond [current]/[playing] is optional, which keeps existing
/// callers working while the player state is wired in.
class TransportBar extends StatelessWidget {
  const TransportBar({
    super.key,
    required this.current,
    required this.playing,
    required this.onTogglePlay,
    required this.onPrevious,
    required this.onNext,
    this.position = Duration.zero,
    this.duration,
    this.buffering = false,
    this.error,
    this.onOpen,
  });

  final Track? current;
  final bool playing;
  final VoidCallback onTogglePlay;
  final VoidCallback onPrevious;
  final VoidCallback onNext;

  /// Current position, used only for the thin progress hairline.
  final Duration position;

  /// Track length. When null the bar hides the progress hairline entirely.
  final Duration? duration;

  /// True while the stream is being resolved or buffered.
  final bool buffering;

  /// Short, already-localized failure message. Replaces the artist line.
  final String? error;

  /// Opens the full player. The bar stays inert when null.
  final VoidCallback? onOpen;

  double? get _progress {
    final total = duration;
    if (total == null || total.inMilliseconds <= 0) return null;
    final ratio = position.inMilliseconds / total.inMilliseconds;
    return ratio.clamp(0.0, 1.0).toDouble();
  }

  @override
  Widget build(BuildContext context) {
    final tokens = context.tokens;
    final track = current;
    final accent = Theme.of(context).colorScheme.primary;
    final canControl = track != null;
    final progress = _progress;

    return Material(
      color: tokens.raised,
      child: Column(
        mainAxisSize: MainAxisSize.min,
        children: [
          // The progress track doubles as the top hairline when it is shown.
          // Buffering always shows it, even before the length is known.
          if (duration == null && !buffering)
            const Divider(height: 1)
          else
            _ProgressHairline(progress: progress, buffering: buffering),
          SafeArea(
            top: false,
            child: Padding(
              padding: const EdgeInsets.fromLTRB(
                AppSpacing.sm,
                AppSpacing.xxs,
                AppSpacing.xs,
                AppSpacing.xxs,
              ),
              child: Row(
                children: [
                  Expanded(
                    child: InkWell(
                      onTap: onOpen,
                      borderRadius: BorderRadius.circular(AppRadii.control),
                      child: Padding(
                        padding: const EdgeInsets.symmetric(
                          vertical: AppSpacing.xxs,
                        ),
                        child: Row(
                          children: [
                            _CoverThumb(track: track),
                            const SizedBox(width: AppSpacing.sm),
                            Expanded(
                              child: Column(
                                mainAxisSize: MainAxisSize.min,
                                crossAxisAlignment: CrossAxisAlignment.start,
                                children: [
                                  Text(
                                    track?.title ?? 'Nada tocando',
                                    maxLines: 1,
                                    overflow: TextOverflow.ellipsis,
                                    style: context.textTheme.titleSmall,
                                  ),
                                  const SizedBox(height: 2),
                                  _Subtitle(
                                    artist: track?.artist,
                                    error: error,
                                  ),
                                ],
                              ),
                            ),
                          ],
                        ),
                      ),
                    ),
                  ),
                  IconButton(
                    icon: const Icon(Icons.skip_previous),
                    tooltip: 'Anterior',
                    onPressed: canControl ? onPrevious : null,
                  ),
                  IconButton(
                    icon: Icon(
                      playing ? Icons.pause : Icons.play_arrow,
                      color: canControl ? accent : tokens.muted,
                    ),
                    tooltip: playing ? 'Pausar' : 'Tocar',
                    onPressed: canControl ? onTogglePlay : null,
                  ),
                  IconButton(
                    icon: const Icon(Icons.skip_next),
                    tooltip: 'Próxima',
                    onPressed: canControl ? onNext : null,
                  ),
                ],
              ),
            ),
          ),
        ],
      ),
    );
  }
}

/// Two-pixel progress line. While buffering it animates and announces
/// "Carregando"; otherwise it is a quiet determinate hairline.
class _ProgressHairline extends StatelessWidget {
  const _ProgressHairline({super.key, required this.progress, required this.buffering});

  final double? progress;
  final bool buffering;

  @override
  Widget build(BuildContext context) {
    String? status;
    if (buffering) {
      status = 'Carregando';
    } else if (progress != null) {
      status = '${(progress! * 100).round()}%';
    }
    return Semantics(
      label: 'Progresso da faixa',
      value: status,
      child: ExcludeSemantics(
        child: SizedBox(
          height: 2,
          child: LinearProgressIndicator(
            value: buffering ? null : (progress ?? 0.0),
            minHeight: 2,
          ),
        ),
      ),
    );
  }
}

/// Square thumbnail for the mini player: generated art or a quiet note.
class _CoverThumb extends StatelessWidget {
  const _CoverThumb({super.key, required this.track});

  final Track? track;

  @override
  Widget build(BuildContext context) {
    final tokens = context.tokens;
    final current = track;
    if (current == null) {
      return Container(
        width: 44,
        height: 44,
        decoration: BoxDecoration(
          color: tokens.paper,
          borderRadius: BorderRadius.circular(AppRadii.control),
          border: Border.all(color: tokens.line),
        ),
        child: Icon(Icons.music_note, size: 20, color: tokens.muted),
      );
    }
    return SizedBox.square(
      dimension: 44,
      child: CoverArt(
        seed: current.id,
        label: current.title,
        radius: AppRadii.control,
      ),
    );
  }
}

/// Artist line, or the failure message with an icon so color is not the only
/// signal.
class _Subtitle extends StatelessWidget {
  const _Subtitle({super.key, required this.artist, required this.error});

  final String? artist;
  final String? error;

  @override
  Widget build(BuildContext context) {
    final tokens = context.tokens;
    final isError = error != null;
    final message = error ?? artist ?? 'Escolha uma faixa para começar.';
    return Row(
      children: [
        if (isError) ...[
          Icon(Icons.error_outline, size: 14, color: tokens.danger),
          const SizedBox(width: AppSpacing.xxs),
        ],
        Expanded(
          child: Text(
            message,
            maxLines: 1,
            overflow: TextOverflow.ellipsis,
            style: context.textTheme.bodySmall?.copyWith(
              color: isError ? tokens.danger : tokens.muted,
            ),
          ),
        ),
      ],
    );
  }
}
