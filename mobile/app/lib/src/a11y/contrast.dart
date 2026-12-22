// WCAG 2.2 contrast helpers shared by the shell and its tests.
//
// The numbers that justify a token choice should be reproducible, not a claim
// in a comment, so the same code computes them in the app and in the test.

import 'dart:math' as math;

import 'package:flutter/material.dart';

import '../theme.dart';

/// Minimum contrast for normal-size text (WCAG 2.2, success criterion 1.4.3).
const double minTextContrast = 4.5;

/// Minimum for large text (1.4.3) and essential graphics such as icons,
/// focus rings and control boundaries (1.4.11).
const double minGraphicsContrast = 3;

/// Relative luminance of an opaque sRGB color, per WCAG 2.2.
///
/// Delegates to Flutter's implementation, which already applies the sRGB
/// linearization and the 0.2126/0.7152/0.0722 coefficients.
double relativeLuminance(Color color) => color.computeLuminance();

/// Contrast ratio between two opaque colors, from 1:1 to 21:1.
double contrastRatio(Color a, Color b) {
  final la = relativeLuminance(a);
  final lb = relativeLuminance(b);
  return (math.max(la, lb) + 0.05) / (math.min(la, lb) + 0.05);
}

/// Composites [foreground] over [background] exactly as the UI paints it, so a
/// translucent token is measured on its real result instead of its raw color.
Color composite(Color foreground, Color background) =>
    Color.alphaBlend(foreground, background);

/// A foreground/background pairing the shell really draws, with the ratio it
/// must reach.
@immutable
class ContrastPair {
  const ContrastPair(
    this.id,
    this.foreground,
    this.background, {
    this.minimum = minTextContrast,
    this.note,
  });

  /// Stable identifier used by tests and the vault contrast table.
  final String id;
  final Color foreground;
  final Color background;
  final double minimum;

  /// Why the pair has this threshold, when it is not obvious.
  final String? note;

  double get ratio => contrastRatio(foreground, background);

  bool get passes => ratio >= minimum;

  @override
  String toString() => '$id: ${ratio.toStringAsFixed(2)} (min $minimum)';
}

/// Every token pairing the mobile shell can paint for [appTheme].
///
/// Pairs are included even when they are known to be decorative or exempt, so
/// the vault table always shows measured values instead of a filtered list that
/// hides a regression. Pairs that are not text use [minGraphicsContrast], and
/// purely decorative hairlines use a minimum of 0.
List<ContrastPair> contrastPairs(AppTheme appTheme) {
  final tokens = appTheme.tokens;
  final accent = appTheme.accentFill;
  // Mirrors the ListTile selected background in RustSoundTheme.
  final selectedSurface = composite(accent.withValues(alpha: 0.08), tokens.paper);
  // Mirrors ColorScheme.errorContainer in RustSoundTheme.
  final errorSurface = composite(tokens.danger.withValues(alpha: 0.14), tokens.paper);

  return <ContrastPair>[
    // Text on the two surfaces that carry it.
    ContrastPair('ink/paper', tokens.ink, tokens.paper),
    ContrastPair('ink/raised', tokens.ink, tokens.raised),
    ContrastPair('inkSoft/paper', tokens.inkSoft, tokens.paper),
    ContrastPair('inkSoft/raised', tokens.inkSoft, tokens.raised),
    ContrastPair('muted/paper', tokens.muted, tokens.paper),
    ContrastPair('muted/raised', tokens.muted, tokens.raised),
    // Accent: filled controls, links, selected rows and the check mark.
    ContrastPair('onSignal/accent', tokens.onSignal, accent),
    ContrastPair('accent/paper', accent, tokens.paper),
    ContrastPair('accent/selectedSurface', accent, selectedSurface),
    ContrastPair('ink/selectedSurface', tokens.ink, selectedSurface),
    // Secondary accent and inverted surfaces (snackbars, tooltips).
    ContrastPair('moss/paper', tokens.moss, tokens.paper),
    ContrastPair('paper/moss', tokens.paper, tokens.moss),
    ContrastPair('onInverse/inverse', tokens.onInverse, tokens.inverse),
    // SnackBar actions use ColorScheme.inversePrimary on inverseSurface.
    ContrastPair(
      'signal/inverse',
      tokens.signal,
      tokens.inverse,
      note: 'SnackBar action text (inversePrimary on inverseSurface)',
    ),
    // Errors: text on paper, on panels and on the error container.
    ContrastPair('danger/paper', tokens.danger, tokens.paper),
    ContrastPair('danger/raised', tokens.danger, tokens.raised),
    ContrastPair('onDanger/danger', tokens.onDanger, tokens.danger),
    ContrastPair('danger/errorSurface', tokens.danger, errorSurface),
    // ColorScheme.tertiary is the raw signal in every theme.
    ContrastPair('onSignal/signal', tokens.onSignal, tokens.signal),
    ContrastPair('onSignal/signalDeep', tokens.onSignal, tokens.signalDeep),
    // Non-text uses: slider track and thumb, progress, focus ring.
    ContrastPair(
      'signal/paper (graphic)',
      tokens.signal,
      tokens.paper,
      minimum: minGraphicsContrast,
      note: 'Thumb, progress and focus ring; text uses accentFill',
    ),
    // Decorative or exempt pairings, kept only so the table is complete.
    ContrastPair('line/paper', tokens.line, tokens.paper, minimum: 0, note: 'decorative hairline'),
    ContrastPair('lineStrong/paper', tokens.lineStrong, tokens.paper, minimum: 0, note: 'decorative; EmptyState icon'),
    ContrastPair(
      'muted/line (disabled)',
      tokens.muted,
      tokens.line,
      minimum: 0,
      note: 'disabled content is exempt from 1.4.3',
    ),
  ];
}
