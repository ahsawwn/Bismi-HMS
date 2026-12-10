import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:url_launcher/url_launcher.dart';

import '../../app/providers.dart';
import '../../shared/api/api_client.dart';
import '../../shared/widgets/app_messages.dart';
import '../consult/consult_api.dart';
import '../consult/consult_draft.dart';

/// Referral (send-out) tests for the external lab (IDC). The lab never sees
/// prices: the amount only appears inside the WhatsApp text the server builds.
class ReferralApi {
  const ReferralApi(this._client);

  final ApiClient _client;

  /// `{id, name, cnic, phone}` rows; a query under 2 characters finds nothing.
  Future<List<Json>> search(String query) async =>
      (await _client.get<List<dynamic>>(
        '/search_referral_patients',
        query: {'query': query},
      )).cast<Json>();

  /// `{labOrderId, visitId, patientId, patientName, testNames, share}`.
  Future<Json> create(Json input) =>
      _client.post<Json>('/create_referral_order', {'input': input});

  /// `{enabled, reason, idcName, url, message}` for one referral order.
  Future<Json> share(int labOrderId) => _client.get<Json>(
    '/get_referral_share',
    query: {'labOrderId': labOrderId},
  );

  Future<void> markShared(int labOrderId) => _client.post<Object?>(
    '/mark_referral_shared',
    {'labOrderId': labOrderId},
  );
}

final referralApiProvider = Provider<ReferralApi>(
  (ref) => ReferralApi(ref.watch(apiClientProvider)),
);

/// Active tests marked "Lab only" in the catalogue (VITD, TSH, HBA1C…).
final referralTestsProvider = FutureProvider.autoDispose<List<Json>>((
  ref,
) async {
  final tests = await ref.watch(labTestsProvider.future);
  return [
    for (final test in tests)
      if (test['visibility'] == 'lab_only') test,
  ]..sort((a, b) => '${a['name']}'.compareTo('${b['name']}'));
});

/// Opens WhatsApp with the referral text, then records the share (audited
/// `referral.shared`). WhatsApp is only opened: staff tap Send there.
Future<void> shareWithIdc(ReferralApi api, int labOrderId, Json share) async {
  final url = share['url'] as String?;
  if (share['enabled'] != true || url == null) {
    showMessage('${share['reason'] ?? 'Sharing is not set up'}');
    return;
  }
  final opened = await launchUrl(
    Uri.parse(url),
    mode: LaunchMode.externalApplication,
  );
  if (!opened) {
    showMessage('Could not open WhatsApp on this phone.');
    return;
  }
  try {
    await api.markShared(labOrderId);
  } catch (error) {
    showFailure(error);
    return;
  }
  showMessage(
    'WhatsApp opened with referral details. Tap Send in WhatsApp to deliver.',
  );
}
