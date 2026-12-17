import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../app/providers.dart';
import '../../shared/api/api_client.dart';
import '../../shared/api/polling.dart';
import '../consult/consult_draft.dart';

/// OPD vitals: nurses record them for today's out-patient visits; doctors read
/// them in the consult and can ask every nurse for them with a task.
class OpdVitalsApi {
  const OpdVitalsApi(this._client);

  final ApiClient _client;

  /// Today's OPD and walk-in lab visits, oldest first, with `lastVitalsAt`.
  Future<List<Json>> queue() async =>
      (await _client.get<List<dynamic>>('/get_today_opd_vitals_queue'))
          .cast<Json>();

  Future<Json> record(int visitId, Json vitals) => _client.post<Json>(
    '/record_opd_vitals',
    {'visitId': visitId, 'vitals': vitals},
  );

  /// This visit's readings only, newest first.
  Future<List<Json>> visitVitals(int visitId) async =>
      (await _client.get<List<dynamic>>(
        '/get_visit_vitals',
        query: {'visitId': visitId},
      )).cast<Json>();

  /// Informational abnormal-vitals bands (hospital-tunable, never blocking).
  Future<Json> thresholds() => _client.get<Json>('/get_vitals_thresholds');

  /// Whether completing an OPD/walk-in-lab consult needs vitals first.
  Future<Json> requirement() => _client.get<Json>('/get_opd_vitals_requirement');

  /// A task offered to every nurse; the first to accept takes it.
  Future<void> callNurse({
    required int visitId,
    required String patientName,
    String? tokenLabel,
  }) => _client.post<Object?>('/create_task', {
    'input': {
      'title':
          'Vitals needed · $patientName · ${tokenLabel ?? 'Visit #$visitId'}',
      'priority': 'normal',
      'targetType': 'role',
      'targetRole': 'nurse',
      'targetVisitId': visitId,
      'expiresInMinutes': 120,
    },
  });
}

final opdVitalsApiProvider = Provider<OpdVitalsApi>(
  (ref) => OpdVitalsApi(ref.watch(apiClientProvider)),
);

final opdVitalsQueueProvider = FutureProvider.autoDispose<List<Json>>((ref) {
  pollWhileVisible(ref, const Duration(seconds: 30));
  return ref.watch(opdVitalsApiProvider).queue();
});

final visitVitalsProvider = FutureProvider.autoDispose.family<List<Json>, int>((
  ref,
  visitId,
) {
  pollWhileVisible(ref, const Duration(seconds: 30));
  return ref.watch(opdVitalsApiProvider).visitVitals(visitId);
});

/// Rarely changes; kept alive for the session instead of refetched per card.
final vitalsThresholdsProvider = FutureProvider.autoDispose<Json>((ref) {
  ref.keepAlive();
  return ref.watch(opdVitalsApiProvider).thresholds();
});

/// Rarely changes; kept alive for the session instead of refetched per card.
final opdVitalsRequirementProvider = FutureProvider.autoDispose<Json>((ref) {
  ref.keepAlive();
  return ref.watch(opdVitalsApiProvider).requirement();
});

/// Today's OPD visits still without vitals: the badge on the nurse's OPD tab.
final opdWaitingCountProvider = Provider.autoDispose<int>((ref) {
  final rows = ref.watch(opdVitalsQueueProvider).value ?? const <Json>[];
  return rows.where((row) => row['lastVitalsAt'] == null).length;
});
