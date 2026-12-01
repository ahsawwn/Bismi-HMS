import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/models/lab_order.dart';
import '../../shared/widgets/async_list.dart';
import 'lab_api.dart';
import 'lab_groups.dart';

class LabCompletedScreen extends ConsumerWidget {
  const LabCompletedScreen({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    return AsyncList<List<LabOrderSummary>>(
      value: ref.watch(labOrdersProvider),
      onRefresh: () => ref.refresh(labOrdersProvider.future),
      empty: (_) => 'No orders completed today.',
      items: (orders) => [
        for (final order in completedOn(orders, DateTime.now()))
          Card(
            child: ListTile(
              leading: const Icon(Icons.task_alt),
              title: Text(order.patientName ?? 'Unknown patient'),
              subtitle: Text(
                '${visitLine(order.visitId, order.tokenLabel, order.doctorName)}'
                '\n${testsText(order.testCount)}',
              ),
              trailing: Text(localClock(order.completedAt)),
              onTap: () => context.push('/lab/order/${order.id}'),
            ),
          ),
      ],
    );
  }
}
