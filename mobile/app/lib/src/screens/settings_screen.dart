import 'package:flutter/material.dart';

import '../theme.dart';
import '../theme_preference.dart';
import '../widgets/app_dialogs.dart';
import '../widgets/section_label.dart';
import '../widgets/theme_picker_dialog.dart';
import '../widgets/theme_swatch.dart';

/// Version shown in "Sobre". Keep in sync with `version:` in pubspec.yaml;
/// reading it at runtime would need a package (package_info_plus) that the
/// project deliberately does not add.
const String _appVersion = '1.0.0+1';

/// Configurações: aparência, placeholders de reprodução e sobre.
///
/// The theme choice is owned by the app root. This screen mirrors it locally so
/// the row still updates when the screen is used standalone, and reads
/// [ThemePreferenceScope] when it is hosted by the app, which is also what
/// enables "seguir o sistema".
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
  late AppTheme _selected = widget.theme;

  ThemePreference _current(BuildContext context) =>
      ThemePreferenceScope.maybeOf(context)?.preference ??
      ThemePreference.fixed(_selected);

  void _apply(ThemePreference preference) {
    final theme = preference.theme;
    if (theme != null) {
      _select(theme);
    }
    final scope = ThemePreferenceScope.read(context);
    if (scope != null) {
      scope.onChanged(preference);
    } else if (theme != null) {
      widget.onThemeChanged(theme);
    }
  }

  void _select(AppTheme theme) {
    if (theme == _selected) return;
    setState(() => _selected = theme);
  }

  Future<void> _pickTheme() async {
    final canFollowSystem = ThemePreferenceScope.maybeOf(context) != null;
    final choice = await showThemePickerDialog(
      context,
      current: _current(context),
      allowSystem: canFollowSystem,
    );
    if (!mounted) return;
    if (choice == null) return;
    _apply(choice);
  }

  void _openAbout() {
    showAppAboutDialog(context, version: _appVersion);
  }

  @override
  Widget build(BuildContext context) {
    final tokens = context.tokens;
    final preference = _current(context);
    return Scaffold(
      appBar: AppBar(title: const Text('Configurações')),
      body: ListView(
        padding: const EdgeInsets.fromLTRB(
          AppSpacing.lg,
          AppSpacing.lg,
          AppSpacing.lg,
          AppSpacing.xxl,
        ),
        children: [
          const SectionLabel(index: '03', label: 'Configurações'),
          const _SectionHeading(
            title: 'Aparência',
            description:
                'Quatro temas editoriais ou o tema do aparelho. O contraste é verificado em todos.',
          ),
          ListTile(
            contentPadding: EdgeInsets.zero,
            leading: preference.followsSystem
                ? Icon(Icons.brightness_auto, color: tokens.inkSoft)
                : ThemeSwatch(tokens: preference.theme!.tokens),
            title: const Text('Tema'),
            subtitle: Text(preference.label),
            trailing: const Icon(Icons.chevron_right),
            onTap: _pickTheme,
          ),
          const _SectionHeading(
            title: 'Reprodução',
            description: 'Ainda não configurável nesta versão.',
          ),
          const _InfoTile(
            icon: Icons.high_quality_outlined,
            title: 'Qualidade do áudio',
            value: 'Automática',
          ),
          const _InfoTile(
            icon: Icons.download_outlined,
            title: 'Cache offline',
            value: 'Em breve',
          ),
          const _SectionHeading(
            title: 'Acessibilidade',
            description: 'O app segue estas opções do sistema.',
          ),
          const _InfoTile(
            icon: Icons.format_size,
            title: 'Tamanho do texto',
            value: 'Segue o sistema',
          ),
          const _InfoTile(
            icon: Icons.motion_photos_off_outlined,
            title: 'Reduzir movimento',
            value: 'Segue o sistema',
          ),
          const _SectionHeading(title: 'Sobre'),
          ListTile(
            contentPadding: EdgeInsets.zero,
            leading: const Icon(Icons.info_outline),
            title: const Text('Sobre o RustSound'),
            subtitle: const Text('Versão $_appVersion · Apache-2.0'),
            trailing: const Icon(Icons.chevron_right),
            onTap: _openAbout,
          ),
        ],
      ),
    );
  }
}

class _SectionHeading extends StatelessWidget {
  const _SectionHeading({required this.title, this.description});

  final String title;
  final String? description;

  @override
  Widget build(BuildContext context) {
    final tokens = context.tokens;
    return Padding(
      padding: const EdgeInsets.only(top: AppSpacing.lg),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Text(title, style: context.textTheme.titleLarge),
          if (description != null) ...[
            const SizedBox(height: AppSpacing.xxs),
            Text(
              description!,
              style: context.textTheme.bodySmall?.copyWith(color: tokens.muted),
            ),
          ],
          const SizedBox(height: AppSpacing.xs),
        ],
      ),
    );
  }
}

/// A preference that exists in the layout but is not wired to anything yet.
///
/// Deliberately not `enabled: false`: a disabled Material tile paints its text
/// at 38% opacity, which drops below AA, and these rows carry information. With
/// no `onTap` there is no button role or ripple, and the subtitle states the
/// actual availability.
class _InfoTile extends StatelessWidget {
  const _InfoTile({
    required this.icon,
    required this.title,
    required this.value,
  });

  final IconData icon;
  final String title;
  final String value;

  @override
  Widget build(BuildContext context) {
    return ListTile(
      contentPadding: EdgeInsets.zero,
      leading: Icon(icon),
      title: Text(title),
      subtitle: Text(value),
    );
  }
}
