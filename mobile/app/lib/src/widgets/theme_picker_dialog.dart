import 'package:flutter/material.dart';

import '../theme.dart';
import '../theme_preference.dart';
import 'theme_swatch.dart';

/// Modal theme chooser used by Configurações.
///
/// Returns the chosen preference, or null when dismissed. [allowSystem] is
/// false when the host cannot honour "seguir o sistema", so the option is not
/// offered where it would do nothing.
Future<ThemePreference?> showThemePickerDialog(
  BuildContext context, {
  required ThemePreference current,
  bool allowSystem = true,
}) {
  return showDialog<ThemePreference>(
    context: context,
    builder: (context) {
      return SimpleDialog(
        title: const Text('Tema'),
        children: [
          if (allowSystem)
            _ThemeOption(
              preference: const ThemePreference.followSystem(),
              selected: current.followsSystem,
              subtitle: 'Claro ou escuro conforme o aparelho',
            ),
          for (final theme in AppTheme.values)
            _ThemeOption(
              preference: ThemePreference.fixed(theme),
              selected: current.theme == theme,
            ),
          Padding(
            padding: const EdgeInsets.fromLTRB(
              AppSpacing.md,
              AppSpacing.xs,
              AppSpacing.md,
              0,
            ),
            child: Align(
              alignment: Alignment.centerRight,
              // An explicit pt-BR dismiss is reachable by keyboard and screen
              // reader; the barrier alone is not (and announces in English).
              child: TextButton(
                onPressed: () => Navigator.of(context).pop(),
                child: const Text('Cancelar'),
              ),
            ),
          ),
        ],
      );
    },
  );
}

class _ThemeOption extends StatelessWidget {
  const _ThemeOption({
    required this.preference,
    required this.selected,
    this.subtitle,
  });

  final ThemePreference preference;
  final bool selected;
  final String? subtitle;

  @override
  Widget build(BuildContext context) {
    final theme = preference.theme;
    final tokens = context.tokens;
    return ListTile(
      selected: selected,
      // Swatch and check mark repeat what the label and the selected state
      // already say, so the screen reader only hears the theme name.
      leading: ExcludeSemantics(
        child: theme == null
            ? Icon(Icons.brightness_auto, color: tokens.inkSoft)
            : ThemeSwatch(tokens: theme.tokens),
      ),
      title: Text(preference.label),
      subtitle: subtitle == null ? null : Text(subtitle!),
      trailing: selected
          ? ExcludeSemantics(
              child: Icon(
                Icons.check,
                color: Theme.of(context).colorScheme.primary,
              ),
            )
          : null,
      onTap: () => Navigator.of(context).pop(preference),
    );
  }
}
