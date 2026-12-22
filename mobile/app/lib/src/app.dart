import 'package:flutter/material.dart';

import '../audio_handler.dart';
import 'backend/music_backend.dart';
import 'screens/home_screen.dart';
import 'theme.dart';
import 'theme_preference.dart';

/// Application root: owns the selected theme and the Material app.
class RustSoundApp extends StatefulWidget {
  const RustSoundApp({
    super.key,
    required this.backend,
    this.audioHandler,
    this.initialTheme = AppTheme.escuro,
    this.followSystemOnStart = false,
  });

  final MusicBackend backend;
  final RustSoundAudioHandler? audioHandler;

  /// Theme used when [followSystemOnStart] is false.
  final AppTheme initialTheme;

  /// Starts in "seguir o sistema" instead of a fixed theme.
  final bool followSystemOnStart;

  @override
  State<RustSoundApp> createState() => _RustSoundAppState();
}

class _RustSoundAppState extends State<RustSoundApp> {
  late ThemePreference _preference = widget.followSystemOnStart
      ? const ThemePreference.followSystem()
      : ThemePreference.fixed(widget.initialTheme);

  void _changeTheme(ThemePreference preference) {
    if (preference == _preference) return;
    setState(() => _preference = preference);
  }

  @override
  Widget build(BuildContext context) {
    final selection = _preference.theme;
    // MaterialApp picks `theme` or `darkTheme` from themeMode, so both slots
    // get a palette for their own brightness. Following the system pairs claro
    // with a light system and escuro with a dark one.
    final lightTheme = (selection ?? ThemePreference.systemLight).themeData;
    final darkTheme = (selection ?? ThemePreference.systemDark).themeData;
    final themeMode = _preference.followsSystem
        ? ThemeMode.system
        : (selection!.tokens.isDark ? ThemeMode.dark : ThemeMode.light);

    // The app root sits above the MediaQuery MaterialApp creates, so reduce
    // motion comes from the platform unless an outer MediaQuery provides it
    // (tests, embedding).
    final media = MediaQuery.maybeOf(context);
    final reduceMotion = media?.disableAnimations ??
        WidgetsBinding
            .instance
            .platformDispatcher
            .accessibilityFeatures
            .disableAnimations;

    return ThemePreferenceScope(
      preference: _preference,
      onChanged: _changeTheme,
      child: MaterialApp(
        title: 'RustSound',
        debugShowCheckedModeBanner: false,
        theme: lightTheme,
        darkTheme: darkTheme,
        themeMode: themeMode,
        themeAnimationDuration:
            reduceMotion ? Duration.zero : const Duration(milliseconds: 200),
        themeAnimationCurve: Curves.easeOut,
        home: HomeScreen(
          backend: widget.backend,
          audioHandler: widget.audioHandler,
          theme: selection ?? AppTheme.escuro,
          onThemeChanged: (theme) => _changeTheme(ThemePreference.fixed(theme)),
        ),
      ),
    );
  }
}
