import 'package:flutter/material.dart';

// Design foundation for the RustSound mobile shell.
//
// Direction: editorial, quiet, high contrast. Hairlines and type carry
// hierarchy before color; a single clay accent marks the focal element of a
// view and moss is the only secondary. Four themes are provided (two light,
// two dark) and every text pairing used by the app was checked against WCAG AA
// with the reference palette. The measured ratios live in the vault note
// `10 - Pesquisa/Revisões/2026-12-22-ui-mobile-base.md`.

/// 4 px spacing scale shared by every screen.
abstract final class AppSpacing {
  static const double xxs = 4;
  static const double xs = 8;
  static const double sm = 12;
  static const double md = 16;
  static const double lg = 24;
  static const double xl = 32;
  static const double xxl = 48;
  static const double xxxl = 64;
}

/// Corner radii. Controls are nearly square, panels are soft.
abstract final class AppRadii {
  static const double control = 6;
  static const double card = 10;
  static const double panel = 14;
  static const double pill = 999;
}

/// Font families and their fallbacks.
///
/// No font packages are bundled: the app asks for the Ratio families by name
/// and falls back to what the platform ships. Source Serif 4 → Georgia/serif,
/// Geist → the system sans, Geist Mono → the system monospace. This keeps the
/// APK small and avoids runtime font fetching; the trade-off is that the exact
/// typefaces only appear on devices that already have them.
abstract final class AppFonts {
  static const String display = 'Source Serif 4';
  static const List<String> displayFallback = <String>['Georgia', 'serif'];
  static const String body = 'Geist';
  static const List<String> bodyFallback = <String>['Roboto', 'sans-serif'];
  static const String mono = 'Geist Mono';
  static const List<String> monoFallback = <String>['monospace'];
}

/// Type scale in logical pixels. Display sizes are serif, UI sizes are sans,
/// micro-labels are mono and letter-spaced.
abstract final class AppTypeScale {
  static const double displayLarge = 40;
  static const double displayMedium = 32;
  static const double displaySmall = 28;
  static const double headline = 24;
  static const double title = 20;
  static const double subtitle = 16;
  static const double body = 14;
  static const double caption = 12;
  static const double micro = 11;
}

/// Semantic color tokens for one theme.
///
/// The names mirror the design vocabulary (paper, ink, signal, moss) instead of
/// Material roles so the same vocabulary works across Flutter and egui. This is
/// a [ThemeExtension], so any widget can read the active palette with
/// `context.tokens` and it travels with [ThemeData].
@immutable
class RustSoundTokens extends ThemeExtension<RustSoundTokens> {
  const RustSoundTokens({
    required this.paper,
    required this.raised,
    required this.ink,
    required this.inkSoft,
    required this.muted,
    required this.line,
    required this.lineStrong,
    required this.signal,
    required this.signalDeep,
    required this.onSignal,
    required this.moss,
    required this.inverse,
    required this.onInverse,
    required this.danger,
    required this.onDanger,
  });

  /// Page background.
  final Color paper;

  /// Panels, cards and inputs sitting on [paper].
  final Color raised;

  /// Primary text.
  final Color ink;

  /// Secondary text.
  final Color inkSoft;

  /// Tertiary text, captions and disabled content.
  final Color muted;

  /// Decorative hairlines and dividers.
  final Color line;

  /// Stronger divider and low-emphasis boundary.
  final Color lineStrong;

  /// The single accent: focus, selection, progress.
  final Color signal;

  /// Accent used for text or filled controls when [signal] misses AA.
  final Color signalDeep;

  /// Text and icons drawn on [signal].
  final Color onSignal;

  /// Secondary accent, used for "saved"/"available" states.
  final Color moss;

  /// Opposite surface, used by snackbars and tooltips.
  final Color inverse;

  /// Content on [inverse].
  final Color onInverse;

  /// Error text and error icons. Derived from the brand, not the reference
  /// palette, and checked for AA on each [paper].
  final Color danger;

  /// Content on [danger].
  final Color onDanger;

  /// Whether this palette is intended for a dark UI.
  bool get isDark => paper.computeLuminance() < 0.2;

  /// Light, warm paper. The flagship editorial theme.
  static const RustSoundTokens claro = RustSoundTokens(
    paper: Color(0xFFF5F1E8),
    raised: Color(0xFFFBF8F1),
    ink: Color(0xFF141413),
    inkSoft: Color(0xFF3C3A34),
    muted: Color(0xFF6B665C),
    line: Color(0xFFDDD6C6),
    lineStrong: Color(0xFFA59D8C),
    signal: Color(0xFFB05A3F),
    signalDeep: Color(0xFF8A4128),
    onSignal: Color(0xFFFBF7EF),
    moss: Color(0xFF2F4436),
    inverse: Color(0xFF1A1917),
    onInverse: Color(0xFFF5F1E8),
    danger: Color(0xFFA33227),
    onDanger: Color(0xFFFFFFFF),
  );

