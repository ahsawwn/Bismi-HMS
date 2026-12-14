import 'dart:async';

import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../app/providers.dart';
import '../../shared/api/api_client.dart';
import '../consult/consult_api.dart';
import '../consult/consult_draft.dart';

/// Search results and a patient's record stay this long after leaving them.
const lookupCacheTime = Duration(seconds: 60);

/// The doctor's patient lookup. Read-only: nothing here writes.
class PatientsApi {
  const PatientsApi(this._client);

  final ApiClient _client;

  /// A blank query returns the last patients this doctor consulted.
  Future<List<Json>> lookup(String query) =>
      _list('/lookup_patients', {'query': query.trim()});

  /// The patient and, when today's open visit is with another doctor, who.
  Future<Json> patient(int patientId) =>
      _client.get<Json>('/get_patient_lookup', query: {'patientId': patientId});

  Future<List<Json>> visits(int patientId) async {
    final history = await _client.get<Json>(
      '/get_patient_history',
      query: {'patientId': patientId},
    );
    return (history['visits'] as List).cast<Json>();
  }

  Future<List<Json>> ivOrders(int patientId) =>
      _list('/list_patient_iv_recordings', {'patientId': patientId});

  /// Every reading across this patient's visits, newest first.
  Future<List<Json>> vitals(int patientId) =>
      _list('/list_patient_vitals', {'patientId': patientId});

  Future<List<Json>> _list(String path, Map<String, Object?> query) async =>
      (await _client.get<List<dynamic>>(path, query: query)).cast<Json>();
}

final patientsApiProvider = Provider<PatientsApi>(
  (ref) => PatientsApi(ref.watch(apiClientProvider)),
);

/// Keeps a result for [lookupCacheTime] after its last listener goes.
void _cache(Ref ref) {
  final link = ref.keepAlive();
  Timer? timer;
  ref.onCancel(() => timer = Timer(lookupCacheTime, link.close));
  ref.onResume(() => timer?.cancel());
  ref.onDispose(() => timer?.cancel());
}

final patientSearchProvider = FutureProvider.autoDispose
    .family<List<Json>, String>((ref, query) {
      _cache(ref);
      return ref.watch(patientsApiProvider).lookup(query);
    });

final patientLookupProvider = FutureProvider.autoDispose.family<Json, int>((
  ref,
  patientId,
) {
  _cache(ref);
  return ref.watch(patientsApiProvider).patient(patientId);
});

final patientVisitsProvider = FutureProvider.autoDispose
    .family<List<Json>, int>((ref, patientId) {
      _cache(ref);
      return ref.watch(patientsApiProvider).visits(patientId);
    });

final patientPrescriptionsProvider = FutureProvider.autoDispose
    .family<List<Json>, int>((ref, patientId) {
      _cache(ref);
      return ref.watch(consultApiProvider).patientPrescriptions(patientId);
    });

final patientLabOrdersProvider = FutureProvider.autoDispose
    .family<List<Json>, int>((ref, patientId) {
      _cache(ref);
      return ref.watch(consultApiProvider).patientLabOrders(patientId);
    });

final patientIvOrdersProvider = FutureProvider.autoDispose
    .family<List<Json>, int>((ref, patientId) {
      _cache(ref);
      return ref.watch(patientsApiProvider).ivOrders(patientId);
    });

final patientVitalsProvider = FutureProvider.autoDispose
    .family<List<Json>, int>((ref, patientId) {
      _cache(ref);
      return ref.watch(patientsApiProvider).vitals(patientId);
    });

/// A visit's consultation, read-only.
final visitConsultationProvider = FutureProvider.autoDispose.family<Json?, int>(
  (ref, visitId) => ref.watch(consultApiProvider).consultation(visitId),
);
