import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/time.dart';
import '../../shared/widgets/app_messages.dart';
import 'attendance_api.dart';
import 'attendance_scan_screen.dart';

/// App-bar duty control. With QR attendance on: "Check In" opens the scanner;
/// on duty it shows "On duty since 09:14" (or "Paused") and opens the scanner
/// too, which asks Pause / Check out. With QR off, check-in is one tap.
class CheckInButton extends ConsumerStatefulWidget {
  const CheckInButton({super.key});

  @override
  ConsumerState<CheckInButton> createState() => _CheckInButtonState();
}

class _CheckInButtonState extends ConsumerState<CheckInButton> {
  bool _busy = false;

  Future<void> _plainCheckIn() async {
    setState(() => _busy = true);
    try {
      await ref.read(attendanceApiProvider).checkIn();
      showMessage('Checked in');
    } catch (error) {
      showFailure(error);
    }
    if (!mounted) return;
    ref.invalidate(myAttendanceStateProvider);
    ref.invalidate(myAttendanceProvider);
    setState(() => _busy = false);
  }

  @override
  Widget build(BuildContext context) {
    final attendance = ref.watch(myAttendanceStateProvider);
    // Nothing until the server has said whether this person is in.
    if (!attendance.hasValue) return const SizedBox.shrink();
    final state = attendance.value!;
    if (state.checkedIn) {
      final label = state.paused
          ? 'Paused\nTap to resume'
          : 'On duty since\n${clockText(state.checkInAt!)}';
      final text = Text(
        label,
        textAlign: TextAlign.end,
        style: Theme.of(context).textTheme.labelSmall,
      );
      if (!state.qrEnabled) return text;
      return InkWell(
        borderRadius: BorderRadius.circular(6),
        onTap: () => openAttendanceScan(context),
        child: Padding(padding: const EdgeInsets.all(4), child: text),
      );
    }
    return TextButton(
      onPressed: _busy
          ? null
          : (state.qrEnabled
                ? () => openAttendanceScan(context)
                : _plainCheckIn),
      child: const Text('Check In'),
    );
  }
}
