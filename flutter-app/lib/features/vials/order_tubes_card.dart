import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/theme/app_theme.dart';
import '../../shared/widgets/app_card.dart';
import '../../shared/widgets/app_messages.dart';
import '../../shared/widgets/reason_dialog.dart';
import '../../shared/widgets/status_badge.dart';
import '../consult/consult_draft.dart';
import 'vial_api.dart';

/// Tubes drawn for this order (by barcode). The lab rejects a bad one with a
/// reason, which asks the desk to draw it again. Hidden when no tube exists.
class OrderTubesCard extends ConsumerWidget {
  const OrderTubesCard(this.orderId, {super.key});

  final int orderId;

  Future<void> _reject(BuildContext context, WidgetRef ref, Json tube) async {
    final reason = await askReason(
      context,
      title: 'Reject ${tube['barcode']}?',
      hint: 'e.g. Haemolysed, clotted, too little',
      action: 'Reject tube',
    );
    if (reason == null) return;
    try {
      await ref.read(vialApiProvider).reject(tube['id'] as int, reason);
      ref.invalidate(orderVialsProvider(orderId));
      showMessage('Tube rejected; the desk will draw it again');
    } catch (error) {
      showFailure(error);
    }
  }

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final tubes = ref.watch(orderVialsProvider(orderId)).value ?? const [];
    if (tubes.isEmpty) return const SizedBox.shrink();
    final scheme = Theme.of(context).colorScheme;
    return Padding(
      padding: const EdgeInsets.only(bottom: AppSpace.sm),
      child: AppCard(
        child: Padding(
          padding: const EdgeInsets.all(AppSpace.md),
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            spacing: AppSpace.xs,
            children: [
              const Text('Sample tubes', style: AppText.rowTitle),
              for (final tube in tubes)
                Row(
                  spacing: AppSpace.sm,
                  children: [
                    Expanded(
                      child: Text(
                        '${tube['barcode']} · ${tube['vialTypeName']}'
                        '${tube['rejectionReason'] != null ? '\n${tube['rejectionReason']}' : ''}',
                        style: AppText.caption,
                      ),
                    ),
                    StatusBadge(
                      vialStatusLabels['${tube['status']}'] ?? '${tube['status']}',
                      color: tube['status'] == 'rejected' ? scheme.error : null,
                    ),
                    if (tube['status'] == 'collected')
                      TextButton(
                        onPressed: () => _reject(context, ref, tube),
                        child: const Text('Reject'),
                      ),
                  ],
                ),
            ],
          ),
        ),
      ),
    );
  }
}
