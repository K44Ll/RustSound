import 'package:flutter/widgets.dart';

import 'theme.dart';

/// What "Aparência" currently means: one of the four editorial themes, or
/// whatever the operating system is using.
///
/// A single nullable field keeps "follow the system" and "a specific theme"
/// mutually exclusive by construction, instead of a bool plus an enum that can
/// disagree.
@immutable
class ThemePreference {
  const ThemePreference.followSystem() : theme = null;

  const ThemePreference.fixed(AppTheme theme) : theme = theme;

  /// The chosen theme, or null when the system decides.
  final AppTheme? theme;

  /// Theme paired with a light system while following it.
  static const AppTheme systemLight = AppTheme.claro;

  /// Theme paired with a dark system while following it.
  static const AppTheme systemDark = AppTheme.escuro;

  bool get followsSystem => theme == null;

  /// pt-BR name shown in settings and in the picker.
  String get label => theme?.label ?? 'Seguir o sistema';

  @override
  bool operator ==(Object other) =>
      other is ThemePreference && other.theme == theme;

  @override
  int get hashCode => theme.hashCode;
}

/// Shares the app-level theme preference with pushed routes.
///
/// The app root owns the preference, but Configurações is pushed by the home
/// screen, which has no reason to know about it. An inherited widget lets that
/// route read and change the preference without threading new parameters
/// through every screen in between.
class ThemePreferenceScope extends InheritedWidget {
  const ThemePreferenceScope({
    super.key,
    required this.preference,
    required this.onChanged,
    required super.child,
  });

  final ThemePreference preference;
  final ValueChanged<ThemePreference> onChanged;

  /// Reads the scope and rebuilds on change; for build methods.
  static ThemePreferenceScope? maybeOf(BuildContext context) =>
      context.dependOnInheritedWidgetOfExactType<ThemePreferenceScope>();

  /// Reads the scope without registering a dependency; for event handlers.
  static ThemePreferenceScope? read(BuildContext context) =>
      context.getInheritedWidgetOfExactType<ThemePreferenceScope>();

  @override
  bool updateShouldNotify(ThemePreferenceScope oldWidget) =>
      preference != oldWidget.preference || onChanged != oldWidget.onChanged;
}
