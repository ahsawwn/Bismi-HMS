import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/theme/app_theme.dart';
import '../../shared/widgets/app_card.dart';
import '../consult/consult_draft.dart';
import 'document_kinds.dart';
import 'document_tile.dart';
import 'documents_api.dart';

/// Home-screen shortcut: the 5 newest PDFs this login may open, across
/// patients (`list_recent_documents`: same read scope and money filter as a
/// patient's Documents tab). Collapsed by default; hidden when empty.
class RecentDocumentsCard extends ConsumerWidget {
  const RecentDocumentsCard({super.key, this.margin = EdgeInsets.zero});

  /// Around the card only when it shows.
  final EdgeInsets margin;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final docs = ref.watch(recentDocumentsProvider).value ?? const <Json>[];
    if (docs.isEmpty) return const SizedBox.shrink();
    final muted = Theme.of(context).colorScheme.onSurfaceVariant;
    return Padding(
      padding: margin,
      child: AppCard(
        child: ExpansionTile(
          shape: const Border(),
          minTileHeight: 52,
          leading: Icon(Icons.description_outlined, size: 20, color: muted),
          title: Text(
            'Recent documents · ${docs.length}',
            style: AppText.label,
          ),
          children: [for (final doc in docs) _RecentTile(doc)],
        ),
      ),
    );
  }
}

class _RecentTile extends ConsumerStatefulWidget {
  const _RecentTile(this.doc);

  final Json doc;

  @override
  ConsumerState<_RecentTile> createState() => _RecentTileState();
}

class _RecentTileState extends ConsumerState<_RecentTile> {
  bool _opening = false;

  Future<void> _open() async {
    setState(() => _opening = true);
    await openDocument(ref, widget.doc);
    if (mounted) setState(() => _opening = false);
  }

  @override
  Widget build(BuildContext context) {
    final doc = widget.doc;
    final kind = doc['kind'] as String;
    return ListTile(
      dense: true,
      leading: Icon(kindIcon(kind)),
      title: Text(
        '${kindLabel(kind)} · ${doc['patientName'] ?? 'Patient #${doc['patientId']}'}',
        maxLines: 1,
        overflow: TextOverflow.ellipsis,
      ),
      subtitle: Text(documentDate(doc['createdAt'])),
      trailing: _opening
          ? const SizedBox.square(
              dimension: 20,
              child: CircularProgressIndicator(strokeWidth: 2),
            )
          : const Icon(Icons.open_in_new),
      onTap: _opening ? null : _open,
    );
  }
}
