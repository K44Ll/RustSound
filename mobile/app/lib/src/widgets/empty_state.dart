import 'package:flutter/material.dart';

import '../theme.dart';

/// Quiet empty state: one icon, one short title, one direction of what to do
/// and, when the state is a dead end, one action.
///
/// It scrolls instead of clipping so large text sizes stay usable on short
/// screens (the widget is normally placed inside an `Expanded`).
class EmptyState extends StatelessWidget {
  const EmptyState({
    super.key,
    required this.icon,
    required this.title,
    required this.message,
    this.action,
  });

  final IconData icon;
  final String title;
  final String message;

  /// Optional way out: retry, clear the search, open settings.
  final Widget? action;

  @override
  Widget build(BuildContext context) {
    final tokens = context.tokens;
    return Center(
      child: SingleChildScrollView(
        padding: const EdgeInsets.all(AppSpacing.xl),
        child: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            Icon(icon, size: 48, color: tokens.lineStrong),
            const SizedBox(height: AppSpacing.lg),
            Text(
              title,
              style: context.textTheme.headlineSmall,
              textAlign: TextAlign.center,
            ),
            const SizedBox(height: AppSpacing.xs),
            Text(
              message,
              style: context.textTheme.bodyMedium?.copyWith(color: tokens.muted),
              textAlign: TextAlign.center,
            ),
            if (action != null) ...[
              const SizedBox(height: AppSpacing.md),
              action!,
            ],
          ],
        ),
      ),
    );
  }
}
