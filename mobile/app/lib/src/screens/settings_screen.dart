import 'package:flutter/material.dart';

import '../theme.dart';
import '../widgets/section_label.dart';

/// Settings placeholder that also hosts the live theme selector.
///
/// The selection is applied immediately by the app root. Local state mirrors
/// it so the check mark updates even though the pushed route keeps the widget
/// it was created with.
class SettingsScreen extends StatefulWidget {
  const SettingsScreen({
    super.key,
    required this.theme,
    required this.onThemeChanged,
  });

  final AppTheme theme;
  final ValueChanged<AppTheme> onThemeChanged;

  @override
  State<SettingsScreen> createState() => _SettingsScreenState();
}

class _SettingsScreenState extends State<SettingsScreen> {
  late AppTheme _selected;

  @override
  void initState() {
    super.initState();
    _selected = widget.theme;
  }

  void _select(AppTheme theme) {
    if (theme == _selected) return;
    setState(() => _selected = theme);
    widget.onThemeChanged(theme);
  }

  @override
  Widget build(BuildContext context) {
    final tokens = context.tokens;
    return Scaffold(
      appBar: AppBar(title: const Text('Configurações')),
      body: ListView(
        padding: const EdgeInsets.all(AppSpacing.lg),
        children: [
          const SectionLabel(index: '03', label: 'Configurações'),
          const SizedBox(height: AppSpacing.lg),
          Text('Tema', style: context.textTheme.titleLarge),
          const SizedBox(height: AppSpacing.xxs),
          Text(
            'Quatro temas editoriais. O contraste é verificado em todos.',
            style: context.textTheme.bodySmall?.copyWith(color: tokens.muted),
          ),
          const SizedBox(height: AppSpacing.sm),
          for (final theme in AppTheme.values)
            ListTile(
              contentPadding: EdgeInsets.zero,
              leading: _ThemeSwatch(tokens: theme.tokens),
              title: Text(theme.label),
              trailing: theme == _selected
                  ? Icon(Icons.check, color: theme.accentFill)
                  : null,
              selected: theme == _selected,
              onTap: () => _select(theme),
            ),
        ],
      ),
    );
  }
}

/// Three dots previewing a theme's paper, ink and accent.
class _ThemeSwatch extends StatelessWidget {
  const _ThemeSwatch({required this.tokens});

  final RustSoundTokens tokens;

  @override
  Widget build(BuildContext context) {
    return SizedBox(
      width: 48,
      height: 16,
      child: Row(
        mainAxisAlignment: MainAxisAlignment.spaceBetween,
        children: [
          _Dot(color: tokens.paper),
          _Dot(color: tokens.ink),
          _Dot(color: tokens.signal),
        ],
      ),
    );
  }
}

class _Dot extends StatelessWidget {
  const _Dot({required this.color});

  final Color color;

  @override
  Widget build(BuildContext context) {
    return Container(
      width: 14,
      height: 14,
      decoration: BoxDecoration(
        color: color,
        shape: BoxShape.circle,
        border: Border.all(color: context.tokens.line),
      ),
    );
  }
}
