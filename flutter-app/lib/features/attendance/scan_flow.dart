import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/api/api_exception.dart';
import 'attendance_api.dart';
import 'attendance_state.dart';
import 'scan_dialogs.dart';

/// Sends a scanned token or typed code. Without [preset] the server picks the
/// action (arriving → check in, paused → resume) or asks; then the person
/// chooses and it is sent again (the question did not spend the token). A
/// shift close asks for the counted cash first. Null when they cancelled.
Future<String?> submitAttendanceProof(
  BuildContext context,
  WidgetRef ref, {
  String? token,
  String? code,
  AttendanceAction? preset,
}) async {
  final api = ref.read(attendanceApiProvider);
  var action = preset;
  int? cash;
  for (var attempt = 0; attempt < 3; attempt++) {
    if (action == AttendanceAction.shiftClose && cash == null) {
      if (!context.mounted) return null;
      cash = await askCash(context);
      if (cash == null) return null;
    }
    try {
      final message = await api.scan(
        token: token,
        code: code,
        action: action,
        closingCashPaise: cash,
      );
      ref.invalidate(myAttendanceStateProvider);
      ref.invalidate(myAttendanceProvider);
      return message;
    } on ApiException catch (error) {
      if (error.code != 'QR_ACTION_REQUIRED') rethrow;
      final state = await api.state();
      if (!context.mounted) return null;
      action = await pickAction(context, state.choices);
      if (action == null) return null;
    }
  }
  throw const ApiException(
    'QR_ACTION_REQUIRED',
    'Choose what to do and scan again.',
  );
}

/// No usable QR or code: asks every admin to record [action]. True when sent.
Future<bool> requestAdminOverride(
  BuildContext context,
  WidgetRef ref,
  AttendanceAction action,
) async {
  int? cash;
  if (action == AttendanceAction.shiftClose) {
    cash = await askCash(context);
    if (cash == null) return false;
  }
  if (!context.mounted) return false;
  final reason = await askOverrideReason(context, action);
  if (reason == null) return false;
  await ref
      .read(attendanceApiProvider)
      .requestOverride(
        action,
        reason: reason.isEmpty ? null : reason,
        closingCashPaise: cash,
      );
  ref.invalidate(myAttendanceStateProvider);
  return true;
}
