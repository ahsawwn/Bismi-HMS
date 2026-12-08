import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../app/providers.dart';
import '../../shared/api/api_client.dart';
import '../../shared/api/polling.dart';
import '../../shared/models/attendance.dart';
import 'attendance_state.dart';

/// Reception's shift close can also check a person out.
const attendancePollInterval = Duration(minutes: 1);

class AttendanceApi {
  const AttendanceApi(this._client);

  final ApiClient _client;

  /// The open record (also one from last night), else today's latest, else
  /// null.
  Future<Attendance?> mine() async {
    final json = await _client.get<Map<String, dynamic>?>('/get_my_attendance');
    return json == null ? null : Attendance.fromJson(json);
  }

  Future<void> checkIn() => _client.post<Object?>('/check_in');

  /// OTP check-out: only while QR attendance is off (or its OTP fallback is on).
  Future<void> checkOut(String otpCode) => _client.post<Object?>('/check_out', {
    'input': {'otpCode': otpCode},
  });

  Future<AttendanceState> state() async => AttendanceState.fromJson(
    await _client.get<Map<String, dynamic>>('/get_my_attendance_state'),
  );

  /// A scanned station token or a typed 6-digit code. Without [action] the
  /// server picks one, or refuses with `QR_ACTION_REQUIRED` (token not spent).
  /// Returns the server's message ("Checked in at 09:14").
  Future<String> scan({
    String? token,
    String? code,
    AttendanceAction? action,
    int? closingCashPaise,
  }) async {
    final json = await _client.post<Map<String, dynamic>>(
      '/scan_attendance_qr',
      {
        'input': {
          'token': ?token,
          'code': ?code,
          'action': ?action?.wire,
          'closingCashPaise': ?closingCashPaise,
        },
      },
    );
    return json['message'] as String? ?? 'Done';
  }

  Future<void> requestOverride(
    AttendanceAction action, {
    String? reason,
    int? closingCashPaise,
  }) => _client.post<Object?>('/request_attendance_override', {
    'input': {
      'action': action.wire,
      'reason': ?reason,
      'closingCashPaise': ?closingCashPaise,
    },
  });

  Future<void> cancelOverride(int id) =>
      _client.post<Object?>('/cancel_attendance_override', {'id': id});
}

final attendanceApiProvider = Provider<AttendanceApi>(
  (ref) => AttendanceApi(ref.watch(apiClientProvider)),
);

final myAttendanceStateProvider = FutureProvider.autoDispose<AttendanceState>((
  ref,
) {
  pollWhileVisible(ref, attendancePollInterval);
  return ref.watch(attendanceApiProvider).state();
});

final myAttendanceProvider = FutureProvider.autoDispose<Attendance?>((ref) {
  pollWhileVisible(ref, attendancePollInterval);
  return ref.watch(attendanceApiProvider).mine();
});
