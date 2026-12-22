import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:rustsound_mobile/src/backend/music_backend.dart';
import 'package:rustsound_mobile/src/screens/library_screen.dart';
import 'package:rustsound_mobile/src/theme.dart';

Widget _app(Widget home) =>
    MaterialApp(theme: AppTheme.escuro.themeData, home: home);

void main() {
  testWidgets('biblioteca vazia mantém o estado vazio e esconde os filtros',
      (tester) async {
    await tester.pumpWidget(_app(const LibraryScreen()));

    expect(find.text('Nada salvo ainda'), findsOneWidget);
    expect(find.byType(ChoiceChip), findsNothing);
  });

  testWidgets('biblioteca lista faixas com duração e filtros', (tester) async {
    await tester.pumpWidget(
      _app(
        const LibraryScreen(
          data: LibraryData(
            tracks: [
              Track(
                id: 't1',
                title: 'Uma faixa',
                artist: 'Um artista',
                duration: Duration(minutes: 1, seconds: 2),
              ),
            ],
          ),
        ),
      ),
    );

    expect(find.text('Uma faixa'), findsOneWidget);
    expect(find.text('1:02'), findsOneWidget);
    expect(find.text('Faixas'), findsOneWidget);
    expect(find.text('Nada salvo ainda'), findsNothing);
  });
}
