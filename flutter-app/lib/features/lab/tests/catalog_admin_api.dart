import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../../app/providers.dart';
import '../../../shared/api/api_client.dart';
import '../../consult/consult_draft.dart';

/// Catalog management for lab logins: the same commands the desktop catalog
/// uses (`LAB_ROLES`). Prices never travel: the server hides them from lab
/// reads, sets 0 on create and keeps the stored price on update, so the phone
/// always sends `pricePaise: 0`. Only an admin prices tests and bundles.
class LabCatalogAdminApi {
  const LabCatalogAdminApi(this._client);

  final ApiClient _client;

  /// Every test, inactive ones too, with ranges and order/result counts.
  Future<List<Json>> tests() async =>
      (await _client.get<List<dynamic>>('/list_lab_tests')).cast<Json>();

  Future<List<Json>> profiles() async =>
      (await _client.get<List<dynamic>>('/list_lab_profiles')).cast<Json>();

  /// Creates when [id] is null. [input] omits the price (added here).
  Future<Json> saveTest(int? id, Json input) {
    final body = {...input, 'pricePaise': 0};
    return id == null
        ? _client.post<Json>('/create_lab_test', {'input': body})
        : _client.post<Json>('/update_lab_test', {'id': id, 'input': body});
  }

  Future<Json> saveProfile(int? id, Json input) {
    final body = {...input, 'pricePaise': 0};
    return id == null
        ? _client.post<Json>('/create_lab_profile', {'input': body})
        : _client.post<Json>('/update_lab_profile', {'id': id, 'input': body});
  }
}

final labCatalogAdminApiProvider = Provider<LabCatalogAdminApi>(
  (ref) => LabCatalogAdminApi(ref.watch(apiClientProvider)),
);

final allLabTestsProvider = FutureProvider.autoDispose<List<Json>>(
  (ref) => ref.watch(labCatalogAdminApiProvider).tests(),
);

final allLabProfilesProvider = FutureProvider.autoDispose<List<Json>>(
  (ref) => ref.watch(labCatalogAdminApiProvider).profiles(),
);

/// The edit form for a test, as the update command takes it.
Json testInput(Json test) => {
  for (final key in [
    'name',
    'code',
    'category',
    'sampleType',
    'unit',
    'referenceRange',
    'formula',
    'resultType',
    'ranges',
    'active',
  ])
    key: test[key],
};
