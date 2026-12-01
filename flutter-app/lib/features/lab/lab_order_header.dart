import 'package:material_ui/material_ui.dart';

import '../../shared/models/lab_order.dart';
import '../../shared/time.dart';
import 'lab_groups.dart';

class LabOrderHeader extends StatelessWidget {
  const LabOrderHeader(this.order, {super.key});

  final LabOrder order;

  @override
  Widget build(BuildContext context) => Card(
    child: Padding(
      padding: const EdgeInsets.all(16),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        spacing: 4,
        children: [
          Text(
            order.patientName ?? 'Unknown patient',
            style: Theme.of(context).textTheme.titleMedium,
          ),
          Text(visitLine(order.visitId, order.tokenLabel, order.doctorName)),
          Text(testsText(order.items.length)),
          Text(
            [
              'Ordered ${dateClockText(order.orderedAt)}',
              if (order.status == LabStatus.completed)
                'completed ${localClock(order.completedAt)}',
              if (order.status == LabStatus.cancelled) 'cancelled',
            ].join(' · '),
          ),
          if (order.notes case final notes? when notes.isNotEmpty)
            Text('Notes: $notes'),
        ],
      ),
    ),
  );
}
