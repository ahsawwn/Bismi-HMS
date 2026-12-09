import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/widgets/async_list.dart';
import 'document_kinds.dart';
import 'document_tile.dart';
import 'documents_api.dart';

/// Every PDF filed for this patient, newest first, with a kind filter.
/// Money documents never reach doctors, lab or nurses (the server drops them).
class DocumentsTab extends ConsumerStatefulWidget {
  const DocumentsTab(this.patientId, {super.key});

  final int patientId;

  @override
  ConsumerState<DocumentsTab> createState() => _DocumentsTabState();
}

class _DocumentsTabState extends ConsumerState<DocumentsTab> {
  String? _kind;

  @override
  Widget build(BuildContext context) {
    final provider = patientDocumentsProvider(widget.patientId);
    return AsyncList(
      value: ref.watch(provider),
      onRefresh: () => ref.refresh(provider.future),
      emptyIcon: Icons.description_outlined,
      empty: (_) => _kind == null
          ? 'No documents yet — reports and prescriptions appear here once '
                'they are printed at reception.'
          : 'No ${kindLabel(_kind!).toLowerCase()} saved.',
      header: (docs) {
        final kinds = {for (final doc in docs) doc['kind'] as String}.toList()
          ..sort();
        if (kinds.length < 2) return null;
        return Wrap(
          spacing: 8,
          runSpacing: 8,
          children: [
            ChoiceChip(
              label: const Text('All'),
              selected: _kind == null,
              onSelected: (_) => setState(() => _kind = null),
            ),
            for (final kind in kinds)
              ChoiceChip(
                label: Text(kindLabel(kind)),
                selected: _kind == kind,
                onSelected: (_) => setState(() => _kind = kind),
              ),
          ],
        );
      },
      items: (docs) => [
        for (final doc in docs)
          if (_kind == null || doc['kind'] == _kind) DocumentTile(doc),
      ],
    );
  }
}
