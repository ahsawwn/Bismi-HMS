import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../app/providers.dart';
import '../../shared/api/api_client.dart';
import '../../shared/api/polling.dart';
import '../consult/consult_draft.dart';
import 'vitals_rules.dart';

/// The ward nurse's endpoints. The server scopes every call to the nurse's
/// assigned ward and never returns a price.
class WardApi {
  const WardApi(this._client);

  final ApiClient _client;

  Future<List<Json>> wards() => _list('/list_nurse_wards', const {});

  Future<List<Json>> beds(int wardId) =>
      _list('/list_ward_beds', {'wardId': wardId});

  Future<List<Json>> admissions(int wardId) =>
      _list('/list_ward_admissions', {'wardId': wardId});

  Future<Json> admission(int admissionId) => _client.get<Json>(
    '/get_admission_detail',
    query: {'admissionId': admissionId},
  );

  /// Newest first, across the whole stay.
  Future<List<Json>> vitals(int admissionId) =>
      _list('/list_vitals', {'admissionId': admissionId, 'limit': 20});

  Future<Json> recordVitals(int admissionId, Json vitals) => _client.post<Json>(
    '/record_vitals',
    {'admissionId': admissionId, 'vitals': vitals},
  );

  Future<Json> orders(int admissionId) => _client.get<Json>(
    '/get_admission_orders',
    query: {'admissionId': admissionId},
  );

  /// `running` (from ordered) or `completed` (from running).
  Future<Json> setIvStatus(int ivOrderId, String status) => _client.post<Json>(
    '/update_iv_status',
    {'ivOrderId': ivOrderId, 'status': status},
  );

  /// Oldest first; append-only.
  Future<List<Json>> notes(int admissionId) =>
      _list('/list_admission_notes', {'admissionId': admissionId});

  Future<Json> addNote(int admissionId, String note) => _client.post<Json>(
    '/add_admission_note',
    {'admissionId': admissionId, 'note': note},
  );

  /// Urgent: the doctor's phone rings full screen.
  Future<void> callDoctor(int doctorUserId, String message, int? visitId) =>
      _client.post<Object?>('/call_staff', {
        'input': {
          'targetUserId': doctorUserId,
          'message': message,
          'visitId': visitId,
          'urgent': true,
        },
      });

  Future<List<Json>> _list(String path, Map<String, Object?> query) async =>
      (await _client.get<List<dynamic>>(path, query: query)).cast<Json>();
}

final wardApiProvider = Provider<WardApi>(
  (ref) => WardApi(ref.watch(apiClientProvider)),
);

const _wardPoll = Duration(seconds: 30);

/// Nurses get their one assigned ward; admins every active ward.
final nurseWardsProvider = FutureProvider.autoDispose<List<Json>>(
  (ref) => ref.watch(wardApiProvider).wards(),
);

/// The ward picked on the Beds tab; null means the first (assigned) ward.
class SelectedWard extends Notifier<int?> {
  @override
  int? build() => null;

  void pick(int wardId) => state = wardId;
}

final selectedWardProvider = NotifierProvider<SelectedWard, int?>(
  SelectedWard.new,
);

/// The ward the Beds and Patients tabs show.
final currentWardIdProvider = Provider.autoDispose<int?>((ref) {
  final wards = ref.watch(nurseWardsProvider).value ?? const <Json>[];
  final picked = ref.watch(selectedWardProvider);
  if (wards.any((ward) => ward['id'] == picked)) return picked;
  return wards.isEmpty ? null : wards.first['id'] as int;
});

final wardBedsProvider = FutureProvider.autoDispose.family<List<Json>, int>((
  ref,
  wardId,
) {
  pollWhileVisible(ref, _wardPoll);
  return ref.watch(wardApiProvider).beds(wardId);
});

final wardAdmissionsProvider = FutureProvider.autoDispose
    .family<List<Json>, int>((ref, wardId) {
      pollWhileVisible(ref, _wardPoll);
      return ref.watch(wardApiProvider).admissions(wardId);
    });

final admissionDetailProvider = FutureProvider.autoDispose.family<Json, int>(
  (ref, admissionId) => ref.watch(wardApiProvider).admission(admissionId),
);

final admissionVitalsProvider = FutureProvider.autoDispose
    .family<List<Json>, int>(
      (ref, admissionId) => ref.watch(wardApiProvider).vitals(admissionId),
    );

final admissionOrdersProvider = FutureProvider.autoDispose.family<Json, int>((
  ref,
  admissionId,
) {
  pollWhileVisible(ref, _wardPoll);
  return ref.watch(wardApiProvider).orders(admissionId);
});

final admissionNotesProvider = FutureProvider.autoDispose
    .family<List<Json>, int>(
      (ref, admissionId) => ref.watch(wardApiProvider).notes(admissionId),
    );

/// After a write on one admission: its own lists and the ward overviews.
void refreshAdmission(WidgetRef ref, int admissionId) {
  ref
    ..invalidate(admissionDetailProvider(admissionId))
    ..invalidate(admissionVitalsProvider(admissionId))
    ..invalidate(wardBedsProvider)
    ..invalidate(wardAdmissionsProvider);
}

/// Patients in the current ward whose vitals are overdue (over 4 h or never):
/// the badge on the nurse's Patients tab.
final needsVitalsCountProvider = Provider.autoDispose<int>((ref) {
  final wardId = ref.watch(currentWardIdProvider);
  if (wardId == null) return 0;
  final rows =
      ref.watch(wardAdmissionsProvider(wardId)).value ?? const <Json>[];
  return rows
      .where(
        (row) => vitalsDue(row['lastVitalsAt'] as String?) == VitalsDue.overdue,
      )
      .length;
});
