import 'dart:async';

import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/theme/app_theme.dart';
import '../../shared/time.dart';
import '../../shared/widgets/app_messages.dart';
import '../../shared/widgets/async_list.dart';
import '../../shared/widgets/confirm.dart';
import '../../shared/widgets/status_badge.dart';
import '../consult/consult_draft.dart';
import 'ward_api.dart';

/// Every active IV across the nurse's ward(s): patient, bed, fluid and
/// additives, rate, an elapsed timer, and a status pill — Running (green),
/// Overdue (amber, past the fluid's duration) or Stopped (gray, paused).
class IvOrdersScreen extends ConsumerWidget {
  const IvOrdersScreen({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final wardId = ref.watch(currentWardIdProvider);
    if (wardId == null) {
      return const Scaffold(body: Center(child: Text('No ward assigned.')));
    }
    return Scaffold(
      appBar: AppBar(title: const Text('IV Orders')),
      body: AsyncList<List<Json>>(
        value: ref.watch(wardIvOrdersProvider(wardId)),
        onRefresh: () => ref.refresh(wardIvOrdersProvider(wardId).future),
        empty: (_) => 'No active IV orders in this ward.',
        items: (rows) => [for (final order in rows) _IvOrderCard(order)],
      ),
    );
  }
}

class _IvOrderCard extends ConsumerStatefulWidget {
  const _IvOrderCard(this.order);

  final Json order;

  @override
  ConsumerState<_IvOrderCard> createState() => _IvOrderCardState();
}

class _IvOrderCardState extends ConsumerState<_IvOrderCard> {
  bool _busy = false;

  int get _id => widget.order['id'] as int;
  int? get _admissionId => widget.order['admissionId'] as int?;

  Future<void> _run(Future<void> Function() action, String doneMessage) async {
    setState(() => _busy = true);
    try {
      await action();
      showMessage(doneMessage);
    } catch (error) {
      showFailure(error);
    } finally {
      refreshIv(ref, _id, _admissionId);
      if (mounted) setState(() => _busy = false);
    }
  }

  Future<void> _pause() async {
    final reason = await _askReason(context);
    if (reason == null) return;
    await _run(
      () => ref.read(wardApiProvider).pauseIv(_id, reason.isEmpty ? null : reason),
      'IV paused',
    );
  }

  @override
  Widget build(BuildContext context) {
    final order = widget.order;
    final status = order['status'] as String;
    final pausedAt = order['pausedAt'] as String?;
    final fluidLine = _fluidLine(order);
    final additives = (order['additives'] as List).cast<Json>();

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
                    '${order['patientName']} · Bed ${order['bedLabel']}',
                    style: Theme.of(context).textTheme.titleSmall,
                  ),
                ),
                _StatusPill(status: status, paused: pausedAt != null, startedAt: order['startedAt'] as String?),
              ],
            ),
            Text(fluidLine),
            if (additives.isNotEmpty)
              Text(
                additives.map((a) => [a['name'], a['dose']].where((v) => v != null && '$v'.isNotEmpty).join(' ')).join(', '),
              ),
            if (status == 'running' && order['startedAt'] is String)
              _Elapsed(order['startedAt'] as String),
            if (pausedAt != null)
              Text(
                'Paused${blankToNull(order['pauseReason']) != null ? ': ${order['pauseReason']}' : ''}',
                style: TextStyle(color: Theme.of(context).colorScheme.error),
              ),
            Wrap(
              spacing: 8,
              runSpacing: 4,
              children: [
                if (status == 'ordered')
                  FilledButton.icon(
                    onPressed: _busy
                        ? null
                        : () => _run(
                            () => ref.read(wardApiProvider).setIvStatus(_id, 'running'),
                            'IV marked running',
                          ),
                    icon: const Icon(Icons.play_arrow),
                    label: const Text('Mark Started'),
                  ),
                if (status == 'running' && pausedAt == null)
                  OutlinedButton.icon(
                    onPressed: _busy ? null : _pause,
                    icon: const Icon(Icons.pause),
                    label: const Text('Pause / Stop'),
                  ),
                if (status == 'running' && pausedAt != null)
                  OutlinedButton.icon(
                    onPressed: _busy
                        ? null
                        : () => _run(
                            () => ref.read(wardApiProvider).resumeIv(_id),
                            'IV resumed',
                          ),
                    icon: const Icon(Icons.play_circle_outline),
                    label: const Text('Resume'),
                  ),
                if (status == 'running')
                  FilledButton.icon(
                    onPressed: _busy
                        ? null
                        : () async {
                            if (!await confirm(
                              context,
                              title: 'Mark complete',
                              message: fluidLine,
                              action: 'Mark Complete',
                            )) {
                              return;
                            }
                            await _run(
                              () => ref.read(wardApiProvider).setIvStatus(_id, 'completed'),
                              'IV marked complete',
                            );
                          },
                    icon: const Icon(Icons.check),
                    label: const Text('Mark Complete'),
                  ),
                TextButton.icon(
                  onPressed: () => context.push('/nurse/iv-orders/$_id', extra: order),
                  icon: const Icon(Icons.timeline),
                  label: const Text('Details'),
                ),
              ],
            ),
          ],
        ),
      ),
    );
  }
}

