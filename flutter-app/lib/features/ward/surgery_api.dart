import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../app/providers.dart';
import '../../shared/api/api_client.dart';
import '../../shared/api/polling.dart';
import '../consult/consult_draft.dart';

/// Surgeries of this hospital stay and the nurse's post-op rounds. The server
/// scopes both to the nurse's ward (or the OT nurses of the surgery). Rounds
/// are append-only and only accepted once the surgery is completed.
class SurgeryApi {
  const SurgeryApi(this._client);

  final ApiClient _client;

  Future<List<Json>> admissionSurgeries(int admissionId) async {
    final rows = await _client.get<List<dynamic>>(
      '/list_admission_surgeries',
      query: {'admissionId': admissionId},
    );
    return rows.cast<Json>();
  }

  Future<Json> surgery(int surgeryId) =>
      _client.get<Json>('/get_surgery', query: {'surgeryId': surgeryId});

  Future<Json> addRound(int surgeryId, Json input) => _client.post<Json>(
    '/add_post_op_round',
    {'surgeryId': surgeryId, 'input': input},
  );
}

final surgeryApiProvider = Provider<SurgeryApi>(
  (ref) => SurgeryApi(ref.watch(apiClientProvider)),
);

final admissionSurgeriesProvider = FutureProvider.autoDispose
    .family<List<Json>, int>((ref, admissionId) {
      pollWhileVisible(ref, const Duration(seconds: 30));
      return ref.watch(surgeryApiProvider).admissionSurgeries(admissionId);
    });

final surgeryDetailProvider = FutureProvider.autoDispose.family<Json, int>((
  ref,
  surgeryId,
) {
  pollWhileVisible(ref, const Duration(seconds: 30));
  return ref.watch(surgeryApiProvider).surgery(surgeryId);
});

const surgeryStatusLabels = {
  'scheduled': 'Scheduled',
  'pre_op': 'Pre-op',
  'in_progress': 'In progress',
  'completed': 'Completed',
  'cancelled': 'Cancelled',
  'postponed': 'Postponed',
};

/// "Dr Ahmed" for "Ahmed"; "Dr. Ahmed" stays as it is.
String drName(Object? name) {
  final text = '${name ?? ''}'.trim();
  return RegExp(r'^dr\.?\s', caseSensitive: false).hasMatch(text)
      ? text
      : 'Dr $text';
}

const woundStatuses = {
  'clean': 'Clean',
  'oozing': 'Oozing',
  'infected': 'Infected',
  'dehisced': 'Dehisced',
};
