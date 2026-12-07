import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../app/providers.dart';
import '../../shared/api/api_client.dart';
import '../consult/consult_draft.dart';

/// Gynec / OB endpoints, the same ones the desktop consult uses. The server
/// decides whether the workflow is on (doctor specialty) and scopes nurses to
/// their ward. Drug advice is advisory only. No money anywhere.
class GynecApi {
  const GynecApi(this._client);

  final ApiClient _client;

  Future<Json> context(int visitId) =>
      _client.get<Json>('/get_gynec_context', query: {'visitId': visitId});

  Future<Json> recordAnc(int pregnancyId, int visitId, Json input) =>
      _client.post<Json>('/record_anc_visit', {
        'pregnancyId': pregnancyId,
        'visitId': visitId,
        'input': input,
      });

  Future<Json> checkDrug(String name, int? weeks) => _client.get<Json>(
    '/check_drug_pregnancy_safety',
    query: {'drugName': name, 'pregnancyWeeks': ?weeks},
  );

  Future<Json> createUltrasound(Json input) =>
      _client.post<Json>('/create_ultrasound_report', {'input': input});

  Future<Json> updateUltrasound(int reportId, Json input) => _client.post<Json>(
    '/update_ultrasound_report',
    {'reportId': reportId, 'input': input},
  );

  Future<Json> signUltrasound(int reportId) =>
      _client.post<Json>('/sign_ultrasound_report', {'reportId': reportId});

  Future<Json?> admissionPregnancy(int admissionId) => _client.get<Json?>(
    '/get_admission_pregnancy',
    query: {'admissionId': admissionId},
  );
}

final gynecApiProvider = Provider<GynecApi>(
  (ref) => GynecApi(ref.watch(apiClientProvider)),
);

final gynecContextProvider = FutureProvider.autoDispose.family<Json, int>(
  (ref, visitId) => ref.watch(gynecApiProvider).context(visitId),
);

final admissionPregnancyProvider = FutureProvider.autoDispose
    .family<Json?, int>(
      (ref, admissionId) =>
          ref.watch(gynecApiProvider).admissionPregnancy(admissionId),
    );

/// Advice for one typed medicine name, waited 400 ms so typing does not send a
/// request per letter.
final drugSafetyProvider = FutureProvider.autoDispose
    .family<Json?, ({String name, int? weeks})>((ref, args) async {
      final name = args.name.trim();
      if (name.length < 3) return null;
      await Future<void>.delayed(const Duration(milliseconds: 400));
      if (!ref.mounted) return null;
      return ref.read(gynecApiProvider).checkDrug(name, args.weeks);
    });

/// "G2 P1 A0 L1 · 14w 2d · EDD 2026-06-08".
String pregnancyLine(Json p) {
  final g = p['gestation'] as Json?;
  final edd = p['eddByScan'] ?? p['eddDate'];
  return [
    p['obstetricCode'],
    if (g != null) '${g['weeks']}w ${g['days']}d',
    'EDD $edd',
  ].join(' · ');
}
