import 'dart:math' as math;

import 'package:flutter/material.dart';

import '../theme.dart';

/// Generated cover art: a stable tint from [seed] plus the first character of
/// [label].
///
/// Nothing is fetched or bundled, so the placeholder is cheap, works offline
/// and stays identical for the same track across rebuilds and themes. It is
/// decorative: callers always show the title next to it, so it is hidden from
/// the accessibility tree.
class CoverArt extends StatelessWidget {
  const CoverArt({
    super.key,
    required this.seed,
    required this.label,
    this.radius = AppRadii.card,
  });

  /// Stable string used to pick the tint, usually the track id.
  final String seed;

  /// Text whose first character is drawn, usually the title.
  final String label;

  /// Corner radius; the mini player uses [AppRadii.control].
  final double radius;

  // Small polynomial hash. 31 keeps the product exact even on the web build,
  // and the result is stable across runs, unlike Object.hashCode.
  static int _hash(String value) {
    var hash = 0;
    for (final unit in value.codeUnits) {
      hash = (hash * 31 + unit) & 0x7fffffff;
    }
    return hash;
  }

  static String _initial(String value) {
    final trimmed = value.trim();
    if (trimmed.isEmpty) return '♪';
    // First rune, not first code unit, so emoji and accents stay whole.
    return String.fromCharCode(trimmed.runes.first).toUpperCase();
  }

  @override
  Widget build(BuildContext context) {
    final tokens = context.tokens;
    final hue = (_hash(seed) % 360).toDouble();
    // Saturation and lightness are pinned per theme so the initial keeps AA
    // contrast against the tint in all four palettes; only the hue varies.
    final tint = HSLColor.fromAHSL(
      1.0,
      hue,
      0.3,
      tokens.isDark ? 0.24 : 0.82,
    ).toColor();

    return LayoutBuilder(
      builder: (context, constraints) {
        final width =
            constraints.hasBoundedWidth ? constraints.maxWidth : 320.0;
        final height =
            constraints.hasBoundedHeight ? constraints.maxHeight : 320.0;
        final fontSize = (math.min(width, height) * 0.36)
            .clamp(16.0, 96.0)
            .toDouble();
        return ExcludeSemantics(
          child: DecoratedBox(
            decoration: BoxDecoration(
              color: tint,
              borderRadius: BorderRadius.circular(radius),
              border: Border.all(color: tokens.line),
            ),
            child: Center(
              child: Text(
                _initial(label),
                style: context.textTheme.displaySmall?.copyWith(
                  fontSize: fontSize,
                  color: tokens.ink,
                ),
              ),
            ),
          ),
        );
      },
    );
  }
}