String _fluidLine(Json order) {
  final volume = order['volumeMl'] as int?;
  final rate = order['rateMlHr'] as int?;
  final parts = [
    order['medicineName'] as String,
    if (volume != null) '${volume}ml',
    if (rate != null) '$rate ml/hr',
  ];
  return parts.join(' · ');
}

Future<String?> _askReason(BuildContext context) {
  final controller = TextEditingController();
  return showDialog<String>(
    context: context,
    builder: (dialogContext) => AlertDialog(
      title: const Text('Pause IV'),
      content: TextField(
        controller: controller,
        autofocus: true,
        decoration: const InputDecoration(labelText: 'Reason (optional)'),
      ),
      actions: [
        TextButton(onPressed: () => Navigator.of(dialogContext).pop(), child: const Text('Cancel')),
        FilledButton(
          onPressed: () => Navigator.of(dialogContext).pop(controller.text.trim()),
          child: const Text('Pause'),
        ),
      ],
    ),
  );
}

class _StatusPill extends StatelessWidget {
  const _StatusPill({required this.status, required this.paused, required this.startedAt});

  final String status;
  final bool paused;
  final String? startedAt;

  @override
  Widget build(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
    if (paused) return StatusBadge('Stopped', color: scheme.onSurfaceVariant);
    if (status == 'completed') return const StatusBadge('Completed');
    if (status == 'ordered') return const StatusBadge('Ordered');
    final overdue = startedAt != null && _isOverdue(startedAt!);
    return StatusBadge(
      overdue ? 'Overdue' : 'Running',
      color: overdue ? StatusTone.warning : scheme.primary,
    );
  }

  // Treated overdue past 8h running with no set duration shown here; the
  // precise per-order duration (volume/rate) is on the detail screen.
  bool _isOverdue(String startedAt) {
    final start = parseServerTime(startedAt);
    if (start == null) return false;
    return DateTime.now().difference(start).inHours >= 8;
  }
}

class _Elapsed extends StatefulWidget {
  const _Elapsed(this.startedAt);

  final String startedAt;

  @override
  State<_Elapsed> createState() => _ElapsedState();
}

class _ElapsedState extends State<_Elapsed> {
  late final Timer _timer;

  @override
  void initState() {
    super.initState();
    _timer = Timer.periodic(const Duration(seconds: 30), (_) => setState(() {}));
  }

  @override
  void dispose() {
    _timer.cancel();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) => Text(
    'Started ${clockText(widget.startedAt)} · ${waitText(widget.startedAt)} elapsed',
    style: TextStyle(color: Theme.of(context).colorScheme.primary),
  );
}
