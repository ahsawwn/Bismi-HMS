import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../app/providers.dart';
import '../../shared/api/api_client.dart';
import '../consult/consult_draft.dart';

/// The `create_lab_intake` body. The lab never handles money: the server makes
/// a walk-in lab visit (no doctor, no token) and sends it to reception's
/// billing inbox, where the desk collects and prints the 80mm receipt.
Json intakeInput({
  required Map<String, Object?> patient,
  required Set<int> tests,
  required Set<int> profiles,
  int? existingPatientId,
  bool allowSharedPhone = false,
  String? notes,
}) => {
  'patient': {...patient}..remove('allowSharedPhone'),
  'existingPatientId': existingPatientId,
  'allowSharedPhone': allowSharedPhone,
  'testIds': tests.toList()..sort(),
  'profileIds': profiles.toList()..sort(),
  'notes': (notes == null || notes.trim().isEmpty) ? null : notes.trim(),
};

class LabWalkinApi {
  const LabWalkinApi(this._client);

  final ApiClient _client;

  /// `{patientId, visitId, labOrderId, handoffId, reportingTime, reportingAt}`.
  Future<Json> createIntake(Json input) =>
      _client.post('/create_lab_intake', {'input': input});
}

final labWalkinApiProvider = Provider<LabWalkinApi>(
  (ref) => LabWalkinApi(ref.watch(apiClientProvider)),
);
