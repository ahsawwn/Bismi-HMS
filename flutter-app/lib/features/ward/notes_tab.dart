import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/time.dart';
import '../../shared/widgets/app_messages.dart';
import '../../shared/widgets/async_list.dart';
import '../consult/consult_draft.dart';
import 'ward_api.dart';

/// Nursing notes, oldest first. Append-only: no edit, no delete.
class NotesTab extends ConsumerWidget {
  const NotesTab(this.admissionId, {super.key, required this.active});

  final int admissionId;
  final bool active;

  @override
  Widget build(BuildContext context, WidgetRef ref) => Column(
    children: [
      Expanded(
        child: AsyncList<List<Json>>(
          value: ref.watch(admissionNotesProvider(admissionId)),
          onRefresh: () => ref.refresh(admissionNotesProvider(admissionId).future),
          empty: (_) => 'No nursing notes yet.',
          items: (rows) => [for (final row in rows) _NoteCard(row)],
        ),
      ),
      if (active)
        SafeArea(
          top: false,
          child: Padding(
            // Clear of the Call staff button on the right.
            padding: const EdgeInsets.fromLTRB(16, 0, 16, 80),
            child: Align(
              alignment: Alignment.centerLeft,
              child: FilledButton.tonalIcon(
                onPressed: () => _addNote(context, ref),
                icon: const Icon(Icons.note_add_outlined),
                label: const Text('Add note'),
              ),
            ),
          ),
        ),
    ],
  );

  Future<void> _addNote(BuildContext context, WidgetRef ref) async {
    final text = await showDialog<String>(context: context, builder: (_) => const _NoteDialog());
    if (text == null) return;
    try {
      await ref.read(wardApiProvider).addNote(admissionId, text);
      ref.invalidate(admissionNotesProvider(admissionId));
      showMessage('Note added');
    } catch (error) {
      showFailure(error);
    }
  }
}

class _NoteCard extends StatelessWidget {
  const _NoteCard(this.row);

  final Json row;

  @override
  Widget build(BuildContext context) {
    final muted = Theme.of(context).colorScheme.onSurfaceVariant;
    return Card(
      child: Padding(
        padding: const EdgeInsets.all(12),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          spacing: 6,
          children: [
            Text(
              '${row['createdByName']} · ${row['createdByRole']} · ${dateClockText(row['createdAt'] as String)}',
              style: TextStyle(color: muted, fontSize: 12),
            ),
            Text(row['note'] as String),
          ],
        ),
      ),
    );
  }
}

class _NoteDialog extends StatefulWidget {
  const _NoteDialog();

  @override
  State<_NoteDialog> createState() => _NoteDialogState();
}

class _NoteDialogState extends State<_NoteDialog> {
  final _text = TextEditingController();

  @override
  void dispose() {
    _text.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) => AlertDialog(
    title: const Text('Add nursing note'),
    content: Column(
      mainAxisSize: MainAxisSize.min,
      children: [
        TextField(
          controller: _text,
          autofocus: true,
          minLines: 3,
          maxLines: 8,
          maxLength: 2000,
          onChanged: (_) => setState(() {}),
          decoration: const InputDecoration(hintText: 'Observation, care given, handover detail…'),
        ),
        const Text('Notes cannot be edited or deleted after saving.'),
      ],
    ),
    actions: [
      TextButton(onPressed: () => Navigator.pop(context), child: const Text('Cancel')),
      FilledButton(
        onPressed: _text.text.trim().isEmpty ? null : () => Navigator.pop(context, _text.text.trim()),
        child: const Text('Save note'),
      ),
    ],
  );
}
