import 'dart:math' as math;

import 'package:flutter/material.dart';

import '../backend/music_backend.dart';
import '../theme.dart';
import '../widgets/cover_art.dart';
import '../widgets/empty_state.dart';
import '../widgets/section_label.dart';

/// Repeat modes offered by the now-playing screen.
enum RepeatMode {
  /// Repeat is off.
  off,

  /// Repeat the whole queue.
  all,

  /// Repeat the current track.
  one,
}

/// Now-playing screen.
///
/// Presentational: playback state and actions come from the screen that owns
/// the player. With no [track] it shows the honest empty state, which is what
/// happens until the shell wires the player in.
class PlayerScreen extends StatelessWidget {
  const PlayerScreen({
    super.key,
    this.track,
    this.position = Duration.zero,
    this.duration,
    this.playing = false,
    this.buffering = false,
    this.error,
    this.queue = const <Track>[],
    this.queueIndex = 0,
    this.shuffle = false,
    this.repeat = RepeatMode.off,
    this.volume,
    this.onTogglePlay,
    this.onPrevious,
    this.onNext,
    this.onSeek,
    this.onShuffleChanged,
    this.onRepeatChanged,
    this.onVolumeChanged,
    this.onQueueSelect,
  });

  /// Track being played; null renders the empty state.
  final Track? track;

  /// Current playback position.
  final Duration position;

  /// Stream length. Falls back to [Track.duration] when null.
  final Duration? duration;

  final bool playing;
  final bool buffering;

  /// Short, already-localized failure message.
  final String? error;

  /// Effective queue order, with [queueIndex] as the current item.
  final List<Track> queue;
  final int queueIndex;

  final bool shuffle;
  final RepeatMode repeat;

  /// 0..1, or null to hide the volume row.
  final double? volume;

  final VoidCallback? onTogglePlay;
  final VoidCallback? onPrevious;
  final VoidCallback? onNext;
  final ValueChanged<Duration>? onSeek;
  final ValueChanged<bool>? onShuffleChanged;
  final ValueChanged<RepeatMode>? onRepeatChanged;
  final ValueChanged<double>? onVolumeChanged;
  final ValueChanged<int>? onQueueSelect;

