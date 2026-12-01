import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/api/api_exception.dart';
import '../../shared/models/attendance.dart';
import '../../shared/time.dart';
import 'attendance_api.dart';
import 'end_shift_dialog.dart';

/// Today's attendance on the Profile page.
class AttendanceCard extends ConsumerWidget {
  const AttendanceCard({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final attendance = ref.watch(myAttendanceProvider);
    final record = attendance.value;
    return Card(
      child: Column(
        children: [
          ListTile(
            leading: const Icon(Icons.schedule),
            title: const Text('Attendance'),
            subtitle: Text(_status(attendance)),
          ),
          if (record != null && record.onDuty)
            Padding(
              padding: const EdgeInsets.fromLTRB(16, 0, 16, 16),
              child: FilledButton(
                onPressed: () => showEndShiftDialog(context),
                child: const Text('End Shift'),
              ),
            ),
        ],
      ),
    );
  }

  String _status(AsyncValue<Attendance?> attendance) {
    if (!attendance.hasValue) {
      return attendance.hasError ? errorText(attendance.error!) : 'Loading…';
    }
    final record = attendance.value;
    if (record == null) return "You haven't checked in today";
    final since = dateClockText(record.checkInAt);
    if (record.onDuty) return 'On duty since $since';
    return 'Checked out at ${clockText(record.checkOutAt!)} (in at $since)';
  }
}
