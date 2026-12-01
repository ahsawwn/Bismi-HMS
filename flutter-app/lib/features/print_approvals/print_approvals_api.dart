import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../app/providers.dart';
import '../../shared/api/api_client.dart';
import '../../shared/api/polling.dart';
import '../../shared/models/print_request.dart';

/// Reception is waiting on these; SSE announces new ones and this catches the
/// ones answered elsewhere.
const printPollInterval = Duration(seconds: 5);

class PrintApprovalsApi {
  const PrintApprovalsApi(this._client);

  final ApiClient _client;

  /// Oldest first.
  Future<List<PrintRequest>> pending() async {
    final rows = await _client.get<List<dynamic>>(
      '/list_pending_print_requests',
    );
    return rows
        .cast<Map<String, dynamic>>()
        .map(PrintRequest.fromJson)
        .toList(growable: false);
  }

  Future<void> approve(int id) =>
      _client.post<Object?>('/approve_print_request', {'id': id});

  Future<void> reject(int id, String reason) =>
      _client.post<Object?>('/reject_print_request', {
        'id': id,
        'input': {'reason': reason},
      });
}

final printApprovalsApiProvider = Provider<PrintApprovalsApi>(
  (ref) => PrintApprovalsApi(ref.watch(apiClientProvider)),
);

final pendingPrintsProvider = FutureProvider.autoDispose<List<PrintRequest>>((
  ref,
) {
  pollWhileVisible(ref, printPollInterval);
  return ref.watch(printApprovalsApiProvider).pending();
});

/// For the navigation badge.
final pendingPrintCountProvider = Provider.autoDispose<int>(
  (ref) => ref.watch(pendingPrintsProvider).value?.length ?? 0,
);
