import 'dart:async';

import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../app/providers.dart';
import '../../shared/api/api_client.dart';
import '../../shared/models/lab_order.dart';
import '../queue/queue_api.dart' show pollInterval;

class LabApi {
  const LabApi(this._client);

  final ApiClient _client;

  Future<List<LabOrderSummary>> orders() async {
    final rows = await _client.get<List<dynamic>>('/list_lab_orders');
    return rows
        .cast<Map<String, dynamic>>()
        .map(LabOrderSummary.fromJson)
        .toList(growable: false);
  }
}

final labApiProvider = Provider<LabApi>(
  (ref) => LabApi(ref.watch(apiClientProvider)),
);

final labOrdersProvider = FutureProvider.autoDispose<List<LabOrderSummary>>((
  ref,
) {
  final timer = Timer(pollInterval, ref.invalidateSelf);
  ref.onDispose(timer.cancel);
  return ref.watch(labApiProvider).orders();
});