  @override
  Widget build(BuildContext context) {
    final current = track;
    return Scaffold(
      appBar: AppBar(title: const Text('Tocando agora')),
      body: SafeArea(
        top: false,
        child: Padding(
          padding: const EdgeInsets.fromLTRB(
            AppSpacing.lg,
            AppSpacing.md,
            AppSpacing.lg,
            AppSpacing.lg,
          ),
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              const SectionLabel(index: '02', label: 'Tocando agora'),
              const SizedBox(height: AppSpacing.md),
              Expanded(
                child: current == null
                    ? const EmptyState(
                        icon: Icons.graphic_eq,
                        title: 'Nada tocando',
                        message: 'Escolha uma faixa na busca para começar.',
                      )
                    : _buildContent(context, current),
              ),
            ],
          ),
        ),
      ),
    );
  }

  Widget _buildContent(BuildContext context, Track current) {
    return LayoutBuilder(
      builder: (context, constraints) {
        final cover = AspectRatio(
          aspectRatio: 1,
          child: CoverArt(seed: current.id, label: current.title),
        );
        final details = _buildDetails(context, current);

        // Below 720 the player is a centered column; above it, cover and
        // controls sit side by side so a tablet does not waste width.
        if (constraints.maxWidth >= 720) {
          return SingleChildScrollView(
            child: Row(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Expanded(
                  child: Center(
                    child: ConstrainedBox(
                      constraints: const BoxConstraints(maxWidth: 360),
                      child: cover,
                    ),
                  ),
                ),
                const SizedBox(width: AppSpacing.xxl),
                Expanded(child: details),
              ],
            ),
          );
        }

        return SingleChildScrollView(
          child: Center(
            child: SizedBox(
              width: math.min(constraints.maxWidth, 420.0),
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.stretch,
                children: [
                  Center(
                    child: ConstrainedBox(
                      constraints: const BoxConstraints(maxWidth: 360),
                      child: cover,
                    ),
                  ),
                  const SizedBox(height: AppSpacing.lg),
                  details,
                ],
              ),
            ),
          ),
        );
      },
    );
  }

  Widget _buildDetails(BuildContext context, Track current) {
    final tokens = context.tokens;
    final total = duration ?? current.duration;
    return Column(
      mainAxisSize: MainAxisSize.min,
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        Text(
          current.title,
          maxLines: 2,
          overflow: TextOverflow.ellipsis,
          style: context.textTheme.headlineMedium,
        ),
        const SizedBox(height: AppSpacing.xxs),
        Text(
          current.artist,
          maxLines: 1,
          overflow: TextOverflow.ellipsis,
          style: context.textTheme.bodyLarge?.copyWith(color: tokens.inkSoft),
        ),
        const SizedBox(height: AppSpacing.lg),
        if (error != null) ...[
          _ErrorBanner(message: error!),
          const SizedBox(height: AppSpacing.md),
        ],
        _SeekSlider(
          position: position,
          duration: total,
          buffering: buffering,
          onSeek: onSeek,
        ),
        const SizedBox(height: AppSpacing.xs),
        _TransportControls(
          playing: playing,
          shuffle: shuffle,
          repeat: repeat,
          onTogglePlay: onTogglePlay,
          onPrevious: onPrevious,
          onNext: onNext,
          onShuffleChanged: onShuffleChanged,
          onRepeatChanged: onRepeatChanged,
        ),
        if (volume != null && onVolumeChanged != null) ...[
          const SizedBox(height: AppSpacing.md),
          _VolumeRow(volume: volume!, onChanged: onVolumeChanged!),
        ],
        const SizedBox(height: AppSpacing.md),
        const Divider(height: 1),
        _QueueRow(
          count: queue.length,
          onTap: queue.isEmpty ? null : () => _openQueue(context),
        ),
      ],
    );
  }

  void _openQueue(BuildContext context) {
    final select = onQueueSelect;
    showModalBottomSheet<void>(
      context: context,
      showDragHandle: true,
      isScrollControlled: true,
      useSafeArea: true,
      builder: (sheetContext) {
        return FractionallySizedBox(
          heightFactor: 0.72,
          child: _QueueSheet(
            queue: queue,
            currentIndex: queueIndex,
            onSelect: select == null
                ? null
                : (index) {
                    Navigator.of(sheetContext).pop();
                    select!(index);
                  },
          ),
        );
      },
    );
  }
}

/// "1:05", or "1:02:05" for long tracks. Mono plus tabular figures keep the
/// width steady while the number changes.
String _formatTime(Duration value) {
  final total = value.isNegative ? 0 : value.inSeconds;
  final hours = total ~/ 3600;
  final minutes = (total % 3600) ~/ 60;
  final seconds = (total % 60).toString().padLeft(2, '0');
  if (hours > 0) {
    return '$hours:${minutes.toString().padLeft(2, '0')}:$seconds';
  }
  return '$minutes:$seconds';
}

/// Seek slider with an optimistic value while dragging.
class _SeekSlider extends StatefulWidget {
  const _SeekSlider({
    super.key,
    required this.position,
    required this.duration,
    required this.buffering,
    required this.onSeek,
  });

  final Duration position;
  final Duration? duration;
  final bool buffering;
  final ValueChanged<Duration>? onSeek;

  @override
  State<_SeekSlider> createState() => _SeekSliderState();
}

class _SeekSliderState extends State<_SeekSlider> {
  /// Optimistic value while the user drags, in milliseconds.
  double? _dragMs;

