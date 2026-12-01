import 'dart:async';

import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/api/api_exception.dart';
import '../../shared/models/lab_order.dart';
import '../../shared/widgets/status_badge.dart';
import 'lab_api.dart';
import 'lab_groups.dart';
import 'lab_range.dart';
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

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final code = ref.watch(labTestCodesProvider).value?[item.labTestId];
    final value = drafts.textOf(item.id) ?? item.resultValue ?? '';
    final range = formatRange(item.referenceRange);
    final refused = item.refusedAt != null;
    final muted = Theme.of(context).textTheme.bodySmall;
    return Card(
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
                    style: Theme.of(context).textTheme.titleSmall,
                  ),
                ),
                if (open && canRefuse(item))
                  RefuseButton(orderId: orderId, item: item, drafts: drafts)
                else
                  const SizedBox(height: 40),
              ],
            ),
            if (refused)
              Text('Refused: ${item.refusedReason ?? 'no reason given'}')
            else ...[
              Padding(
                padding: const EdgeInsets.only(right: 8),
                child: open && !item.isCalculated
                    ? ResultField(item: item, drafts: drafts)
                    : Text(
                        value.isEmpty ? '—' : value,
                        style: Theme.of(context).textTheme.titleMedium,
                      ),
              ),
              Wrap(
                spacing: 8,
                runSpacing: 4,
                crossAxisAlignment: WrapCrossAlignment.center,
                children: [
                  if (item.isCalculated) const StatusBadge('🔄 Auto'),
                  if (item.resultType == LabResultType.numeric)
                    if (classifyResult(value, item.referenceRange)
                        case final flag?)
                      FlagBadge(flag),
                  if (range != null) Text('Reference: $range', style: muted),
                ],
              ),
              if (item.isCalculated && item.pendingInputs.isNotEmpty)
                Text(
                  'Waiting for: ${item.pendingInputs.join(', ')}',
                  style: muted,
                ),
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

class FlagBadge extends StatelessWidget {
  const FlagBadge(this.flag, {super.key});

  final ResultFlag flag;

  @override
  Widget build(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
    final dark = scheme.brightness == Brightness.dark;
    return switch (flag) {
      ResultFlag.low => StatusBadge(
        'LOW',
        color: dark ? Colors.blue.shade200 : Colors.blue.shade800,
      ),
      ResultFlag.normal => StatusBadge('NORMAL', color: scheme.onSurface),
      ResultFlag.high => StatusBadge('HIGH', color: scheme.error),
    };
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
