import 'package:flutter/material.dart';

import '../theme.dart';

/// Three dots previewing a theme's paper, ink and accent.
///
/// Purely decorative: the theme name is always shown as text next to it, so
/// assistive tech is told nothing about the dots.
class ThemeSwatch extends StatelessWidget {
  const ThemeSwatch({super.key, required this.tokens, this.dotSize = 14});

  final RustSoundTokens tokens;
  final double dotSize;

  @override
  Widget build(BuildContext context) {
    final ring = context.tokens.lineStrong;
    return ExcludeSemantics(
      child: SizedBox(
        width: AppSpacing.xxl,
        height: dotSize,
        child: Row(
          mainAxisAlignment: MainAxisAlignment.spaceBetween,
          children: [
            _Dot(color: tokens.paper, ring: ring, size: dotSize),
            _Dot(color: tokens.ink, ring: ring, size: dotSize),
            _Dot(color: tokens.signal, ring: ring, size: dotSize),
          ],
        ),
      ),
    );
  }
}

class _Dot extends StatelessWidget {
  const _Dot({required this.color, required this.ring, required this.size});

  final Color color;
  final Color ring;
  final double size;

  @override
  Widget build(BuildContext context) {
    return Container(
      width: size,
      height: size,
      decoration: BoxDecoration(
        color: color,
        shape: BoxShape.circle,
        // Without the ring, a theme whose paper matches the current background
        // would show an invisible dot.
        border: Border.all(color: ring),
      ),
    );
  }
}
