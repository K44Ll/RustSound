import 'package:flutter/material.dart';

import '../theme.dart';

/// Search input with a leading magnifier, a clear action and keyboard submit.
///
/// The clear action only exists while there is text, and it asks the field to
/// keep focus so a one-tap correction does not close the keyboard. The hint is
/// the only label: it names the source (YouTube) without a second redundant
/// caption above the field.
class SearchField extends StatelessWidget {
  const SearchField({
    super.key,
    required this.controller,
    required this.focusNode,
    required this.onSubmit,
    this.onClear,
    this.enabled = true,
    this.hintText = 'Buscar no YouTube',
  });

  final TextEditingController controller;
  final FocusNode focusNode;
  final VoidCallback onSubmit;
  final VoidCallback? onClear;
  final bool enabled;
  final String hintText;

  @override
  Widget build(BuildContext context) {
    final tokens = context.tokens;
    return ValueListenableBuilder<TextEditingValue>(
      valueListenable: controller,
      builder: (context, value, _) {
        // A null suffix (instead of an empty box) keeps the input from
        // reserving 48 px for an action that does not exist.
        final showClear = enabled && value.text.isNotEmpty;
        return TextField(
          controller: controller,
          focusNode: focusNode,
          enabled: enabled,
          textInputAction: TextInputAction.search,
          autocorrect: false,
          onSubmitted: (_) => onSubmit(),
          decoration: InputDecoration(
            hintText: hintText,
            prefixIcon: Icon(Icons.search, color: tokens.muted),
            suffixIcon: showClear
                ? IconButton(
                    icon: const Icon(Icons.close),
                    tooltip: 'Limpar busca',
                    onPressed: () {
                      controller.clear();
                      onClear?.call();
                      focusNode.requestFocus();
                    },
                  )
                : null,
          ),
        );
      },
    );
  }
}