  /// Near-black warm graphite.
  static const RustSoundTokens escuro = RustSoundTokens(
    paper: Color(0xFF171614),
    raised: Color(0xFF1F1D19),
    ink: Color(0xFFF3EEE3),
    inkSoft: Color(0xFFD3CBBB),
    muted: Color(0xFFA49C8D),
    line: Color(0xFF36322B),
    lineStrong: Color(0xFF5F584D),
    signal: Color(0xFFD99A7F),
    signalDeep: Color(0xFFE6AD92),
    onSignal: Color(0xFF171614),
    moss: Color(0xFF9DBFA4),
    inverse: Color(0xFF0C0B0A),
    onInverse: Color(0xFFF3EEE3),
    danger: Color(0xFFE88A7A),
    onDanger: Color(0xFF171614),
  );

  /// Black-green, the darkest theme.
  static const RustSoundTokens pretoVerde = RustSoundTokens(
    paper: Color(0xFF0B0D0B),
    raised: Color(0xFF121512),
    ink: Color(0xFFEDF2EA),
    inkSoft: Color(0xFFC7D0C3),
    muted: Color(0xFF8F9A8D),
    line: Color(0xFF252B24),
    lineStrong: Color(0xFF4B5645),
    signal: Color(0xFF7FB98D),
    signalDeep: Color(0xFFA3D4AE),
    onSignal: Color(0xFF0B0D0B),
    moss: Color(0xFFA9C9A4),
    inverse: Color(0xFF050705),
    onInverse: Color(0xFFEDF2EA),
    danger: Color(0xFFE59A8F),
    onDanger: Color(0xFF0B0D0B),
  );

  /// White-green, the brightest theme.
  static const RustSoundTokens brancoVerde = RustSoundTokens(
    paper: Color(0xFFFFFFFF),
    raised: Color(0xFFF5F8F3),
    ink: Color(0xFF0F1410),
    inkSoft: Color(0xFF3A4238),
    muted: Color(0xFF687162),
    line: Color(0xFFE1E5DC),
    lineStrong: Color(0xFFA7B0A2),
    signal: Color(0xFF3C7A52),
    signalDeep: Color(0xFF1F5233),
    onSignal: Color(0xFFFFFFFF),
    moss: Color(0xFF1F5233),
    inverse: Color(0xFF0B1A10),
    onInverse: Color(0xFFF2F7F1),
    danger: Color(0xFFA33227),
    onDanger: Color(0xFFFFFFFF),
  );

  @override
  RustSoundTokens copyWith({
    Color? paper,
    Color? raised,
    Color? ink,
    Color? inkSoft,
    Color? muted,
    Color? line,
    Color? lineStrong,
    Color? signal,
    Color? signalDeep,
    Color? onSignal,
    Color? moss,
    Color? inverse,
    Color? onInverse,
    Color? danger,
    Color? onDanger,
  }) {
    return RustSoundTokens(
      paper: paper ?? this.paper,
      raised: raised ?? this.raised,
      ink: ink ?? this.ink,
      inkSoft: inkSoft ?? this.inkSoft,
      muted: muted ?? this.muted,
      line: line ?? this.line,
      lineStrong: lineStrong ?? this.lineStrong,
      signal: signal ?? this.signal,
      signalDeep: signalDeep ?? this.signalDeep,
      onSignal: onSignal ?? this.onSignal,
      moss: moss ?? this.moss,
      inverse: inverse ?? this.inverse,
      onInverse: onInverse ?? this.onInverse,
      danger: danger ?? this.danger,
      onDanger: onDanger ?? this.onDanger,
    );
  }

  @override
  RustSoundTokens lerp(covariant RustSoundTokens? other, double t) {
    if (other == null) return this;
    return RustSoundTokens(
      paper: Color.lerp(paper, other.paper, t)!,
      raised: Color.lerp(raised, other.raised, t)!,
      ink: Color.lerp(ink, other.ink, t)!,
      inkSoft: Color.lerp(inkSoft, other.inkSoft, t)!,
      muted: Color.lerp(muted, other.muted, t)!,
      line: Color.lerp(line, other.line, t)!,
      lineStrong: Color.lerp(lineStrong, other.lineStrong, t)!,
      signal: Color.lerp(signal, other.signal, t)!,
      signalDeep: Color.lerp(signalDeep, other.signalDeep, t)!,
      onSignal: Color.lerp(onSignal, other.onSignal, t)!,
      moss: Color.lerp(moss, other.moss, t)!,
      inverse: Color.lerp(inverse, other.inverse, t)!,
      onInverse: Color.lerp(onInverse, other.onInverse, t)!,
      danger: Color.lerp(danger, other.danger, t)!,
      onDanger: Color.lerp(onDanger, other.onDanger, t)!,
    );
  }
}

