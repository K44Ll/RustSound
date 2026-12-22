import 'package:flutter/material.dart';

import '../theme.dart';

/// Editorial section marker, e.g. `01 / BIBLIOTECA`.
///
/// The index is meaningful only when the screen really is part of a sequence,
/// which is why callers pass it explicitly instead of the widget inventing one.
class SectionLabel extends StatelessWidget {
  const SectionLabel({super.key, required this.index, required this.label});

  final String index;
  final String label;

  @override
  Widget build(BuildContext context) {
    // The index is visual rhythm, not information: a screen reader gets the
    // section name as a heading and never hears "03 barra".
    return Semantics(
      header: true,
      label: label,
      child: ExcludeSemantics(
        child: Text(
          '$index / $label'.toUpperCase(),
          style: context.textTheme.labelMedium
              ?.copyWith(color: context.tokens.muted),
        ),
      ),
    );
  }
}
