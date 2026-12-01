import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../app/providers.dart';
import '../../shared/api/api_client.dart';
import 'consult_draft.dart';

/// The endpoints the React consult uses. None of them sends a doctor money.
class ConsultApi {
  const ConsultApi(this._client);

  final ApiClient _client;

  Future<Json> visit(int id) => _client.get('/get_visit', query: {'id': id});

  Future<Json> patient(int id) =>
      _client.get('/get_patient', query: {'id': id});

  Future<Json?> consultation(int visitId) =>
      _client.get('/get_consultation', query: {'visitId': visitId});

  Future<void> saveConsultation(Json input) =>
      _client.post<Object?>('/save_consultation', {'input': input});

  /// Newest first.
  Future<List<Json>> prescriptions(int visitId) =>
      _list('/list_prescriptions', {'visitId': visitId});

  Future<void> createPrescription(Json input) =>
      _client.post<Object?>('/create_prescription', {'input': input});

  Future<void> updatePrescription(int id, Json input) =>
      _client.post<Object?>('/update_prescription', {'id': id, 'input': input});

  Future<List<Json>> labTests() => _active('/list_lab_tests');

  Future<List<Json>> labProfiles() => _active('/list_lab_profiles');

  Future<List<Json>> labOrders(int visitId) =>
      _list('/list_visit_lab_orders', {'visitId': visitId});

  Future<void> createLabOrder(Json input) =>
      _client.post<Object?>('/create_lab_order', {'input': input});

  Future<List<Json>> ivOrders(int visitId) =>
      _list('/list_visit_iv_recordings', {'visitId': visitId});

  Future<void> createIvOrder(Json input) =>
      _client.post<Object?>('/create_iv_recording', {'input': input});

  Future<List<Json>> visits() => _list('/list_visits');

  Future<List<Json>> patientPrescriptions(int patientId) =>
      _list('/list_patient_prescriptions', {'patientId': patientId});

  Future<List<Json>> patientLabOrders(int patientId) =>
      _list('/list_patient_lab_orders', {'patientId': patientId});

  Future<List<Json>> _active(String path) async => [
    for (final row in await _list(path))
      if (row['active'] == true) row,
  ];

  Future<List<Json>> _list(String path, [Map<String, Object?>? query]) async =>
      (await _client.get<List<dynamic>>(path, query: query)).cast<Json>();
}

final consultApiProvider = Provider<ConsultApi>(
  (ref) => ConsultApi(ref.watch(apiClientProvider)),
);

final visitProvider = FutureProvider.autoDispose.family<Json, int>(
  (ref, id) => ref.watch(consultApiProvider).visit(id),
);

final patientProvider = FutureProvider.autoDispose.family<Json, int>(
  (ref, id) => ref.watch(consultApiProvider).patient(id),
);

final labTestsProvider = FutureProvider.autoDispose<List<Json>>(
  (ref) => ref.watch(consultApiProvider).labTests(),
);

final labProfilesProvider = FutureProvider.autoDispose<List<Json>>(
  (ref) => ref.watch(consultApiProvider).labProfiles(),
);

final visitLabOrdersProvider = FutureProvider.autoDispose
    .family<List<Json>, int>(
      (ref, id) => ref.watch(consultApiProvider).labOrders(id),
    );

final visitIvOrdersProvider = FutureProvider.autoDispose
    .family<List<Json>, int>(
      (ref, id) => ref.watch(consultApiProvider).ivOrders(id),
    );

/// The server has no drug catalogue, so medicine names are suggested from what
/// this doctor prescribed to the patient before.
final medicineNamesProvider = FutureProvider.autoDispose
    .family<List<String>, int>((ref, patientId) async {
      final api = ref.watch(consultApiProvider);
      final names = {
        for (final rx in await api.patientPrescriptions(patientId))
          for (final item in rx['items'] as List)
            (item as Json)['medicineName'] as String,
      };
      return names.toList()..sort();
    });
