import 'package:audio_service/audio_service.dart';
import 'package:flutter/material.dart';
import 'package:just_audio/just_audio.dart';

import 'audio_handler.dart';
import 'src/rust/api.dart' as rust_api;
import 'src/rust/frb_generated.dart';

/// Boundary between the Flutter shell and the Rust core.
///
/// Today the only implementation is [DemoBackend]. The `flutter_rust_bridge`
/// adapter will implement the same interface and call
/// `mobile/rustsound-mobile` (`search`, duration formatting), so the UI does
/// not change when the native backend lands.
abstract interface class MusicBackend {
  Future<List<Track>> search(String query);

  /// Direct audio URL for [videoId], or null when the backend has none.
  Future<String?> resolveStream(String videoId);
}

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

class RustSoundApp extends StatelessWidget {
  const RustSoundApp({super.key, required this.backend, this.audioHandler});

  final MusicBackend backend;
  final RustSoundAudioHandler? audioHandler;

  @override
  Widget build(BuildContext context) {
    const amber = Color(0xFFF2A65A);
    return MaterialApp(
      title: 'RustSound',
      debugShowCheckedModeBanner: false,
      theme: ThemeData(
        brightness: Brightness.dark,
        colorScheme: ColorScheme.fromSeed(
          seedColor: amber,
          brightness: Brightness.dark,
        ).copyWith(primary: amber),
        scaffoldBackgroundColor: const Color(0xFF12100E),
        appBarTheme: const AppBarTheme(backgroundColor: Color(0xFF1B1815)),
        useMaterial3: true,
      ),
      home: HomeScreen(backend: backend, audioHandler: audioHandler),
    );
  }
}

class HomeScreen extends StatefulWidget {
  const HomeScreen({super.key, required this.backend, this.audioHandler});

  final MusicBackend backend;
  final RustSoundAudioHandler? audioHandler;

  @override
  State<HomeScreen> createState() => _HomeScreenState();
}

class _HomeScreenState extends State<HomeScreen> {
  final _query = TextEditingController();
  List<Track> _results = const [];
  Track? _current;
  bool _searching = false;
  bool _playing = false;
  String _status = 'Busque uma música para começar.';

  // Created on first use so widget tests never touch platform channels.
  AudioPlayer? _localPlayer;

  AudioPlayer get _player =>
      widget.audioHandler?.player ?? (_localPlayer ??= AudioPlayer());

  @override
  void dispose() {
    _query.dispose();
    _localPlayer?.dispose();
    super.dispose();
  }

  Future<void> _togglePlay() async {
    if (_current == null) return;
    final player = _player;
    if (player.playing) {
      await player.pause();
      if (mounted) setState(() => _playing = false);
      return;
    }
    try {
      final url = await widget.backend.resolveStream(_current!.id);
      if (url == null) {
        // Demo backend: local tone so the transport remains testable.
        if (player.audioSource == null) {
          await player.setAsset('assets/tone.wav');
        }
      } else {
        await player.setUrl(url);
      }
      await player.play();
      if (mounted) setState(() => _playing = true);
    } catch (error) {
      if (!mounted) return;
      setState(() => _status = 'Falha ao resolver o stream: $error');
    }
  }

  Future<void> _search() async {
    final query = _query.text.trim();
    if (query.isEmpty || _searching) return;
    setState(() {
      _searching = true;
      _status = 'Pesquisando…';
    });
    try {
      final tracks = await widget.backend.search(query);
      if (!mounted) return;
      setState(() {
        _searching = false;
        _results = tracks;
        _status = tracks.isEmpty
            ? 'Nenhum resultado para “$query”.'
            : '${tracks.length} resultado(s) para “$query”.';
      });
    } catch (error) {
      // A failed search must always end the busy state and be visible.
      if (!mounted) return;
      setState(() {
        _searching = false;
        _results = const [];
        _status = 'Falha na busca: $error';
      });
    }
  }

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      appBar: AppBar(title: const Text('RustSound')),
      body: Column(
        children: [
          Padding(
            padding: const EdgeInsets.all(12),
            child: Row(
              children: [
                Expanded(
                  child: TextField(
                    controller: _query,
                    textInputAction: TextInputAction.search,
                    onSubmitted: (_) => _search(),
                    decoration: const InputDecoration(
                      labelText: 'Buscar no YouTube',
                      border: OutlineInputBorder(),
                    ),
                  ),
                ),
                const SizedBox(width: 8),
                FilledButton(onPressed: _searching ? null : _search, child: const Text('Buscar')),
              ],
            ),
          ),
          Padding(
            padding: const EdgeInsets.symmetric(horizontal: 12),
            child: Align(alignment: Alignment.centerLeft, child: Text(_status)),
          ),
          const SizedBox(height: 8),
          Expanded(
            child: ListView.builder(
              itemCount: _results.length,
              itemBuilder: (context, index) {
                final track = _results[index];
                return ListTile(
                  leading: const Icon(Icons.music_note),
                  title: Text(track.title, maxLines: 1, overflow: TextOverflow.ellipsis),
                  subtitle: Text(track.artist, maxLines: 1, overflow: TextOverflow.ellipsis),
                  trailing: Text(track.durationLabel),
                  onTap: () => setState(() => _current = track),
                );
              },
            ),
          ),
        ],
      ),
      bottomNavigationBar: Material(
        color: const Color(0xFF25211D),
        child: Padding(
          padding: const EdgeInsets.all(12),
          child: Row(
            children: [
              const Icon(Icons.album),
              const SizedBox(width: 12),
              Expanded(
                child: _current == null
                    ? const Text('Nada tocando')
                    : Text(
                        '${_current!.title} — ${_current!.artist}',
                        maxLines: 1,
                        overflow: TextOverflow.ellipsis,
                      ),
              ),
              IconButton(icon: const Icon(Icons.skip_previous), onPressed: () {}),
              IconButton(
                icon: Icon(_playing ? Icons.pause : Icons.play_arrow),
                onPressed: _togglePlay,
              ),
              IconButton(icon: const Icon(Icons.skip_next), onPressed: () {}),
            ],
          ),
        ),
      ),
    );
  }
}
