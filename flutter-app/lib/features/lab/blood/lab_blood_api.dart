import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../../app/providers.dart';
import '../../../shared/api/api_client.dart';
import '../../../shared/api/polling.dart';
import '../../consult/consult_draft.dart';

/// The lab bench part of the blood bank, on the desktop's commands. The
/// server decides compatibility (matrix, expiry, second verifier); the phone
/// only shows its verdicts. Receiving, discarding and returning units stay on
/// the desktop.
class LabBloodApi {
  const LabBloodApi(this._client);

  final ApiClient _client;

  Future<Json> dashboard() => _client.get<Json>('/get_bloodbank_dashboard');

  Future<List<Json>> requests() async =>
      (await _client.get<List<dynamic>>('/list_blood_requests')).cast<Json>();

  Future<List<Json>> crossMatches(int requestId) async =>
      (await _client.get<List<dynamic>>(
        '/list_request_cross_matches',
        query: {'requestId': requestId},
      )).cast<Json>();

  Future<Json> candidates(int requestId, String? testedGroup) =>
      _client.get<Json>(
        '/get_match_candidates',
        query: {'requestId': requestId, 'patientBloodGroup': ?testedGroup},
      );

  /// [units] are `{unitId, result}`; [testedGroup] only when the patient
  /// record has no group yet (the server stores it).
  Future<void> match(
    int requestId,
    List<Json> units,
    String method,
    String? testedGroup,
  ) => _client.post<Object?>('/match_blood_units', {
    'input': {
      'requestId': requestId,
      'units': units,
      'method': method,
      'patientBloodGroup': testedGroup,
    },
  });

  Future<void> verify(int crossMatchId) => _client.post<Object?>(
    '/verify_crossmatch',
    {'crossMatchId': crossMatchId},
  );

  Future<void> issue(int requestId, List<int> unitIds) => _client.post<Object?>(
    '/issue_blood_units',
    {'requestId': requestId, 'unitIds': unitIds},
  );
}

final labBloodApiProvider = Provider<LabBloodApi>(
  (ref) => LabBloodApi(ref.watch(apiClientProvider)),
);

final bloodDashboardProvider = FutureProvider.autoDispose<Json>((ref) {
  pollWhileVisible(ref, const Duration(seconds: 30));
  return ref.watch(labBloodApiProvider).dashboard();
});

const openRequestStatuses = {
  'pending',
  'matched',
  'issued',
  'partially_transfused',
};

final openBloodRequestsProvider = FutureProvider.autoDispose<List<Json>>((
  ref,
) async {
  pollWhileVisible(ref, const Duration(seconds: 30));
  final rows = await ref.watch(labBloodApiProvider).requests();
  return [
    for (final r in rows)
      if (openRequestStatuses.contains(r['status'])) r,
  ];
});

final requestCrossMatchesProvider = FutureProvider.autoDispose
    .family<List<Json>, int>(
      (ref, requestId) =>
          ref.watch(labBloodApiProvider).crossMatches(requestId),
    );

const bloodGroups = ['A+', 'A-', 'B+', 'B-', 'AB+', 'AB-', 'O+', 'O-'];
const componentLabels = {
  'whole': 'Whole blood',
  'prbc': 'PRBC',
  'ffp': 'FFP',
  'platelets': 'Platelets',
  'cryo': 'Cryo',
};
const matchMethods = {
  'immediate_spin': 'Immediate spin',
  'gel_card': 'Gel card',
  'tube': 'Tube',
  'iAT': 'Indirect antiglobulin (IAT)',
};

String componentLabel(Object? c) => componentLabels[c] ?? '$c';

/// Refreshes the lists after a match, verify or issue.
void refreshBlood(WidgetRef ref, int requestId) {
  ref
    ..invalidate(openBloodRequestsProvider)
    ..invalidate(bloodDashboardProvider)
    ..invalidate(requestCrossMatchesProvider(requestId));
}
