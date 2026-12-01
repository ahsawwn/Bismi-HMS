import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/time.dart';
import '../../shared/widgets/app_messages.dart';
import 'attendance_api.dart';

/// "Check In", or "On duty since 09:14". Staff on a split shift may check in
/// again after checking out.
class CheckInButton extends ConsumerStatefulWidget {
  const CheckInButton({super.key});

  @override
  ConsumerState<CheckInButton> createState() => _CheckInButtonState();
}

class _CheckInButtonState extends ConsumerState<CheckInButton> {
  bool _busy = false;

  Future<void> _checkIn() async {
    setState(() => _busy = true);
    try {
      await ref.read(attendanceApiProvider).checkIn();
      showMessage('Checked in');
    } catch (error) {
      showFailure(error);
    }
    if (!mounted) return;
    ref.invalidate(myAttendanceProvider);
    setState(() => _busy = false);
  }

  @override
  Widget build(BuildContext context) {
    final attendance = ref.watch(myAttendanceProvider);
    // Nothing until the server has said whether this person is in.
    if (!attendance.hasValue) return const SizedBox.shrink();
    final record = attendance.value;
    if (record != null && record.onDuty) {
      return Text(
        'On duty since\n${clockText(record.checkInAt)}',
        textAlign: TextAlign.end,
        style: Theme.of(context).textTheme.labelSmall,
      );
    }
    return TextButton(
      onPressed: _busy ? null : _checkIn,
      child: const Text('Check In'),
    );
  }
}
