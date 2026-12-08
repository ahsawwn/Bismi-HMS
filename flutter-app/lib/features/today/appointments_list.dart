import 'package:go_router/go_router.dart';
import 'package:material_ui/material_ui.dart';

import '../consult/consult_draft.dart';

/// Follow-ups due today. Tap opens the patient; check-in is done at the desk.
class AppointmentsList extends StatelessWidget {
  const AppointmentsList(this.rows, {super.key, required this.role});

  final List<Json> rows;
  final String role;

  @override
  Widget build(BuildContext context) {
    if (rows.isEmpty) {
      return const Card(
        child: ListTile(title: Text('No follow-ups due today.')),
      );
    }
    return Card(
      child: Column(
        children: [
          for (final row in rows)
            ListTile(
              leading: Icon(
                row['arrived'] == true
                    ? Icons.how_to_reg
                    : Icons.event_outlined,
                color: row['arrived'] == true
                    ? Theme.of(context).colorScheme.primary
                    : null,
              ),
              title: Text(row['patientName'] as String),
              subtitle: Text(
                [
                  ?blankToNull(row['doctorName']),
                  ?blankToNull(row['reason']),
                  'seen ${row['originalDate']}',
                  if (row['arrived'] == true) 'arrived',
                ].join(' · '),
                maxLines: 2,
                overflow: TextOverflow.ellipsis,
              ),
              trailing: row['patientId'] == null
                  ? null
                  : const Icon(Icons.chevron_right),
              onTap: row['patientId'] == null
                  ? null
                  : () => context.push('/$role/patient/${row['patientId']}'),
            ),
        ],
      ),
    );
  }
}
