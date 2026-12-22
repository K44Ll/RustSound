import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:rustsound_mobile/src/app.dart';
import 'package:rustsound_mobile/src/backend/music_backend.dart';
import 'package:rustsound_mobile/src/screens/settings_screen.dart';
import 'package:rustsound_mobile/src/theme.dart';

/// Hosts the screen the way a standalone route would, with a configurable text
/// scale. The scale is applied in `builder` so pushed dialogs inherit it too.
Widget _host({
  AppTheme theme = AppTheme.escuro,
  ValueChanged<AppTheme>? onThemeChanged,
  TextScaler textScaler = TextScaler.noScaling,
}) {
  return MaterialApp(
    theme: theme.themeData,
    builder: (context, child) => MediaQuery(
      data: MediaQuery.of(context).copyWith(textScaler: textScaler),
      child: child!,
    ),
    home: SettingsScreen(
      theme: theme,
      onThemeChanged: onThemeChanged ?? (_) {},
    ),
  );
}

Future<void> _openPicker(WidgetTester tester) async {
  await tester.tap(find.text('Tema'));
  await tester.pumpAndSettle();
}

void main() {
  testWidgets('settings shows appearance, playback placeholders and about',
      (tester) async {
    await tester.pumpWidget(_host());

    expect(find.text('Tema'), findsOneWidget);
    expect(find.text('Escuro'), findsOneWidget);
    expect(find.text('Qualidade do áudio'), findsOneWidget);
    expect(find.text('Cache offline'), findsOneWidget);
    expect(find.text('Segue o sistema'), findsOneWidget);
    // O Sobre fica abaixo da dobra: a lista constroi sob demanda.
    await tester.scrollUntilVisible(
      find.text('Sobre o RustSound'),
      200,
      scrollable: find.byType(Scrollable).first,
    );
    expect(find.text('Sobre o RustSound'), findsOneWidget);
    expect(find.textContaining('1.0.0+1'), findsOneWidget);
  });

  testWidgets('the picker applies a theme and updates the row', (tester) async {
    AppTheme? changed;
    await tester.pumpWidget(_host(onThemeChanged: (theme) => changed = theme));

    await _openPicker(tester);

    // No app root scope in this host, so "follow the system" is not offered.
    expect(find.text('Seguir o sistema'), findsNothing);

    await tester.tap(find.text('Claro'));
    await tester.pumpAndSettle();

    expect(changed, AppTheme.claro);
    expect(find.text('Claro'), findsOneWidget);
  });

  testWidgets('inside the app the picker offers follow system',
      (tester) async {
    await tester.pumpWidget(RustSoundApp(backend: DemoBackend()));

    await tester.tap(find.byIcon(Icons.more_vert));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Configurações'));
    await tester.pumpAndSettle();
    await _openPicker(tester);

    await tester.tap(find.text('Seguir o sistema'));
    await tester.pumpAndSettle();

    final app = tester.widget<MaterialApp>(find.byType(MaterialApp));
    expect(app.themeMode, ThemeMode.system);
    expect(find.text('Seguir o sistema'), findsOneWidget);
  });

  testWidgets('choosing a theme inside the app switches the active theme',
      (tester) async {
    await tester.pumpWidget(RustSoundApp(backend: DemoBackend()));

    await tester.tap(find.byIcon(Icons.more_vert));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Configurações'));
    await tester.pumpAndSettle();
    await _openPicker(tester);

    await tester.tap(find.text('Claro'));
    await tester.pumpAndSettle();

    final context = tester.element(find.text('Aparência'));
    expect(Theme.of(context).brightness, Brightness.light);
  });

  testWidgets('rows keep a 48dp tap target', (tester) async {
    await tester.pumpWidget(_host());

    final row =
        find.ancestor(of: find.text('Tema'), matching: find.byType(ListTile));
    expect(tester.getSize(row).height, greaterThanOrEqualTo(48));

    await _openPicker(tester);
    final option = find.ancestor(
      of: find.text('Claro'),
      matching: find.byType(ListTile),
    );
    expect(tester.getSize(option).height, greaterThanOrEqualTo(48));
  });

  testWidgets('theme options are labelled and exactly one is selected',
      (tester) async {
    final handle = tester.ensureSemantics();

    await tester.pumpWidget(_host(theme: AppTheme.escuro));
    await _openPicker(tester);

    // The row subtitle also says "Escuro", so only unambiguous labels are
    // asserted here; the selected tile is checked structurally below. A merged
    // ListTile can surface its label on more than one element, hence findsWidgets.
    expect(find.bySemanticsLabel(RegExp(r'^Claro$')), findsWidgets);
    expect(find.bySemanticsLabel(RegExp(r'^Preto e verde$')), findsWidgets);

    final selected = find.byWidgetPredicate(
      (widget) => widget is ListTile && widget.selected,
    );
    expect(selected, findsOneWidget);
    expect((tester.widget<ListTile>(selected).title! as Text).data, 'Escuro');
    expect(find.byIcon(Icons.check), findsOneWidget);
    handle.dispose();
  });

  testWidgets('settings and the picker tolerate 200% text', (tester) async {
    await tester.pumpWidget(_host(textScaler: const TextScaler.linear(2)));
    expect(tester.takeException(), isNull);

    await _openPicker(tester);
    expect(tester.takeException(), isNull);
    expect(find.text('Claro'), findsOneWidget);
  });

  testWidgets('reduced motion disables the theme transition', (tester) async {
    await tester.pumpWidget(
      MediaQuery(
        data: const MediaQueryData(disableAnimations: true),
        child: RustSoundApp(backend: DemoBackend()),
      ),
    );

    final app = tester.widget<MaterialApp>(find.byType(MaterialApp));
    expect(app.themeAnimationDuration, Duration.zero);
  });

  testWidgets('theme transition is animated by default', (tester) async {
    await tester.pumpWidget(RustSoundApp(backend: DemoBackend()));

    final app = tester.widget<MaterialApp>(find.byType(MaterialApp));
    expect(app.themeAnimationDuration, const Duration(milliseconds: 200));
  });
}
