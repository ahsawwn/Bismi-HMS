import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import 'document_tile.dart';
import 'documents_api.dart';

/// "Documents" under a visit: the PDFs generated for it. Nothing while
/// loading or when there are none, so the sheet stays short.
class VisitDocuments extends ConsumerWidget {
  const VisitDocuments(this.visitId, {super.key});

  final int visitId;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final docs = ref.watch(visitDocumentsProvider(visitId)).value ?? const [];
    if (docs.isEmpty) return const SizedBox.shrink();
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        const SizedBox(height: 16),
        Text('Documents', style: Theme.of(context).textTheme.titleSmall),
        for (final doc in docs) DocumentTile(doc, dense: true),
      ],
    );
  }
}
