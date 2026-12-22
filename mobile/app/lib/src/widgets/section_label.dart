import 'package:flutter/material.dart';

import '../theme.dart';

/// Editorial section marker, e.g. `01 / BIBLIOTECA`.
///
/// The index is meaningful only when the screen really is part of a sequence,
/// which is why callers pass it explicitly instead of the widget inventing one.
/// [rule] extends the label with a hairline to the available width, turning it
/// into a section divider without adding another widget to the tree.
class SectionLabel extends StatelessWidget {
  const SectionLabel({
    super.key,
    required this.index,
    required this.label,
    this.rule = false,
  });

  final String index;
  final String label;

  /// Draw a hairline after the label. Opt-in so existing screens keep their
  /// original look until they are restyled on purpose.
  final bool rule;

  @override
  Widget build(BuildContext context) {
    final text = Text(
      '$index / $label'.toUpperCase(),
      maxLines: 1,
      overflow: TextOverflow.ellipsis,
      style: context.textTheme.labelMedium?.copyWith(color: context.tokens.muted),
    );

    // The index is a visual flourish: screen readers get the plain section
    // name as a header instead of "zero one slash ...".
    return Semantics(
      container: true,
      header: true,
      label: label,
      child: ExcludeSemantics(
        child: rule
            ? Row(
                children: [
                  Flexible(child: text),
                  const SizedBox(width: AppSpacing.xs),
                  Expanded(
                    child: Container(height: 1, color: context.tokens.line),
                  ),
                ],
              )
            : text,
      ),
    );
  }
}
