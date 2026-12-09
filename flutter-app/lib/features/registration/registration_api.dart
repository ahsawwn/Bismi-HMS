import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../app/providers.dart';
import '../../shared/api/api_client.dart';
import '../consult/consult_draft.dart';

/// Reception's phone registration: the desktop's own commands, nothing new.
/// Every call needs the server — there is no offline path.
class RegistrationApi {
  const RegistrationApi(this._client);

  final ApiClient _client;

  /// Who already owns a CNIC or phone (POST keeps them out of the URL).
  Future<Json> checkIdentity({String? cnic, String? phone}) => _client.post(
    '/check_patient_identity',
    {'cnic': cnic, 'phone': phone, 'excludeId': null},
  );

  Future<Json> createPatient(Map<String, Object?> input) =>
      _client.post('/create_patient', {'input': input});

  Future<List<Json>> onDutyDoctors() async =>
      (await _client.get<List<dynamic>>('/list_on_duty_doctors')).cast<Json>();

  /// The signed-in user's shift context, or null with none open.
  Future<Json?> currentShift() => _client.get<Json?>('/get_current_shift');

  /// Visit + token (+ doctor fee charge) in one server transaction.
  Future<Json> createVisit({
    required int patientId,
    required int doctorId,
    String? notes,
    String? relation,
    bool allowSecondVisit = false,
  }) => _client.post('/create_reception_visit', {
    'input': {
      'patientId': patientId,
      'doctorId': doctorId,
      'notes': (notes == null || notes.trim().isEmpty) ? null : notes.trim(),
      'patientRelation': relation,
      'allowSecondVisit': allowSecondVisit,
    },
  });
}

final registrationApiProvider = Provider<RegistrationApi>(
  (ref) => RegistrationApi(ref.watch(apiClientProvider)),
);

final onDutyDoctorsProvider = FutureProvider.autoDispose<List<Json>>(
  (ref) => ref.watch(registrationApiProvider).onDutyDoctors(),
);

final myShiftProvider = FutureProvider.autoDispose<Json?>(
  (ref) => ref.watch(registrationApiProvider).currentShift(),
);

/// Why this user cannot create a visit right now, or null when they can.
/// The server joins the visit to the desk user's own running shift.
String? shiftBlocker(Json? shift) {
  if (shift == null || shift['own'] != true) {
    return 'Open a shift on desktop first.';
  }
  return switch (shift['state']) {
    'active' => null,
    'paused' => 'Your shift is paused. Resume it on the desktop first.',
    _ => 'Your shift needs attention on the desktop before visits can be made.',
  };
}