/// The four selectable themes.
enum AppTheme {
  claro('Claro', RustSoundTokens.claro),
  escuro('Escuro', RustSoundTokens.escuro),
  pretoVerde('Preto e verde', RustSoundTokens.pretoVerde),
  brancoVerde('Branco e verde', RustSoundTokens.brancoVerde);

  const AppTheme(this.label, this.tokens);

  /// pt-BR name shown in the theme picker.
  final String label;

  /// Palette for this theme.
  final RustSoundTokens tokens;

  /// Accent used for text and filled controls.
  ///
  /// `signal` on `paper` measures 4.25:1 in the light theme, just under AA, so
  /// the light theme uses `signalDeep` (6.50:1). The other three themes can use
  /// `signal` directly.
  Color get accentFill => this == AppTheme.claro ? tokens.signalDeep : tokens.signal;

  /// Fully built [ThemeData] for this theme.
  ThemeData get themeData => RustSoundTheme.build(this);
}

/// Builds Material 3 [ThemeData] from the RustSound tokens.
abstract final class RustSoundTheme {
  static ThemeData build(AppTheme appTheme) {
    final tokens = appTheme.tokens;
    final scheme = _colorScheme(tokens, appTheme.accentFill);
    final textTheme = _textTheme(tokens);
    final controlShape = RoundedRectangleBorder(
      borderRadius: BorderRadius.circular(AppRadii.control),
    );
    final cardShape = RoundedRectangleBorder(
      borderRadius: BorderRadius.circular(AppRadii.card),
      side: BorderSide(color: tokens.line),
    );
    final panelShape = RoundedRectangleBorder(
      borderRadius: BorderRadius.circular(AppRadii.panel),
    );

    return ThemeData(
      useMaterial3: true,
      brightness: scheme.brightness,
      colorScheme: scheme,
      scaffoldBackgroundColor: tokens.paper,
      canvasColor: tokens.paper,
      textTheme: textTheme,
      extensions: <ThemeExtension<dynamic>>[tokens],
      splashFactory: InkRipple.splashFactory,
      visualDensity: VisualDensity.standard,
      appBarTheme: AppBarTheme(
        backgroundColor: tokens.paper,
        surfaceTintColor: Colors.transparent,
        foregroundColor: tokens.ink,
        elevation: 0,
        scrolledUnderElevation: 0,
        centerTitle: false,
        titleTextStyle: textTheme.headlineSmall,
        iconTheme: IconThemeData(color: tokens.inkSoft),
        actionsIconTheme: IconThemeData(color: tokens.inkSoft),
      ),
      filledButtonTheme: FilledButtonThemeData(
        style: FilledButton.styleFrom(
          backgroundColor: appTheme.accentFill,
          foregroundColor: tokens.onSignal,
          disabledBackgroundColor: tokens.line,
          disabledForegroundColor: tokens.muted,
          minimumSize: const Size(0, 48),
          padding: const EdgeInsets.symmetric(horizontal: AppSpacing.lg),
          shape: controlShape,
          textStyle: textTheme.labelLarge,
        ),
      ),
      outlinedButtonTheme: OutlinedButtonThemeData(
        style: OutlinedButton.styleFrom(
          foregroundColor: appTheme.accentFill,
          side: BorderSide(color: tokens.muted),
          minimumSize: const Size(0, 48),
          padding: const EdgeInsets.symmetric(horizontal: AppSpacing.lg),
          shape: controlShape,
          textStyle: textTheme.labelLarge,
        ),
      ),
      textButtonTheme: TextButtonThemeData(
        style: TextButton.styleFrom(
          foregroundColor: appTheme.accentFill,
          minimumSize: const Size(0, 48),
          textStyle: textTheme.labelLarge,
        ),
      ),
      iconButtonTheme: IconButtonThemeData(
        style: IconButton.styleFrom(
          foregroundColor: tokens.inkSoft,
          minimumSize: const Size(48, 48),
        ),
      ),
      inputDecorationTheme: InputDecorationTheme(
        filled: true,
        fillColor: tokens.raised,
        contentPadding: const EdgeInsets.symmetric(
          horizontal: AppSpacing.md,
          vertical: AppSpacing.sm + 2,
        ),
        labelStyle: textTheme.bodyMedium?.copyWith(color: tokens.muted),
        floatingLabelStyle: textTheme.labelMedium?.copyWith(
          color: appTheme.accentFill,
        ),
        hintStyle: textTheme.bodyMedium?.copyWith(color: tokens.muted),
        helperStyle: textTheme.bodySmall,
        errorStyle: textTheme.bodySmall?.copyWith(color: tokens.danger),
        border: OutlineInputBorder(
          borderRadius: BorderRadius.circular(AppRadii.control),
          borderSide: BorderSide(color: tokens.muted),
        ),
        enabledBorder: OutlineInputBorder(
          borderRadius: BorderRadius.circular(AppRadii.control),
          borderSide: BorderSide(color: tokens.muted),
        ),
        focusedBorder: OutlineInputBorder(
          borderRadius: BorderRadius.circular(AppRadii.control),
          borderSide: BorderSide(color: appTheme.accentFill, width: 1.6),
        ),
        errorBorder: OutlineInputBorder(
          borderRadius: BorderRadius.circular(AppRadii.control),
          borderSide: BorderSide(color: tokens.danger),
        ),
        focusedErrorBorder: OutlineInputBorder(
          borderRadius: BorderRadius.circular(AppRadii.control),
          borderSide: BorderSide(color: tokens.danger, width: 1.6),
        ),
      ),
      cardTheme: CardThemeData(
        color: tokens.raised,
        surfaceTintColor: Colors.transparent,
        elevation: 0,
        margin: EdgeInsets.zero,
        shape: cardShape,
      ),
      listTileTheme: ListTileThemeData(
        iconColor: tokens.muted,
        textColor: tokens.ink,
        titleTextStyle: textTheme.titleMedium,
        subtitleTextStyle: textTheme.bodySmall?.copyWith(color: tokens.muted),
        shape: controlShape,
        selectedColor: appTheme.accentFill,
        selectedTileColor: appTheme.accentFill.withValues(alpha: 0.08),
      ),
      sliderTheme: SliderThemeData(
        trackHeight: 2,
        activeTrackColor: appTheme.accentFill,
        inactiveTrackColor: tokens.muted,
        thumbColor: appTheme.accentFill,
        overlayColor: appTheme.accentFill.withValues(alpha: 0.12),
        valueIndicatorColor: appTheme.accentFill,
        valueIndicatorTextStyle: textTheme.labelMedium?.copyWith(
          color: tokens.onSignal,
        ),
      ),
      dividerTheme: DividerThemeData(
        color: tokens.line,
        thickness: 1,
        space: 1,
      ),
      iconTheme: IconThemeData(color: tokens.inkSoft, size: 24),
      snackBarTheme: SnackBarThemeData(
        backgroundColor: tokens.inverse,
        contentTextStyle: textTheme.bodyMedium?.copyWith(color: tokens.onInverse),
        behavior: SnackBarBehavior.floating,
        shape: controlShape,
      ),
      bottomSheetTheme: BottomSheetThemeData(
        backgroundColor: tokens.raised,
        surfaceTintColor: Colors.transparent,
        shape: RoundedRectangleBorder(
          borderRadius: BorderRadius.vertical(
            top: Radius.circular(AppRadii.panel),
          ),
        ),
      ),
      dialogTheme: DialogThemeData(
        backgroundColor: tokens.raised,
        surfaceTintColor: Colors.transparent,
        shape: panelShape,
        titleTextStyle: textTheme.headlineSmall,
        contentTextStyle: textTheme.bodyMedium,
      ),
      popupMenuTheme: PopupMenuThemeData(
        color: tokens.raised,
        surfaceTintColor: Colors.transparent,
        textStyle: textTheme.bodyMedium,
        shape: RoundedRectangleBorder(
          borderRadius: BorderRadius.circular(AppRadii.control),
          side: BorderSide(color: tokens.line),
        ),
      ),
      tooltipTheme: TooltipThemeData(
        decoration: BoxDecoration(
          color: tokens.inverse,
          borderRadius: BorderRadius.circular(AppRadii.control),
        ),
        textStyle: textTheme.bodySmall?.copyWith(color: tokens.onInverse),
      ),
      progressIndicatorTheme: ProgressIndicatorThemeData(
        color: appTheme.accentFill,
        linearTrackColor: tokens.line,
      ),
      chipTheme: ChipThemeData(
        backgroundColor: tokens.raised,
        side: BorderSide(color: tokens.line),
        labelStyle: textTheme.labelMedium?.copyWith(color: tokens.ink),
        shape: RoundedRectangleBorder(
          borderRadius: BorderRadius.circular(AppRadii.pill),
        ),
      ),
      textSelectionTheme: TextSelectionThemeData(
        cursorColor: appTheme.accentFill,
        selectionColor: appTheme.accentFill.withValues(alpha: 0.24),
        selectionHandleColor: appTheme.accentFill,
      ),
    );
  }

