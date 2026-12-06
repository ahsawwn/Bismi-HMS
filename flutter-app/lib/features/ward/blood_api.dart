import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../app/providers.dart';
import '../../shared/api/api_client.dart';
import '../../shared/api/polling.dart';
import '../consult/consult_draft.dart';

/// Blood on the ward: issued units waiting at the bedside and this stay's
/// transfusions. The server re-checks issue, expiry and ABO/Rh compatibility
/// on every start; the phone never decides compatibility.
class BloodApi {
  const BloodApi(this._client);

  final ApiClient _client;

  Future<Json> admissionBlood(int admissionId) => _client.get<Json>(
    '/get_admission_blood',
    query: {'admissionId': admissionId},
  );

  Future<Json> start(int crossMatchId, Json preVitals) => _client.post<Json>(
    '/start_transfusion',
    {'crossMatchId': crossMatchId, 'preVitals': preVitals},
  );

  Future<Json> end(int transfusionId, Json input) => _client.post<Json>(
    '/end_transfusion',
    {'transfusionId': transfusionId, 'input': input},
  );
}

final bloodApiProvider = Provider<BloodApi>(
  (ref) => BloodApi(ref.watch(apiClientProvider)),
);

final admissionBloodProvider = FutureProvider.autoDispose.family<Json, int>((
  ref,
  admissionId,
) {
  pollWhileVisible(ref, const Duration(seconds: 30));
  return ref.watch(bloodApiProvider).admissionBlood(admissionId);
});

const componentLabels = {
  'whole': 'Whole blood',
  'prbc': 'PRBC',
  'ffp': 'FFP',
  'platelets': 'Platelets',
  'cryo': 'Cryo',
};

const reactionLabels = {
  'mild_febrile': 'Mild febrile',
  'allergic': 'Allergic',
  'hemolytic': 'Hemolytic',
  'trali': 'TRALI',
  'other': 'Other',
};

String componentLabel(Object? value) =>
    componentLabels[value] ?? '${value ?? ''}';