  @override
  Widget build(BuildContext context) {
    final tokens = context.tokens;
    final total = widget.duration ?? Duration.zero;
    final maxMs = total.inMilliseconds.toDouble();
    final hasTotal = maxMs > 0;
    final canSeek = widget.onSeek != null && hasTotal;
    final raw = _dragMs ?? widget.position.inMilliseconds.toDouble();
    final value = hasTotal ? raw.clamp(0.0, maxMs).toDouble() : 0.0;
    final shown = Duration(milliseconds: value.round());

    // labelMedium is the mono style, so the digits are already tabular and
    // the elapsed/total pair does not jitter as the time changes.
    final timeStyle = context.textTheme.labelMedium?.copyWith(
      color: tokens.muted,
    );

    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        SliderTheme(
          data: SliderTheme.of(context).copyWith(
            trackHeight: 2,
            thumbShape: const RoundSliderThumbShape(enabledThumbRadius: 5),
            overlayShape: const RoundSliderOverlayShape(overlayRadius: 16),
          ),
          child: MergeSemantics(
            child: Semantics(
              label: 'Posição da faixa',
              child: Slider(
                value: value,
                max: hasTotal ? maxMs : 1.0,
                onChanged: canSeek
                    ? (next) => setState(() => _dragMs = next)
                    : null,
                onChangeEnd: canSeek
                    ? (next) {
                        widget.onSeek!(Duration(milliseconds: next.round()));
                        setState(() => _dragMs = null);
                      }
                    : null,
                semanticFormatterCallback: (next) =>
                    _formatTime(Duration(milliseconds: next.round())),
              ),
            ),
          ),
        ),
        Padding(
          padding: const EdgeInsets.symmetric(horizontal: AppSpacing.xxs),
          child: Row(
            children: [
              Text(_formatTime(shown), style: timeStyle),
              const SizedBox(width: AppSpacing.xs),
              Expanded(
                child: widget.buffering
                    ? _BufferingLabel(style: timeStyle)
                    : const SizedBox.shrink(),
              ),
              const SizedBox(width: AppSpacing.xs),
              Text(hasTotal ? _formatTime(total) : '--:--', style: timeStyle),
            ],
          ),
        ),
      ],
    );
  }
}

class _BufferingLabel extends StatelessWidget {
  const _BufferingLabel({super.key, required this.style});

  final TextStyle? style;

  @override
  Widget build(BuildContext context) {
    final tokens = context.tokens;
    return Row(
      mainAxisAlignment: MainAxisAlignment.center,
      children: [
        ExcludeSemantics(
          child: SizedBox(
            width: 10,
            height: 10,
            child: CircularProgressIndicator(
              strokeWidth: 1.5,
              color: tokens.muted,
            ),
          ),
        ),
        const SizedBox(width: AppSpacing.xxs),
        Flexible(
          child: Text(
            'Carregando',
            maxLines: 1,
            overflow: TextOverflow.ellipsis,
            style: style,
          ),
        ),
      ],
    );
  }
}

/// Play/pause, previous/next and the two mode toggles.
class _TransportControls extends StatelessWidget {
  const _TransportControls({
    super.key,
    required this.playing,
    required this.shuffle,
    required this.repeat,
    required this.onTogglePlay,
    required this.onPrevious,
    required this.onNext,
    required this.onShuffleChanged,
    required this.onRepeatChanged,
  });

  final bool playing;
  final bool shuffle;
  final RepeatMode repeat;
  final VoidCallback? onTogglePlay;
  final VoidCallback? onPrevious;
  final VoidCallback? onNext;
  final ValueChanged<bool>? onShuffleChanged;
  final ValueChanged<RepeatMode>? onRepeatChanged;

  static RepeatMode _nextRepeat(RepeatMode mode) => switch (mode) {
        RepeatMode.off => RepeatMode.all,
        RepeatMode.all => RepeatMode.one,
        RepeatMode.one => RepeatMode.off,
      };

  static String _repeatLabel(RepeatMode mode) => switch (mode) {
        RepeatMode.off => 'Repetir desligado',
        RepeatMode.all => 'Repetir fila',
        RepeatMode.one => 'Repetir faixa',
      };

