import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:rustsound_mobile/main.dart';

void main() {
  testWidgets('shell shows the RustSound search and transport', (tester) async {
    await tester.pumpWidget(RustSoundApp(backend: DemoBackend()));

    expect(find.text('RustSound'), findsOneWidget);
    expect(find.text('Buscar no YouTube'), findsOneWidget);
    expect(find.text('Nada tocando'), findsOneWidget);
  });

  testWidgets('search renders matching tracks', (tester) async {
    await tester.pumpWidget(RustSoundApp(backend: DemoBackend()));
    await tester.enterText(find.byType(TextField), 'daft');
    await tester.tap(find.text('Buscar'));
    await tester.pumpAndSettle();

    expect(find.text('One More Time'), findsOneWidget);
    expect(find.text('Veridis Quo'), findsOneWidget);
  });

  testWidgets('empty search shows the empty state with a way back', (tester) async {
    await tester.pumpWidget(RustSoundApp(backend: DemoBackend()));
    await tester.enterText(find.byType(TextField), 'zzz');
    await tester.tap(find.text('Buscar'));
    await tester.pumpAndSettle();

    expect(find.text('Nenhum resultado'), findsOneWidget);
    expect(find.text('Limpar busca'), findsOneWidget);
  });

  testWidgets('failed search shows the error state and retries', (tester) async {
    await tester.pumpWidget(RustSoundApp(backend: _FailingBackend()));
    await tester.enterText(find.byType(TextField), 'daft');
    await tester.tap(find.text('Buscar'));
    await tester.pumpAndSettle();

    expect(find.text('Não foi possível buscar'), findsOneWidget);

    await tester.tap(find.text('Tentar de novo'));
    await tester.pumpAndSettle();
    expect(find.text('Não foi possível buscar'), findsOneWidget);
  });

  test('every theme builds a theme with the RustSound tokens attached', () {
    for (final theme in AppTheme.values) {
      final data = theme.themeData;
      expect(data.extension<RustSoundTokens>(), isNotNull);
      expect(data.useMaterial3, isTrue);
    }
  });

  testWidgets('settings switches the active theme', (tester) async {
    await tester.pumpWidget(RustSoundApp(backend: DemoBackend()));

    await tester.tap(find.byIcon(Icons.more_vert));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Configurações'));
    await tester.pumpAndSettle();

    await tester.tap(find.text('Tema'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Claro'));
    await tester.pumpAndSettle();

    final context = tester.element(find.text('Aparência'));
    expect(Theme.of(context).brightness, Brightness.light);
  });
}

/// Backend that fails every search, to exercise the error and retry states.
class _FailingBackend implements MusicBackend {
  @override
  Future<String?> resolveStream(String videoId) async => null;

  @override
  Future<List<Track>> search(String query) async => throw Exception('sem rede');
}
