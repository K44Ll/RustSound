import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:rustsound_mobile/src/theme.dart';
import 'package:rustsound_mobile/src/widgets/app_dialogs.dart';

Widget _host(Widget child, {TextScaler textScaler = TextScaler.noScaling}) {
  return MaterialApp(
    theme: AppTheme.claro.themeData,
    builder: (context, appChild) => MediaQuery(
      data: MediaQuery.of(context).copyWith(textScaler: textScaler),
      child: appChild!,
    ),
    home: Scaffold(body: child),
  );
}

/// A button that runs [onPressed] with a context under the MaterialApp.
Widget _opener(String label, void Function(BuildContext context) onPressed) {
  return Builder(
    builder: (context) => TextButton(
      onPressed: () => onPressed(context),
      child: Text(label),
    ),
  );
}

void main() {
  testWidgets('confirm dialog returns true when accepted', (tester) async {
    bool? answer;
    await tester.pumpWidget(
      _host(
        _opener('Abrir', (context) async {
          answer = await showConfirmDialog(
            context,
            title: 'Remover faixa',
            message: 'Esta ação não pode ser desfeita.',
          );
        }),
      ),
    );

    await tester.tap(find.text('Abrir'));
    await tester.pumpAndSettle();
    expect(find.text('Remover faixa'), findsOneWidget);

    await tester.tap(find.text('Confirmar'));
    await tester.pumpAndSettle();
    expect(answer, isTrue);
  });

  testWidgets('confirm dialog returns false when cancelled', (tester) async {
    bool? answer;
    await tester.pumpWidget(
      _host(
        _opener('Abrir', (context) async {
          answer = await showConfirmDialog(
            context,
            title: 'Remover faixa',
            message: 'Esta ação não pode ser desfeita.',
          );
        }),
      ),
    );

    await tester.tap(find.text('Abrir'));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Cancelar'));
    await tester.pumpAndSettle();
    expect(answer, isFalse);
  });

  testWidgets('error dialog shows the message and closes', (tester) async {
    await tester.pumpWidget(
      _host(
        _opener('Abrir', (context) {
          showErrorDialog(
            context,
            title: 'Falha na busca',
            message: 'Sem conexão com o YouTube.',
          );
        }),
      ),
    );

    await tester.tap(find.text('Abrir'));
    await tester.pumpAndSettle();
    expect(find.text('Falha na busca'), findsOneWidget);
    expect(find.text('Sem conexão com o YouTube.'), findsOneWidget);

    await tester.tap(find.text('Fechar'));
    await tester.pumpAndSettle();
    expect(find.text('Sem conexão com o YouTube.'), findsNothing);
  });

  testWidgets('about dialog shows version and license', (tester) async {
    await tester.pumpWidget(
      _host(
        _opener('Abrir', (context) {
          showAppAboutDialog(context, version: '1.0.0+1');
        }),
      ),
    );

    await tester.tap(find.text('Abrir'));
    await tester.pumpAndSettle();
    expect(find.text('Versão 1.0.0+1'), findsOneWidget);
    expect(find.text('Licença Apache-2.0'), findsOneWidget);
  });

  testWidgets('dialogs tolerate 200% text', (tester) async {
    await tester.pumpWidget(
      _host(
        _opener('Abrir', (context) {
          showAppAboutDialog(context, version: '1.0.0+1');
        }),
        textScaler: const TextScaler.linear(2),
      ),
    );

    await tester.tap(find.text('Abrir'));
    await tester.pumpAndSettle();
    expect(tester.takeException(), isNull);
  });
}
