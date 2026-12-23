import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../app/providers.dart';
import '../../shared/api/api_client.dart';
import '../consult/consult_draft.dart';

/// The doctor's or nurse's own "Home Visit" screen (also admin), tapped
/// from their task. No money: a home visit charge is desk-only.
class HomeVisitApi {
  const HomeVisitApi(this._client);

  final ApiClient _client;

  Future<Json> get(int visitId) =>
      _client.get<Json>('/get_home_visit', query: {'visitId': visitId});
}

final homeVisitApiProvider = Provider<HomeVisitApi>(
  (ref) => HomeVisitApi(ref.watch(apiClientProvider)),
);

final homeVisitProvider = FutureProvider.autoDispose.family<Json, int>(
  (ref, visitId) => ref.watch(homeVisitApiProvider).get(visitId),
);
