import 'package:flutter/material.dart';

import '../audio_handler.dart';
import 'backend/music_backend.dart';
import 'screens/home_screen.dart';
import 'theme.dart';

/// Application root: owns the selected theme and the Material app.
class RustSoundApp extends StatefulWidget {
  const RustSoundApp({
    super.key,
    required this.backend,
    this.audioHandler,
    this.initialTheme = AppTheme.escuro,
  });

  final MusicBackend backend;
  final RustSoundAudioHandler? audioHandler;
  final AppTheme initialTheme;

  @override
  State<RustSoundApp> createState() => _RustSoundAppState();
}

class _RustSoundAppState extends State<RustSoundApp> {
  late AppTheme _theme = widget.initialTheme;

  @override
  Widget build(BuildContext context) {
    return MaterialApp(
      title: 'RustSound',
      debugShowCheckedModeBanner: false,
      theme: _theme.themeData,
      home: HomeScreen(
        backend: widget.backend,
        audioHandler: widget.audioHandler,
        theme: _theme,
        onThemeChanged: (theme) => setState(() => _theme = theme),
      ),
    );
  }
}