  @override
  Widget build(BuildContext context) {
    final tokens = context.tokens;
    final accent = Theme.of(context).colorScheme.primary;
    final shuffleChanged = onShuffleChanged;
    final repeatChanged = onRepeatChanged;

    return Row(
      mainAxisAlignment: MainAxisAlignment.center,
      children: [
        _ModeButton(
          icon: Icons.shuffle,
          active: shuffle,
          tooltip: shuffle ? 'Aleatório ligado' : 'Aleatório desligado',
          onPressed:
              shuffleChanged == null ? null : () => shuffleChanged!(!shuffle),
        ),
        IconButton(
          iconSize: 32,
          icon: const Icon(Icons.skip_previous),
          tooltip: 'Anterior',
          onPressed: onPrevious,
        ),
        IconButton.filled(
          iconSize: 32,
          icon: Icon(playing ? Icons.pause : Icons.play_arrow),
          tooltip: playing ? 'Pausar' : 'Tocar',
          onPressed: onTogglePlay,
          style: IconButton.styleFrom(
            backgroundColor: accent,
            foregroundColor: tokens.onSignal,
            disabledBackgroundColor: tokens.line,
            disabledForegroundColor: tokens.muted,
            minimumSize: const Size(64, 64),
            shape: const CircleBorder(),
          ),
        ),
        IconButton(
          iconSize: 32,
          icon: const Icon(Icons.skip_next),
          tooltip: 'Próxima',
          onPressed: onNext,
        ),
        _ModeButton(
          icon: repeat == RepeatMode.one ? Icons.repeat_one : Icons.repeat,
          active: repeat != RepeatMode.off,
          tooltip: _repeatLabel(repeat),
          onPressed: repeatChanged == null
              ? null
              : () => repeatChanged!(_nextRepeat(repeat)),
        ),
      ],
    );
  }
}

/// Toggle icon with a dot under it, so the on state is a shape and not only
/// a color. The tooltip states the state in words for screen readers.
class _ModeButton extends StatelessWidget {
  const _ModeButton({
    super.key,
    required this.icon,
    required this.active,
    required this.tooltip,
    required this.onPressed,
  });

  final IconData icon;
  final bool active;
  final String tooltip;
  final VoidCallback? onPressed;

  @override
  Widget build(BuildContext context) {
    final accent = Theme.of(context).colorScheme.primary;
    return IconButton(
      tooltip: tooltip,
      onPressed: onPressed,
      icon: Stack(
        alignment: Alignment.bottomCenter,
        clipBehavior: Clip.none,
        children: [
          Icon(icon, color: active ? accent : null),
          if (active)
            Positioned(
              bottom: -2,
              child: Container(
                width: 4,
                height: 4,
                decoration: BoxDecoration(
                  color: accent,
                  shape: BoxShape.circle,
                ),
              ),
            ),
        ],
      ),
    );
  }
}

class _VolumeRow extends StatelessWidget {
  const _VolumeRow({super.key, required this.volume, required this.onChanged});

  final double volume;
  final ValueChanged<double> onChanged;

  @override
  Widget build(BuildContext context) {
    final tokens = context.tokens;
    final value = volume.clamp(0.0, 1.0).toDouble();
    final IconData icon;
    if (value == 0) {
      icon = Icons.volume_off;
    } else if (value < 0.5) {
      icon = Icons.volume_down;
    } else {
      icon = Icons.volume_up;
    }
    return Row(
      children: [
        ExcludeSemantics(
          child: Icon(icon, size: 20, color: tokens.muted),
        ),
        const SizedBox(width: AppSpacing.xs),
        Expanded(
          child: MergeSemantics(
            child: Semantics(
              label: 'Volume',
              child: Slider(
                value: value,
                semanticFormatterCallback: (next) =>
                    '${(next * 100).round()}%',
                onChanged: onChanged,
              ),
            ),
          ),
        ),
      ],
    );
  }
}

class _ErrorBanner extends StatelessWidget {
  const _ErrorBanner({super.key, required this.message});

  final String message;