  static ColorScheme _colorScheme(RustSoundTokens tokens, Color accent) {
    return ColorScheme(
      brightness: tokens.isDark ? Brightness.dark : Brightness.light,
      primary: accent,
      onPrimary: tokens.onSignal,
      primaryContainer: tokens.signalDeep,
      onPrimaryContainer: tokens.onSignal,
      secondary: tokens.moss,
      onSecondary: tokens.paper,
      secondaryContainer: tokens.moss,
      onSecondaryContainer: tokens.paper,
      tertiary: tokens.signal,
      onTertiary: tokens.onSignal,
      error: tokens.danger,
      onError: tokens.onDanger,
      errorContainer: Color.alphaBlend(
        tokens.danger.withValues(alpha: 0.14),
        tokens.paper,
      ),
      onErrorContainer: tokens.danger,
      surface: tokens.paper,
      onSurface: tokens.ink,
      surfaceContainerLowest: tokens.paper,
      surfaceContainerLow: tokens.raised,
      surfaceContainer: tokens.raised,
      surfaceContainerHigh: tokens.raised,
      surfaceContainerHighest: tokens.raised,
      onSurfaceVariant: tokens.muted,
      outline: tokens.muted,
      outlineVariant: tokens.line,
      shadow: tokens.inverse,
      scrim: tokens.inverse,
      inverseSurface: tokens.inverse,
      onInverseSurface: tokens.onInverse,
      inversePrimary: tokens.signal,
    );
  }

