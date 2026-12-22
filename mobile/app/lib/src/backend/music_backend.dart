import 'package:flutter/foundation.dart';

import '../rust/api.dart' as rust_api;

/// Boundary between the Flutter shell and the Rust core.
///
/// The production adapter is [RustBackend]; [DemoBackend] keeps the shell
/// buildable and testable without the native library. The UI only depends on
/// this interface, so it does not change when the backend does.
abstract interface class MusicBackend {
  Future<List<Track>> search(String query);

  /// Direct audio URL for [videoId], or null when the backend has none.
  Future<String?> resolveStream(String videoId);
}

@immutable
class Track {
  const Track({
    required this.id,
    required this.title,
    required this.artist,
    this.duration = Duration.zero,
  });

  final String id;
  final String title;
  final String artist;
  final Duration duration;

  String get durationLabel {
    final minutes = duration.inMinutes;
    final seconds = duration.inSeconds.remainder(60).toString().padLeft(2, '0');
    return '$minutes:$seconds';
  }
}

/// Local placeholder so the shell can be built and reviewed before the FFI
/// bindings exist. It never pretends to have reached YouTube.
class DemoBackend implements MusicBackend {
  static const _catalog = [
    Track(id: 'demo-1', title: 'One More Time', artist: 'Daft Punk', duration: Duration(minutes: 5, seconds: 22)),
    Track(id: 'demo-2', title: 'Veridis Quo', artist: 'Daft Punk', duration: Duration(minutes: 5, seconds: 46)),
    Track(id: 'demo-3', title: 'Around the World', artist: 'Daft Punk', duration: Duration(minutes: 4, seconds: 2)),
  ];

  @override
  Future<String?> resolveStream(String videoId) async => null;

  @override
  Future<List<Track>> search(String query) async {
    await Future<void>.delayed(const Duration(milliseconds: 150));
    final normalized = query.trim().toLowerCase();
    if (normalized.isEmpty) return const [];
    return _catalog
        .where((track) =>
            track.title.toLowerCase().contains(normalized) ||
            track.artist.toLowerCase().contains(normalized))
        .toList();
  }
}

/// Calls the Rust core (`mobile/rustsound-mobile`) through the generated bridge.
class RustBackend implements MusicBackend {
  @override
  Future<String?> resolveStream(String videoId) async {
    final stream = await rust_api.resolveStream(videoId: videoId);
    return stream.url;
  }

  @override
  Future<List<Track>> search(String query) async {
    final hits = await rust_api.search(query: query, limit: 20);
    return hits
        .map((hit) => Track(
              id: hit.videoId,
              title: hit.title,
              artist: hit.artist,
              duration: Duration(seconds: hit.durationSecs?.toInt() ?? 0),
            ))
        .toList();
  }
}
