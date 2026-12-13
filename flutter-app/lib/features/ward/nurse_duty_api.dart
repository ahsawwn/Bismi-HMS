import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../app/providers.dart';
import '../../shared/api/api_client.dart';
import '../consult/consult_draft.dart';

/// `on`, `paused` or `off`; `onHomeVisit` means an active home visit is
/// showing `on` even though the stored status underneath may be `paused`.
class NurseDutyStatus {
  const NurseDutyStatus({
    required this.status,
    required this.reason,
    required this.onHomeVisit,
  });

  final String status;
  final String? reason;
  final bool onHomeVisit;

  factory NurseDutyStatus.fromJson(Map<String, dynamic> json) =>
      NurseDutyStatus(
        status: json['status'] as String,
        reason: json['reason'] as String?,
        onHomeVisit: json['onHomeVisit'] as bool? ?? false,
      );
}

class NurseDutyApi {
  const NurseDutyApi(this._client);

  final ApiClient _client;

  Future<NurseDutyStatus> myStatus() async =>
      NurseDutyStatus.fromJson(await _client.get<Json>('/get_nurse_duty_status'));

  /// `status` is `on` (resume) or `paused`; throws `NOT_CHECKED_IN` if the
  /// nurse has not checked in today.
  Future<NurseDutyStatus> setStatus(String status, [String? reason]) async =>
      NurseDutyStatus.fromJson(
        await _client.post<Json>('/set_nurse_duty_status', {
          'status': status,
          'reason': reason,
        }),
      );

  Future<NurseDutyStatus> startHomeVisit(int visitId) async =>
      NurseDutyStatus.fromJson(
        await _client.post<Json>('/start_home_visit_nurse', {'visitId': visitId}),
      );

  Future<NurseDutyStatus> completeHomeVisit(int visitId) async =>
      NurseDutyStatus.fromJson(
        await _client.post<Json>('/complete_home_visit_nurse', {'visitId': visitId}),
      );

  Future<List<Json>> myHomeVisits() async =>
      (await _client.get<List<dynamic>>('/list_my_home_visits')).cast<Json>();
}

final nurseDutyApiProvider = Provider<NurseDutyApi>(
  (ref) => NurseDutyApi(ref.watch(apiClientProvider)),
);

final nurseDutyProvider = FutureProvider.autoDispose<NurseDutyStatus>(
  (ref) => ref.watch(nurseDutyApiProvider).myStatus(),
);

final nurseHomeVisitsProvider = FutureProvider.autoDispose<List<Json>>(
  (ref) => ref.watch(nurseDutyApiProvider).myHomeVisits(),
);
