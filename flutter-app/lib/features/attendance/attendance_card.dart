import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/api/api_exception.dart';
import '../../shared/time.dart';
import '../../shared/widgets/app_messages.dart';
import 'attendance_api.dart';
import 'attendance_scan_screen.dart';
import 'attendance_state.dart';
import 'end_shift_dialog.dart';

/// Today's attendance on the Profile page: status, worked time and the
/// actions. With QR attendance on every action opens the scanner.
class AttendanceCard extends ConsumerWidget {
  const AttendanceCard({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final attendance = ref.watch(myAttendanceStateProvider);
    final state = attendance.value;
    return Card(
      child: Column(
        children: [
          ListTile(
            leading: const Icon(Icons.schedule),
            title: const Text('Attendance'),
            subtitle: Text(_status(attendance)),
          ),
          if (state?.pendingOverride case final pending?)
            ListTile(
              leading: const Icon(Icons.hourglass_top),
              title: Text(
                'Waiting for an admin: ${pending.action?.label ?? 'request'}',
              ),
              subtitle: Text('Asked at ${clockText(pending.requestedAt)}'),
              trailing: TextButton(
                onPressed: () => _cancel(ref, pending.id),
                child: const Text('Cancel'),
              ),
            ),
          if (state != null)
            Padding(
              padding: const EdgeInsets.fromLTRB(16, 0, 16, 16),
              child: Wrap(
                spacing: 8,
                runSpacing: 8,
                children: _actions(context, state),
              ),
            ),
        ],
      ),
    );
  }

  List<Widget> _actions(BuildContext context, AttendanceState state) {
    if (!state.qrEnabled) {
      // QR off: check-in from the app bar, check-out with a reception OTP.
      return [
        if (state.checkedIn)
          FilledButton(
            onPressed: () => showEndShiftDialog(context),
            child: const Text('End Shift'),
          ),
      ];
    }
    void scan(AttendanceAction? action) =>
        openAttendanceScan(context, action: action);
    if (!state.checkedIn && !state.hasShift) {
      return [
        FilledButton.icon(
          onPressed: () => scan(AttendanceAction.checkIn),
          icon: const Icon(Icons.qr_code_scanner),
          label: const Text('Check In'),
        ),
      ];
    }
    final end = state.hasShift
        ? AttendanceAction.shiftClose
        : AttendanceAction.checkOut;
    return [
      if (state.paused)
        FilledButton(
          onPressed: () => scan(AttendanceAction.resume),
          child: const Text('Resume'),
        )
      else if (state.checkedIn)
        OutlinedButton(
          onPressed: () => scan(AttendanceAction.pause),
          child: const Text('Pause'),
        )
      else
        FilledButton(
          onPressed: () => scan(AttendanceAction.checkIn),
          child: const Text('Check In'),
        ),
      FilledButton.tonal(
        onPressed: () => scan(end),
        child: Text(state.hasShift ? 'Close Shift' : 'End Shift'),
      ),
    ];
  }

  Future<void> _cancel(WidgetRef ref, int id) async {
    try {
      await ref.read(attendanceApiProvider).cancelOverride(id);
      ref.invalidate(myAttendanceStateProvider);
      showMessage('Request cancelled');
    } catch (error) {
      showFailure(error);
    }
  }

  String _status(AsyncValue<AttendanceState> attendance) {
    if (!attendance.hasValue) {
      return attendance.hasError ? errorText(attendance.error!) : 'Loading…';
    }
    final state = attendance.value!;
    final worked = 'Worked today: ${workedText(state.workedMinutes)}';
    if (!state.checkedIn) {
      return state.workedMinutes > 0
          ? 'Checked out · $worked'
          : "You haven't checked in today";
    }
    final since = dateClockText(state.checkInAt!);
    return state.paused
        ? 'Paused (in since $since) · $worked'
        : 'On duty since $since · $worked';
  }
}
