import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/theme/app_theme.dart';
import '../../shared/time.dart';
import '../../shared/widgets/app_card.dart';
import '../../shared/widgets/async_list.dart';
import '../../shared/widgets/status_badge.dart';
import '../consult/consult_draft.dart';
import 'queue_api.dart';

/// "N IVs running in your patients", tappable from the doctor's queue.
class DoctorIvCard extends ConsumerWidget {
  const DoctorIvCard({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final count = ref.watch(doctorActiveIvOrdersProvider).value?.length ?? 0;
    if (count == 0) return const SizedBox.shrink();
    final scheme = Theme.of(context).colorScheme;
    return Padding(
      padding: const EdgeInsets.fromLTRB(16, 8, 16, 0),
      child: AppCard(
        borderColor: scheme.primary,
        onTap: () => context.push('/doctor/iv-orders'),
        semanticLabel: 'IVs running ($count)',
        padding: const EdgeInsets.all(AppSpace.md),
        child: Row(
          spacing: AppSpace.sm,
          children: [
            Icon(Icons.water_drop_outlined, color: scheme.primary),
            Expanded(child: Text('IVs running ($count)', style: AppText.rowTitle)),
            Icon(Icons.chevron_right, color: scheme.onSurfaceVariant),
          ],
        ),
      ),
    );
  }
}

/// Read-only list: patient, fluid, elapsed, last vitals. Tap for the full
/// detail (also read-only — no status actions for a doctor).
class DoctorIvOrdersScreen extends ConsumerWidget {
  const DoctorIvOrdersScreen({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) => Scaffold(
    appBar: AppBar(title: const Text('IVs running')),
    body: AsyncList<List<Map<String, dynamic>>>(
      value: ref.watch(doctorActiveIvOrdersProvider),
      onRefresh: () => ref.refresh(doctorActiveIvOrdersProvider.future),
      empty: (_) => 'No IVs running in your patients.',
      items: (rows) => [for (final order in rows) _Card(order)],
    ),
  );
}

class _Card extends StatelessWidget {
  const _Card(this.order);

  final Json order;

  @override
  Widget build(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
    final additives = (order['additives'] as List).cast<Json>();
    return Card(
      child: ListTile(
        onTap: () => context.push('/doctor/iv-orders/${order['id']}', extra: order),
        title: Text('${order['patientName']} · Bed ${order['bedLabel']}'),
        subtitle: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Text(
              [
                order['medicineName'] as String,
                if (additives.isNotEmpty) additives.map((a) => a['name']).join(', '),
              ].join(' · '),
            ),
            if (order['startedAt'] is String)
              Text(
                'Running since ${clockText(order['startedAt'] as String)} · ${waitText(order['startedAt'] as String)}',
                style: TextStyle(color: scheme.primary),
              ),
          ],
        ),
        trailing: order['pausedAt'] != null
            ? StatusBadge('Paused', color: scheme.onSurfaceVariant)
            : null,
      ),
    );
  }
}
