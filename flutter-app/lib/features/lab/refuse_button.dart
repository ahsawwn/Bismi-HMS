import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/models/lab_order.dart';
import '../../shared/widgets/app_messages.dart';
import '../../shared/widgets/reason_dialog.dart';
import '../consult/section_card.dart' show closeKeyboard;
import 'lab_order_controller.dart';
import 'result_drafts.dart';

class RefuseButton extends ConsumerWidget {
  const RefuseButton({
    super.key,
    required this.orderId,
    required this.item,
    required this.drafts,
  });

  final int orderId;
  final LabItem item;
  final ResultDrafts drafts;

  Future<void> _refuse(BuildContext context, WidgetRef ref) async {
    final controller = ref.read(labOrderProvider(orderId).notifier);
    drafts.hold(item.id);
    closeKeyboard();
    var refused = false;
    try {
      final reason = await askReason(
        context,
        title: 'Refuse ${item.testName}?',
        hint: 'e.g. Patient declined the test',
        action: 'Refuse',
      );
      if (reason == null) return;
      await controller.refuse(item.id, reason);
      refused = true;
      showMessage('Test refused — charge voided if unpaid');
    } catch (error) {
      showFailure(error);
    } finally {
      drafts.release(item.id, discard: refused);
    }
  }

  @override
  Widget build(BuildContext context, WidgetRef ref) => TextButton(
    onPressed: drafts.isSaving(item.id) ? null : () => _refuse(context, ref),
    child: const Text('Refuse'),
  );
}
