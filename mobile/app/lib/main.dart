import 'package:audio_service/audio_service.dart';
import 'package:flutter/material.dart';

import 'audio_handler.dart';
import 'src/app.dart';
import 'src/backend/music_backend.dart';
import 'src/rust/frb_generated.dart';

// Re-exported so existing imports of `main.dart` keep working while the shell
// is split into `src/`.
export 'src/app.dart';
export 'src/backend/music_backend.dart';
export 'src/theme.dart';

Future<void> main() async {
  await RustLib.init();
  final audioHandler = await AudioService.init(
    builder: RustSoundAudioHandler.new,
    config: const AudioServiceConfig(
      androidNotificationChannelId: 'dev.rustsound.audio',
      androidNotificationChannelName: 'RustSound',
      androidNotificationOngoing: true,
    ),
  );
  runApp(RustSoundApp(backend: RustBackend(), audioHandler: audioHandler));
}
