import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/widgets/app_messages.dart';
import '../consult/consult_draft.dart';
import 'document_kinds.dart';
import 'documents_api.dart';

/// Tap: the cached copy if there is one, else download, then the PDF viewer.
Future<void> openDocument(WidgetRef ref, Json doc) async {
  try {
    await ref.read(documentsApiProvider).open(doc);
  } on OfflineDocumentException catch (error) {
    showMessage(error.toString());
  } catch (error) {
    showFailure(error);
  }
}

/// One filed PDF: kind icon, kind name, date and size.
class DocumentTile extends ConsumerStatefulWidget {
  const DocumentTile(this.doc, {super.key, this.dense = false});

  final Json doc;
  final bool dense;

  @override
  ConsumerState<DocumentTile> createState() => _DocumentTileState();
}

class _DocumentTileState extends ConsumerState<DocumentTile> {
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
    final tile = ListTile(
      dense: widget.dense,
      leading: Icon(kindIcon(kind)),
      title: Text(kindLabel(kind)),
      subtitle: Text(
        '${documentDate(doc['createdAt'])} · ${sizeText(doc['sizeBytes'] as int)}',
      ),
      trailing: _opening
          ? const SizedBox.square(
              dimension: 20,
              child: CircularProgressIndicator(strokeWidth: 2),
            )
          : const Icon(Icons.open_in_new),
      onTap: _opening ? null : _open,
    );
    return widget.dense ? tile : Card(child: tile);
  }
}
