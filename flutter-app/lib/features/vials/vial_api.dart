import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../app/providers.dart';
import '../../shared/api/api_client.dart';
import '../consult/consult_draft.dart';

/// Sample tubes and the external (referral) lab dispatch. The lab phone never
/// receives money: dispatch cost fields come back null for the lab role.
class VialApi {
  const VialApi(this._client);

  final ApiClient _client;

  Future<List<Json>> orderVials(int labOrderId) async =>
      (await _client.get<List<dynamic>>(
        '/list_order_vials',
        query: {'labOrderId': labOrderId},
      )).cast<Json>();

  Future<Json> reject(int id, String reason) =>
      _client.post<Json>('/reject_vial', {'id': id, 'reason': reason});

  Future<List<Json>> awaiting() async =>
      (await _client.get<List<dynamic>>('/list_vials_awaiting_dispatch'))
          .cast<Json>();

  Future<List<Json>> dispatches() async =>
      (await _client.get<List<dynamic>>('/list_external_dispatches'))
          .cast<Json>();

  Future<Json> send(List<int> vialIds, String? notes) =>
      _client.post<Json>('/create_external_dispatch', {
        'input': {'visitVialIds': vialIds, 'notes': notes},
      });

  Future<Json> received(int id) =>
      _client.post<Json>('/mark_dispatch_received', {'id': id});

  Future<Json> cancel(int id) =>
      _client.post<Json>('/cancel_external_dispatch', {'id': id});
}

final vialApiProvider = Provider<VialApi>(
  (ref) => VialApi(ref.watch(apiClientProvider)),
);

final orderVialsProvider = FutureProvider.autoDispose.family<List<Json>, int>(
  (ref, orderId) => ref.watch(vialApiProvider).orderVials(orderId),
);

final awaitingVialsProvider = FutureProvider.autoDispose<List<Json>>(
  (ref) => ref.watch(vialApiProvider).awaiting(),
);

final dispatchesProvider = FutureProvider.autoDispose<List<Json>>(
  (ref) => ref.watch(vialApiProvider).dispatches(),
);

const vialStatusLabels = {
  'collected': 'Collected',
  'dispatched_external': 'Sent out',
  'received_lab': 'At lab',
  'rejected': 'Rejected',
};

/// UTC `YYYY-MM-DD HH:MM:SS` → local "11 Dec, 3:05 PM".
String vialStamp(Object? value) {
  final parsed = DateTime.tryParse('${value ?? ''}'.replaceFirst(' ', 'T'));
  if (parsed == null) return '—';
  final local = DateTime.utc(
    parsed.year, parsed.month, parsed.day, parsed.hour, parsed.minute,
  ).toLocal();
  const months = ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec'];
  final hour = local.hour % 12 == 0 ? 12 : local.hour % 12;
  final minute = local.minute.toString().padLeft(2, '0');
  return '${local.day} ${months[local.month - 1]}, $hour:$minute ${local.hour < 12 ? 'AM' : 'PM'}';
}