  @override
  Widget build(BuildContext context) {
    final tokens = context.tokens;
    return Container(
      padding: const EdgeInsets.all(AppSpacing.sm),
      decoration: BoxDecoration(
        color: tokens.danger.withValues(alpha: 0.08),
        border: Border.all(color: tokens.danger.withValues(alpha: 0.5)),
        borderRadius: BorderRadius.circular(AppRadii.control),
      ),
      child: Row(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Icon(Icons.error_outline, size: 18, color: tokens.danger),
          const SizedBox(width: AppSpacing.xs),
          Expanded(
            child: Text(
              message,
              style: context.textTheme.bodySmall?.copyWith(
                color: tokens.danger,
              ),
            ),
          ),
        ],
      ),
    );
  }
}

class _QueueRow extends StatelessWidget {
  const _QueueRow({super.key, required this.count, required this.onTap});

  final int count;
  final VoidCallback? onTap;

  @override
  Widget build(BuildContext context) {
    final tokens = context.tokens;
    final enabled = onTap != null;
    return InkWell(
      onTap: onTap,
      borderRadius: BorderRadius.circular(AppRadii.control),
      child: Padding(
        padding: const EdgeInsets.symmetric(
          horizontal: AppSpacing.xxs,
          vertical: AppSpacing.sm,
        ),
        child: Row(
          children: [
            Icon(
              Icons.queue_music,
              color: enabled ? tokens.inkSoft : tokens.muted,
            ),
            const SizedBox(width: AppSpacing.sm),
            Expanded(
              child: Text(
                'Fila',
                style: context.textTheme.titleSmall?.copyWith(
                  color: enabled ? tokens.ink : tokens.muted,
                ),
              ),
            ),
            Text('$count', style: context.textTheme.labelMedium),
            const SizedBox(width: AppSpacing.xxs),
            Icon(
              Icons.chevron_right,
              color: enabled ? tokens.muted : tokens.line,
            ),
          ],
        ),
      ),
    );
  }
}

class _QueueSheet extends StatelessWidget {
  const _QueueSheet({
    super.key,
    required this.queue,
    required this.currentIndex,
    required this.onSelect,
  });

  final List<Track> queue;
  final int currentIndex;
  final ValueChanged<int>? onSelect;

  @override
  Widget build(BuildContext context) {
    final select = onSelect;
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        Padding(
          padding: const EdgeInsets.fromLTRB(
            AppSpacing.lg,
            0,
            AppSpacing.lg,
            AppSpacing.sm,
          ),
          child: Row(
            children: [
              Expanded(
                child: Text('Fila', style: context.textTheme.titleLarge),
              ),
              Text('${queue.length}', style: context.textTheme.labelMedium),
            ],
          ),
        ),
        const Divider(height: 1),
        Expanded(
          child: queue.isEmpty
              ? const EmptyState(
                  icon: Icons.queue_music,
                  title: 'Fila vazia',
                  message: 'As próximas faixas vão aparecer aqui.',
                )
              : ListView.separated(
                  padding: const EdgeInsets.symmetric(
                    vertical: AppSpacing.xs,
                  ),
                  itemCount: queue.length,
                  separatorBuilder: (context, index) => const Divider(
                    height: 1,
                    indent: AppSpacing.lg,
                    endIndent: AppSpacing.lg,
                  ),
                  itemBuilder: (context, index) {
                    final track = queue[index];
                    final current = index == currentIndex;
                    return ListTile(
                      selected: current,
                      leading: current
                          ? const Icon(
                              Icons.graphic_eq,
                              semanticLabel: 'Tocando',
                            )
                          : Text(
                              '${index + 1}'.padLeft(2, '0'),
                              style: context.textTheme.labelMedium,
                            ),
                      title: Text(
                        track.title,
                        maxLines: 1,
                        overflow: TextOverflow.ellipsis,
                      ),
                      subtitle: Text(
                        track.artist,
                        maxLines: 1,
                        overflow: TextOverflow.ellipsis,
                      ),
                      trailing: Text(
                        track.durationLabel,
                        style: context.textTheme.labelMedium,
                      ),
                      onTap: select == null ? null : () => select!(index),
                    );
                  },
                ),
        ),
      ],
    );
  }
}
