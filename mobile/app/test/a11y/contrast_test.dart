import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:rustsound_mobile/src/a11y/contrast.dart';
import 'package:rustsound_mobile/src/theme.dart';

void main() {
  test('contrast ratio matches the WCAG reference extremes', () {
    expect(contrastRatio(Colors.black, Colors.white), closeTo(21, 0.01));
    expect(contrastRatio(Colors.white, Colors.black), closeTo(21, 0.01));
    expect(contrastRatio(Colors.white, Colors.white), closeTo(1, 0.001));
  });

  test('translucent foregrounds are measured after compositing', () {
    final halfBlack = Colors.black.withValues(alpha: 0.5);
    final overWhite = composite(halfBlack, Colors.white);
    expect(overWhite, isNot(Colors.black));
    expect(contrastRatio(overWhite, Colors.white), greaterThan(1));
    expect(
      contrastRatio(overWhite, Colors.white),
      lessThan(contrastRatio(Colors.black, Colors.white)),
    );
  });

  test('every token pair meets its minimum in the four themes', () {
    // Documented exceptions. Each one has a finding in the a11y vault note;
    // the test asserts they still fail so a silent fix also updates the note.
    const knownFailures = <String>{
      'claro: onSignal/signal',
      'claro: signal/inverse',
      'brancoVerde: signal/inverse',
    };

    for (final theme in AppTheme.values) {
      for (final pair in contrastPairs(theme)) {
        final id = '${theme.name}: ${pair.id}';
        final measured =
            '$id measured ${pair.ratio.toStringAsFixed(2)}, needs ${pair.minimum}';
        if (knownFailures.contains(id)) {
          expect(
            pair.passes,
            isFalse,
            reason: '$id is listed as a known failure but now passes; '
                'remove it from the note and from this set',
          );
        } else {
          expect(pair.passes, isTrue, reason: measured);
        }
      }
    }
  });

  test('the accent used for text and controls passes AA in every theme', () {
    for (final theme in AppTheme.values) {
      expect(
        contrastRatio(theme.accentFill, theme.tokens.paper),
        greaterThanOrEqualTo(minTextContrast),
        reason: '${theme.name}: accent on paper',
      );
      expect(
        contrastRatio(theme.tokens.onSignal, theme.accentFill),
        greaterThanOrEqualTo(minTextContrast),
        reason: '${theme.name}: onSignal on accent',
      );
    }
  });
}
