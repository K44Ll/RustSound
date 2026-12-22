import 'package:flutter_test/flutter_test.dart';
import 'package:rustsound_mobile/src/theme.dart';
import 'package:rustsound_mobile/src/theme_preference.dart';

void main() {
  test('fixed preferences compare by theme', () {
    expect(
      const ThemePreference.fixed(AppTheme.claro),
      const ThemePreference.fixed(AppTheme.claro),
    );
    expect(
      const ThemePreference.fixed(AppTheme.claro),
      isNot(const ThemePreference.fixed(AppTheme.escuro)),
    );
  });

  test('follow system is equal to itself and to no fixed theme', () {
    expect(
      const ThemePreference.followSystem(),
      const ThemePreference.followSystem(),
    );
    for (final theme in AppTheme.values) {
      expect(
        const ThemePreference.followSystem(),
        isNot(ThemePreference.fixed(theme)),
      );
    }
  });

  test('labels are the pt-BR copy shown in settings', () {
    expect(const ThemePreference.followSystem().label, 'Seguir o sistema');
    expect(
      ThemePreference.fixed(AppTheme.pretoVerde).label,
      'Preto e verde',
    );
    expect(ThemePreference.fixed(AppTheme.claro).followsSystem, isFalse);
    expect(const ThemePreference.followSystem().followsSystem, isTrue);
  });
}
