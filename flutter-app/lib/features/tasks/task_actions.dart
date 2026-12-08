import 'package:flutter/services.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/api/api_exception.dart';
import '../../shared/widgets/app_messages.dart';
import '../../shared/widgets/compact_dialog.dart';
import 'task_api.dart';

/// One tap: the first person to accept takes the task; everyone else is told.
Future<void> acceptTask(WidgetRef ref, int taskId) async {
  HapticFeedback.lightImpact();
  try {
    await ref.read(taskApiProvider).accept(taskId);
    showMessage('Task accepted — it is in My Tasks');
  } on ApiException catch (error) {
    if (error.code == 'TASK_ALREADY_TAKEN') {
      HapticFeedback.mediumImpact();
      showMessage(error.message);
    } else {
      showFailure(error);
    }
  } catch (error) {
    showFailure(error);
  }
  ref.invalidate(myTasksProvider);
}

Future<void> startTask(WidgetRef ref, int taskId) async {
  try {
    await ref.read(taskApiProvider).start(taskId);
  } catch (error) {
    showFailure(error);
  }
  ref.invalidate(myTasksProvider);
}

Future<void> completeTask(
  BuildContext context,
  WidgetRef ref,
  int taskId,
) async {
  final notes = await showDialog<String>(
    context: context,
    builder: (_) => const _CompleteDialog(),
  );
  if (notes == null) return;
  try {
    await ref
        .read(taskApiProvider)
        .complete(taskId, notes.isEmpty ? null : notes);
    HapticFeedback.lightImpact();
    showMessage('Task completed');
  } catch (error) {
    showFailure(error);
  }
  ref.invalidate(myTasksProvider);
}

/// Optional notes; returns '' for none, null on cancel.
class _CompleteDialog extends StatefulWidget {
  const _CompleteDialog();

  @override
  State<_CompleteDialog> createState() => _CompleteDialogState();
}

class _CompleteDialogState extends State<_CompleteDialog> {
  final _text = TextEditingController();

  @override
  void dispose() {
    _text.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) => CompactDialog(
    title: 'Complete task',
    content: TextField(
      controller: _text,
      autofocus: true,
      maxLength: 500,
      maxLines: 4,
      minLines: 2,
      decoration: const InputDecoration(
        labelText: 'Notes (optional)',
        hintText: 'What was done',
      ),
    ),
    primary: FilledButton(
      onPressed: () => Navigator.pop(context, _text.text.trim()),
      child: const Text('Complete'),
    ),
  );
}
