import 'package:go_router/go_router.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/money.dart';
import '../../shared/time.dart';
import '../consult/consult_draft.dart';
import 'detail_sheet.dart';

/// Counts that need someone at a desk. Tapping explains; nothing is actioned.
class AlertsSection extends StatelessWidget {
  const AlertsSection(this.alerts, {super.key});

  final Json alerts;

  @override
  Widget build(BuildContext context) {
    final rows = [
      (
        Icons.task_alt,
        'Lab reports ready today',
        alerts['labReportsReady'] as int,
        'Reception prints them from Print Inbox on the desktop.',
      ),
      (
        Icons.science_outlined,
        'Lab orders pending',
        alerts['labPending'] as int,
        'Ordered or in progress at the lab.',
      ),
      (
        Icons.print_outlined,
        'Print requests pending',
        alerts['printPending'] as int,
        'Waiting for lab approval.',
      ),
      (
        Icons.assignment_outlined,
        'Tasks not accepted',
        alerts['tasksUnassigned'] as int,
        'Open staff tasks nobody has accepted yet.',
      ),
      (
        Icons.inventory_2_outlined,
        'Low stock items',
        alerts['lowStock'] as int,
        'Pharmacy items at or below their reorder level.',
      ),
    ];
    return Card(
      child: Column(
        children: [
          for (final (icon, label, count, note) in rows)
            ListTile(
              leading: Icon(icon),
              title: Text(label),
              trailing: Text(
                '$count',
                style: TextStyle(
                  fontWeight: FontWeight.w600,
                  fontFeatures: const [FontFeature.tabularFigures()],
                  color: count > 0
                      ? Theme.of(context).colorScheme.primary
                      : null,
                ),
              ),
              onTap: () => showDetailSheet(
                context,
                title: label,
                rows: [('Count', '$count')],
                note: '$note Actions stay on the desktop.',
              ),
            ),
        ],
      ),
    );
  }
}

/// The day's last payments, visits and lab completions, newest first.
class ActivityList extends StatelessWidget {
  const ActivityList(this.events, {super.key, required this.role});

  final List<Json> events;
  final String role;

  @override
  Widget build(BuildContext context) {
    if (events.isEmpty) {
      return const Card(child: ListTile(title: Text('Nothing yet today.')));
    }
    return Card(
      child: Column(
        children: [for (final event in events) _tile(context, event)],
      ),
    );
  }

  Widget _tile(BuildContext context, Json event) {
    final kind = event['kind'] as String;
    final amount = event['amountPaise'] as int?;
    final patientId = event['patientId'] as int?;
    final (icon, verb) = switch (kind) {
      'payment' => (
        Icons.payments_outlined,
        amount != null && amount < 0 ? 'Refund' : 'Payment',
      ),
      'lab' => (Icons.biotech_outlined, 'Lab completed'),
      _ => (Icons.person_add_alt, 'New visit'),
    };
    final detail = [
      verb,
      ?blankToNull(event['detail']),
      if (blankToNull(event['method']) case final method?) methodLabel(method),
    ].join(' · ');
    return ListTile(
      leading: Icon(icon),
      title: Text(event['patientName'] as String),
      subtitle: Text(detail, maxLines: 2, overflow: TextOverflow.ellipsis),
      trailing: Column(
        mainAxisAlignment: MainAxisAlignment.center,
        crossAxisAlignment: CrossAxisAlignment.end,
        children: [
          Text(clockText(event['at'] as String)),
          if (amount != null)
            Text(
              formatMoney(amount),
              style: const TextStyle(
                fontFeatures: [FontFeature.tabularFigures()],
              ),
            ),
        ],
      ),
      onTap: patientId == null
          ? null
          : () => context.push('/$role/patient/$patientId'),
    );
  }
}