  static TextTheme _textTheme(RustSoundTokens tokens) {
    const serifFallback = AppFonts.displayFallback;
    const bodyFallback = AppFonts.bodyFallback;
    const monoFallback = AppFonts.monoFallback;

    TextStyle serif(double size, {double height = 1.15, FontWeight weight = FontWeight.w600}) {
      return TextStyle(
        fontFamily: AppFonts.display,
        fontFamilyFallback: serifFallback,
        fontSize: size,
        height: height,
        fontWeight: weight,
        letterSpacing: -0.4,
        color: tokens.ink,
      );
    }

    TextStyle sans(double size, {double height = 1.5, FontWeight weight = FontWeight.w400, Color? color}) {
      return TextStyle(
        fontFamily: AppFonts.body,
        fontFamilyFallback: bodyFallback,
        fontSize: size,
        height: height,
        fontWeight: weight,
        color: color ?? tokens.ink,
      );
    }

    TextStyle mono(double size, {double spacing = 1.2}) {
      return TextStyle(
        fontFamily: AppFonts.mono,
        fontFamilyFallback: monoFallback,
        fontSize: size,
        height: 1.4,
        fontWeight: FontWeight.w500,
        letterSpacing: spacing,
        color: tokens.muted,
      );
    }

    return TextTheme(
      displayLarge: serif(AppTypeScale.displayLarge, height: 1.05),
      displayMedium: serif(AppTypeScale.displayMedium, height: 1.1),
      displaySmall: serif(AppTypeScale.displaySmall),
      headlineLarge: serif(AppTypeScale.displaySmall),
      headlineMedium: serif(AppTypeScale.headline),
      headlineSmall: serif(AppTypeScale.title),
      titleLarge: sans(AppTypeScale.title, height: 1.3, weight: FontWeight.w600),
      titleMedium: sans(AppTypeScale.subtitle, height: 1.3, weight: FontWeight.w600),
      titleSmall: sans(AppTypeScale.body, height: 1.3, weight: FontWeight.w600),
      bodyLarge: sans(AppTypeScale.subtitle),
      bodyMedium: sans(AppTypeScale.body),
      bodySmall: sans(AppTypeScale.caption, height: 1.4, color: tokens.muted),
      labelLarge: sans(AppTypeScale.body, height: 1.2, weight: FontWeight.w600),
      labelMedium: mono(AppTypeScale.caption),
      labelSmall: mono(AppTypeScale.micro, spacing: 1.4),
    );
  }
}

/// Convenience access to the active palette and type from any widget.
extension RustSoundThemeX on BuildContext {
  RustSoundTokens get tokens => Theme.of(this).extension<RustSoundTokens>()!;

  TextTheme get textTheme => Theme.of(this).textTheme;
}
