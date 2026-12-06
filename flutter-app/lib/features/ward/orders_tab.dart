import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/time.dart';
import '../../shared/widgets/app_messages.dart';
import '../../shared/widgets/confirm.dart';
import '../../shared/widgets/status_badge.dart';
import '../consult/consult_draft.dart';
import 'ward_api.dart';
import '../../shared/widgets/error_card.dart';
import '../../shared/widgets/skeleton.dart';

/// Doctor's orders, read-only, plus IV confirmation (ordered → running → completed).
class OrdersTab extends ConsumerWidget {
  const OrdersTab(this.admissionId, {super.key, required this.active});

  final int admissionId;
  final bool active;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final orders = ref.watch(admissionOrdersProvider(admissionId));
    return RefreshIndicator(
      onRefresh: () => ref.refresh(admissionOrdersProvider(admissionId).future),
      child: switch (orders) {
        AsyncValue(:final value?) => ListView(
          padding: const EdgeInsets.fromLTRB(16, 16, 16, 96),
          children: [
            const _Heading('IV orders'),
            ..._ivCards(value, ref),
            const _Heading('Prescriptions'),
            ..._prescriptions(value),
            const _Heading('Pending lab tests'),
            ..._labs(value),
          ],
        ),
        AsyncValue(:final error?) => ErrorView(
          error,
          onRetry: () => ref.invalidate(admissionOrdersProvider(admissionId)),
        ),
        _ => const SkeletonList(count: 3),
      },
    );
  }

  List<Widget> _ivCards(Json value, WidgetRef ref) {
    final ivs = (value['ivOrders'] as List).cast<Json>();
    if (ivs.isEmpty) return const [_None('No IV orders.')];
    return [
      for (final iv in ivs)
        _IvCard(iv, admissionId: admissionId, active: active),
    ];
  }

  List<Widget> _prescriptions(Json value) {
    final list = (value['prescriptions'] as List).cast<Json>();
    if (list.isEmpty) {
      return const [_None('No prescription on this admission.')];
    }
    return [
      for (final rx in list)
        Card(
          child: ListTile(
            title: Text('Prescribed by ${rx['doctorName'] ?? 'doctor'}'),
            subtitle: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              spacing: 2,
              children: [
                if (blankToNull(rx['diagnosis']) case final dx?)
                  Text('Diagnosis: $dx'),
                for (final item in (rx['items'] as List).cast<Json>())
                  Text(
                    '• ${[item['medicineName'], ?blankToNull(item['dosage']), ?blankToNull(item['frequency']), if (item['durationDays'] case final int d) '$d days'].join(' · ')}',
                  ),
                if (blankToNull(rx['advice']) case final advice?)
                  Text('Advice: $advice'),
              ],
            ),
          ),
        ),
    ];
  }

  List<Widget> _labs(Json value) {
    final list = (value['pendingLabOrders'] as List).cast<Json>();
    if (list.isEmpty) return const [_None('No pending lab tests.')];
    return [
      for (final lab in list)
        Card(
          child: ListTile(
            leading: const Icon(Icons.science_outlined),
            title: Text((lab['tests'] as List).join(', ')),
            subtitle: Text(
              '${lab['status'] == 'in_progress' ? 'In progress' : 'Ordered'} · ${dateClockText(lab['orderedAt'] as String)}',
            ),
          ),
        ),
    ];
  }
}

class _IvCard extends ConsumerStatefulWidget {
  const _IvCard(this.iv, {required this.admissionId, required this.active});

  final Json iv;
  final int admissionId;
  final bool active;

  @override
  ConsumerState<_IvCard> createState() => _IvCardState();
}

class _IvCardState extends ConsumerState<_IvCard> {
  bool _busy = false;

  Future<void> _move(String status, String title) async {
    if (!await confirm(
      context,
      title: title,
      message: widget.iv['medicineName'] as String,
      action: title,
    )) {
      return;
    }
    setState(() => _busy = true);
    try {
      await ref
          .read(wardApiProvider)
          .setIvStatus(widget.iv['id'] as int, status);
      showMessage(
        status == 'running' ? 'IV marked running' : 'IV marked complete',
      );
    } catch (error) {
      showFailure(error);
    } finally {
      ref.invalidate(admissionOrdersProvider(widget.admissionId));
      if (mounted) setState(() => _busy = false);
    }
  }

  @override
  Widget build(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
    final iv = widget.iv;
    final status = iv['status'] as String;
    final rate = [
      ?blankToNull(iv['dosage']),
      ?blankToNull(iv['frequency']),
    ].join(' · ');
    return Card(
      child: Padding(
        padding: const EdgeInsets.all(12),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          spacing: 6,
          children: [
            Row(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Expanded(
                  child: Text(
                    iv['medicineName'] as String,
                    style: Theme.of(context).textTheme.titleSmall,
                  ),
                ),
                StatusBadge(switch (status) {
                  'running' => 'Running',
                  'completed' => 'Completed',
                  _ => 'Ordered',
                }, color: status == 'running' ? scheme.primary : null),
              ],
            ),
            if (rate.isNotEmpty) Text('Rate: $rate'),
            Text(
              'Dr ${iv['doctorName']} · ${dateClockText(iv['createdAt'] as String)}',
              style: TextStyle(color: scheme.onSurfaceVariant),
            ),
            if (widget.active && status == 'ordered')
              FilledButton.icon(
                onPressed: _busy
                    ? null
                    : () => _move('running', 'Confirm running'),
                icon: const Icon(Icons.play_arrow),
                label: const Text('Confirm Running'),
              ),
            if (widget.active && status == 'running')
              OutlinedButton.icon(
                onPressed: _busy
                    ? null
                    : () => _move('completed', 'Mark complete'),
                icon: const Icon(Icons.check),
                label: const Text('Mark Complete'),
              ),
          ],
        ),
      ),
    );
  }
}

class _Heading extends StatelessWidget {
  const _Heading(this.text);

  final String text;

  @override
  Widget build(BuildContext context) => Padding(
    padding: const EdgeInsets.only(top: 12, bottom: 4),
    child: Text(text, style: Theme.of(context).textTheme.titleMedium),
  );
}

class _None extends StatelessWidget {
  const _None(this.text);

  final String text;

  @override
  Widget build(BuildContext context) => Padding(
    padding: const EdgeInsets.symmetric(vertical: 8),
    child: Text(
      text,
      style: TextStyle(color: Theme.of(context).colorScheme.onSurfaceVariant),
    ),
  );
}
