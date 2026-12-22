import 'package:flutter/material.dart';

import '../theme.dart';
import '../widgets/empty_state.dart';
import '../widgets/section_label.dart';

/// Now-playing placeholder. Wave 2 brings the large cover, seek and queue here.
class PlayerScreen extends StatelessWidget {
  const PlayerScreen({super.key});

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      appBar: AppBar(title: const Text('Tocando agora')),
      body: Padding(
        padding: const EdgeInsets.all(AppSpacing.lg),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            const SectionLabel(index: '02', label: 'Tocando agora'),
            const SizedBox(height: AppSpacing.lg),
            const Expanded(
              child: EmptyState(
                icon: Icons.graphic_eq,
                title: 'Nada tocando',
                message: 'Escolha uma faixa na busca para começar.',
              ),
            ),
          ],
        ),
      ),
    );
  }
}
