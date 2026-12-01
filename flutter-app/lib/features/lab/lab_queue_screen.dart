import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/models/lab_order.dart';
import '../../shared/time.dart';
import '../../shared/widgets/async_list.dart';
import '../../shared/widgets/status_badge.dart';
import 'lab_api.dart';
import 'lab_groups.dart';

class LabQueueScreen extends ConsumerWidget {
  const LabQueueScreen({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    return AsyncList<List<LabOrderSummary>>(
      value: ref.watch(labOrdersProvider),
      onRefresh: () => ref.refresh(labOrdersProvider.future),
      empty: (_) => 'No pending lab orders.',
      items: (orders) => [
        for (final group in pendingByVisit(orders)) _VisitCard(group),
      ],
    );
  }
}

/// The server tells lab staff the patient and the visit, not the doctor or the
/// token.
class _VisitCard extends StatelessWidget {
  const _VisitCard(this.group);

  final LabVisitGroup group;

  @override
  Widget build(BuildContext context) {
    void open(LabOrderSummary order) => context.push('/lab/order/${order.id}');
    final single = group.orders.length == 1;
    return Card(
      child: Column(
        children: [
          ListTile(
            title: Text(group.patientName),
            subtitle: Text(
              'Visit #${group.visitId} · ${testsText(group.testCount)}',
            ),
            trailing: StatusBadge('Oldest: ${waitText(group.oldestAt)}'),
            onTap: () => open(group.orders.first),
          ),
          if (!single)
            for (final order in group.orders)
              ListTile(
                dense: true,
                leading: const Icon(Icons.science_outlined),
                title: Text(
                  'Order #${order.id} · ${testsText(order.testCount)}',
                ),
                subtitle: Text(waitText(order.orderedAt)),
                trailing: const Icon(Icons.chevron_right),
                onTap: () => open(order),
              ),
        ],
      ),
    );
  }
}
