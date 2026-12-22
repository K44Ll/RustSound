import 'package:flutter/material.dart';

import '../theme.dart';

/// Asks the user to confirm an action and returns their answer.
///
/// Barrier taps do not dismiss it: a confirmation only leaves through an
/// explicit choice (the back gesture counts as "no"). Labels are always passed
/// in pt-BR because the app has no Material localizations yet.
Future<bool> showConfirmDialog(
  BuildContext context, {
  required String title,
  required String message,
  String confirmLabel = 'Confirmar',
  String cancelLabel = 'Cancelar',
  bool destructive = false,
}) async {
  final answer = await showDialog<bool>(
    context: context,
    barrierDismissible: false,
    builder: (context) {
      final tokens = context.tokens;
      return AlertDialog(
        // Long messages must scroll instead of overflowing at large text sizes.
        scrollable: true,
        title: Text(title),
        content: Text(message),
        actions: [
          TextButton(
            onPressed: () => Navigator.of(context).pop(false),
            child: Text(cancelLabel),
          ),
          TextButton(
            onPressed: () => Navigator.of(context).pop(true),
            style: destructive
                ? TextButton.styleFrom(foregroundColor: tokens.danger)
                : null,
            child: Text(confirmLabel),
          ),
        ],
      );
    },
  );
  return answer ?? false;
}

/// Shows a persistent error with one way out.
Future<void> showErrorDialog(
  BuildContext context, {
  required String title,
  required String message,
  String closeLabel = 'Fechar',
}) async {
  await showDialog<void>(
    context: context,
    builder: (context) => AlertDialog(
      scrollable: true,
      icon: Icon(Icons.error_outline, color: context.tokens.danger),
      title: Text(title),
      content: Text(message),
      actions: [
        TextButton(
          onPressed: () => Navigator.of(context).pop(),
          child: Text(closeLabel),
        ),
      ],
    ),
  );
}

/// "Sobre" with the version that was actually built into the app.
Future<void> showAppAboutDialog(
  BuildContext context, {
  required String version,
}) async {
  await showDialog<void>(
    context: context,
    builder: (context) => AlertDialog(
      scrollable: true,
      title: const Text('RustSound'),
      content: Column(
        mainAxisSize: MainAxisSize.min,
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Text(
            'Player de música editorial, com interface em Flutter e núcleo em Rust.',
            style: context.textTheme.bodyMedium,
          ),
          const SizedBox(height: AppSpacing.md),
          Text('Versão $version', style: context.textTheme.bodySmall),
          const SizedBox(height: AppSpacing.xxs),
          Text('Licença Apache-2.0', style: context.textTheme.bodySmall),
        ],
      ),
      actions: [
        TextButton(
          onPressed: () => Navigator.of(context).pop(),
          child: const Text('Fechar'),
        ),
      ],
    ),
  );
}
