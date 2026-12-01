import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../app/providers.dart';
import '../../shared/api/api_client.dart';
import '../../shared/api/polling.dart';
import '../../shared/models/attendance.dart';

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

  Future<void> checkOut(String otpCode) => _client.post<Object?>('/check_out', {
    'input': {'otpCode': otpCode},
  });
}

final attendanceApiProvider = Provider<AttendanceApi>(
  (ref) => AttendanceApi(ref.watch(apiClientProvider)),
);

final myAttendanceProvider = FutureProvider.autoDispose<Attendance?>((ref) {
  pollWhileVisible(ref, attendancePollInterval);
  return ref.watch(attendanceApiProvider).mine();
});
