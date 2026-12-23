import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../app/providers.dart';
import '../../shared/api/api_client.dart';
import '../../shared/api/polling.dart';
import '../../shared/models/lab_order.dart';

/// SSE announces new orders; results and cancellations are only polled.
const labPollInterval = Duration(seconds: 10);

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

  Future<LabOrder> order(int id) async {
    final json = await _client.get<Map<String, dynamic>>(
      '/get_lab_order',
      query: {'id': id},
    );
    return LabOrder.fromJson(json);
  }

  /// Test codes by test id; orders do not carry them.
  Future<Map<int, String>> testCodes() async {
    final rows = await _client.get<List<dynamic>>('/list_lab_tests');
    return {
      for (final row in rows)
        if (row case {'id': int id, 'code': String code} when code.isNotEmpty)
          id: code,
    };
  }

  /// [notes] replaces what is stored, so callers pass the current notes along.
  /// For a calculated test, pass [manualOverride] true with a [manualReason]
  /// of at least 10 characters to type a value over the auto-computed one.
  Future<LabItem> recordResult(
    int itemId,
    String value,
    String? notes, {
    bool manualOverride = false,
    String? manualReason,
  }) async {
    final text = value.trim();
    final json = await _client.post<Map<String, dynamic>>(
      '/record_lab_result',
      {
        'id': itemId,
        'input': {
          'resultValue': text.isEmpty ? null : text,
          'resultNotes': notes,
          'manualOverride': manualOverride,
          'manualReason': manualReason,
        },
      },
    );
    return LabItem.fromJson(json);
  }

  /// Reverts a manually overridden item back to the formula engine's control.
  Future<LabItem> clearOverride(int itemId) async {
    final json = await _client.post<Map<String, dynamic>>(
      '/clear_lab_result_override',
      {'id': itemId},
    );
    return LabItem.fromJson(json);
  }

  Future<void> refuse(int itemId, String reason) =>
      _client.post<Object?>('/refuse_lab_item', {
        'id': itemId,
        'input': {'reason': reason},
      });

  Future<void> complete(int orderId) =>
      _client.post<Object?>('/set_lab_order_status', {
        'id': orderId,
        'input': {'status': 'completed'},
      });

  /// Queues the report for reception, who print it.
  Future<void> sendReport(LabOrder order) =>
      _client.post<Object?>('/request_print', {
        'input': {
          'visitId': order.visitId,
          'labOrderId': order.id,
          'kind': 'lab_report',
        },
      });
}

final labApiProvider = Provider<LabApi>(
  (ref) => LabApi(ref.watch(apiClientProvider)),
);

final labOrdersProvider = FutureProvider.autoDispose<List<LabOrderSummary>>((
  ref,
) {
  pollWhileVisible(ref, labPollInterval);
  return ref.watch(labApiProvider).orders();
});

final labTestCodesProvider = FutureProvider.autoDispose<Map<int, String>>(
  (ref) => ref.watch(labApiProvider).testCodes(),
);
