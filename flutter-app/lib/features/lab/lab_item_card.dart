import 'dart:async';

import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/api/api_exception.dart';
import '../../shared/models/lab_order.dart';
import '../../shared/theme/app_theme.dart';
import '../../shared/widgets/app_card.dart';
import '../../shared/widgets/app_messages.dart';
import '../../shared/widgets/status_badge.dart';
import 'lab_api.dart';
import 'lab_groups.dart';
import 'lab_item_parts.dart';
import 'lab_order_controller.dart';
import 'lab_range.dart';
import 'override_dialog.dart';
import 'refuse_button.dart';
import 'result_drafts.dart';
import 'result_field.dart';

/// One test of an order. Rebuilt by the order screen whenever a draft changes.
class LabItemCard extends ConsumerWidget {
  const LabItemCard({
    super.key,
    required this.orderId,
    required this.item,
    required this.drafts,
    required this.open,
  });

  final int orderId;
  final LabItem item;
  final ResultDrafts drafts;
  final bool open;

  Future<void> _override(BuildContext context, WidgetRef ref) async {
    final controller = ref.read(labOrderProvider(orderId).notifier);
    try {
      final result = await askOverride(
        context,
        testName: item.testName,
        currentValue: item.resultValue ?? '',
      );
      if (result == null) return;
      await controller.overrideResult(item.id, result.value, result.reason);
      showMessage('Override saved');
    } catch (error) {
      showFailure(error);
    }
  }

  Future<void> _revert(BuildContext context, WidgetRef ref) async {
    final controller = ref.read(labOrderProvider(orderId).notifier);
    try {
      await controller.clearOverride(item.id);
      showMessage('Reverted to auto-computed');
    } catch (error) {
      showFailure(error);
    }
  }

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final code = ref.watch(labTestCodesProvider).value?[item.labTestId];
    final value = drafts.textOf(item.id) ?? item.resultValue ?? '';
    final range = formatRange(item.referenceRange);
    final refused = item.refusedAt != null;
    final muted = Theme.of(context).textTheme.bodySmall;
    final scheme = Theme.of(context).colorScheme;
    return AppCard(
      child: Padding(
        padding: const EdgeInsets.fromLTRB(16, 8, 8, 16),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          spacing: 8,
          children: [
            Row(
              children: [
                Expanded(
                  child: Text(
                    code == null ? item.testName : '${item.testName} ($code)',
                    style: AppText.rowTitle.copyWith(
                      decoration: refused ? TextDecoration.lineThrough : null,
                      color: refused ? scheme.onSurfaceVariant : null,
                    ),
                  ),
                ),
                if (open && canRefuse(item))
                  RefuseButton(orderId: orderId, item: item, drafts: drafts)
                else
                  const SizedBox(height: 40),
              ],
            ),
            if (refused)
              Row(
                spacing: 6,
                children: [
                  Icon(Icons.block, size: 16, color: scheme.error),
                  Expanded(
                    child: Text(
                      'Refused: ${item.refusedReason ?? 'no reason given'}',
                      style: AppText.rowSubtitle.copyWith(color: scheme.error),
                    ),
                  ),
                ],
              )
            else ...[
              Padding(
                padding: const EdgeInsets.only(right: 8),
                child: open && !item.isCalculated
                    ? ResultField(item: item, drafts: drafts)
                    : ReadOnlyValue(value),
              ),
              Wrap(
                spacing: 8,
                runSpacing: 4,
                crossAxisAlignment: WrapCrossAlignment.center,
                children: [
                  if (item.isCalculated && item.manualOverrideReason == null)
                    const StatusBadge('Auto-computed'),
                  if (item.manualOverrideReason != null)
                    StatusBadge('Override', color: scheme.tertiary),
                  if (item.resultType == LabResultType.numeric)
                    if (classifyResult(value, item.referenceRange)
                        case final flag?)
                      FlagBadge(flag),
                  if (range != null) Text('Reference: $range', style: muted),
                  if (open && item.isCalculated && item.manualOverrideReason == null)
                    TextButton(
                      onPressed: () => unawaited(_override(context, ref)),
                      child: const Text('Override'),
                    ),
                  if (open && item.manualOverrideReason != null)
                    TextButton(
                      onPressed: () => unawaited(_revert(context, ref)),
                      child: const Text('Revert to auto'),
                    ),
                ],
              ),
              if (item.isCalculated && item.pendingInputs.isNotEmpty)
                Text(
                  'Waiting for: ${item.pendingInputs.join(', ')}',
                  style: muted,
                ),
              if (item.manualOverrideReason case final reason?)
                Text('Override reason: $reason', style: muted),
              if (item.resultNotes case final notes? when notes.isNotEmpty)
                Text('Notes: $notes', style: muted),
              _SaveState(item.id, drafts),
            ],
          ],
        ),
      ),
    );
  }
}

class _SaveState extends StatelessWidget {
  const _SaveState(this.itemId, this.drafts);

  final int itemId;
  final ResultDrafts drafts;

  @override
  Widget build(BuildContext context) {
    final error = drafts.errorOf(itemId);
    if (drafts.isSaving(itemId)) return const Text('Saving…');
    if (error == null) return const SizedBox.shrink();
    return Row(
      children: [
        Expanded(
          child: Text(
            'Not saved. ${errorText(error)}',
            style: TextStyle(color: Theme.of(context).colorScheme.error),
          ),
        ),
        TextButton(
          onPressed: () => unawaited(drafts.saveNow(itemId)),
          child: const Text('Retry'),
        ),
      ],
    );
  }
}
