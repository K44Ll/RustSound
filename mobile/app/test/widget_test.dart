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
}
