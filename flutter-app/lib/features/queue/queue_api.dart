import 'dart:async';

import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../app/providers.dart';
import '../../shared/api/api_client.dart';
import '../../shared/models/visit_token.dart';
import '../../shared/time.dart';
import '../auth/auth_controller.dart';
import '../auth/auth_state.dart';

const pollInterval = Duration(seconds: 20);

/// The server broadcasts no token events, so the queue polls as well.
const queuePollInterval = Duration(seconds: 10);

class QueueApi {
  const QueueApi(this._client);

  final ApiClient _client;

  /// Tokens are issued on the open shift's date, which stays on yesterday
  /// after midnight until the shift closes. With no shift open, today.
  Future<String> businessDate() async {
    final shift = await _client.get<Map<String, dynamic>?>(
      '/get_current_shift',
    );
    return shift?['businessDate'] as String? ?? isoDate(DateTime.now());
  }

  /// The server lists every doctor but fills in only this doctor's tokens.
  Future<QueueGroup?> doctorQueue(int doctorId) async {
    final groups = await _client.get<List<dynamic>>(
      '/get_queue_for_date',
      query: {'business_date': await businessDate()},
    );
    return groups
        .cast<Map<String, dynamic>>()
        .map(QueueGroup.fromJson)
        .where((group) => group.doctorId == doctorId)
        .firstOrNull;
  }

  /// The next waiting token, or the current one again while a patient is in
  /// consultation. Null when nobody is waiting.
  Future<VisitToken?> callNext(int doctorId) async {
    final json = await _client.post<Map<String, dynamic>?>('/call_next_token', {
      'doctor_id': doctorId,
      'business_date': await businessDate(),
    });
    return json == null ? null : VisitToken.fromJson(json);
  }

  Future<void> markDone(int tokenId) =>
      _client.post<Object?>('/mark_token_done', {'id': tokenId});
}

final queueApiProvider = Provider<QueueApi>(
  (ref) => QueueApi(ref.watch(apiClientProvider)),
);

/// Null when the login has no doctor profile, or that doctor is inactive.
final doctorQueueProvider = FutureProvider.autoDispose<QueueGroup?>((ref) {
  final doctorId = ref.watch(
    authProvider.select((auth) => auth is SignedIn ? auth.user.doctorId : null),
  );
  final api = ref.watch(queueApiProvider);
  if (doctorId == null) return null;
  final timer = Timer(queuePollInterval, ref.invalidateSelf);
  ref.onDispose(timer.cancel);
  return api.doctorQueue(doctorId);
});
