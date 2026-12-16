package dev.rustsound.rustsound_mobile

import com.ryanheise.audioservice.AudioServiceActivity

// AudioServiceActivity (not FlutterActivity) is required so the background
// audio service can share the Flutter engine.
class MainActivity : AudioServiceActivity()
