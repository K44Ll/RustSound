import 'package:flutter/material.dart';

import '../theme.dart';
import '../widgets/empty_state.dart';
import '../widgets/section_label.dart';

/// Library placeholder. Wave 2 fills it with saved tracks, albums and playlists.
class LibraryScreen extends StatelessWidget {
  const LibraryScreen({super.key});

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      appBar: AppBar(title: const Text('Biblioteca')),
      body: Padding(
        padding: const EdgeInsets.all(AppSpacing.lg),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            const SectionLabel(index: '01', label: 'Biblioteca'),
            const SizedBox(height: AppSpacing.lg),
            const Expanded(
              child: EmptyState(
                icon: Icons.library_music_outlined,
                title: 'Nada salvo ainda',
                message: 'As músicas que você salvar vão aparecer aqui.',
              ),
            ),
          ],
        ),
      ),
    );
  }
}
