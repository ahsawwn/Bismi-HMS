import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../app/providers.dart';
import '../../shared/api/api_client.dart';
import '../../shared/api/polling.dart';
import '../consult/consult_draft.dart';

/// Read-only boards for admin and reception. Nothing here writes.
class TodayApi {
  const TodayApi(this._client);

  final ApiClient _client;

  Future<Json> summary() => _client.get<Json>('/get_admin_today_summary');

  /// Visits whose follow-up is [date] (`YYYY-MM-DD`); null = today.
  Future<List<Json>> appointments([String? date]) async =>
      (await _client.get<List<dynamic>>(
        '/get_appointments_for_date',
        query: {'date': ?date},
      )).cast<Json>();
}

final todayApiProvider = Provider<TodayApi>(
  (ref) => TodayApi(ref.watch(apiClientProvider)),
);

final todaySummaryProvider = FutureProvider.autoDispose<Json>((ref) {
  pollWhileVisible(ref, const Duration(seconds: 30));
  return ref.watch(todayApiProvider).summary();
});

final appointmentsTodayProvider = FutureProvider.autoDispose<List<Json>>((ref) {
  pollWhileVisible(ref, const Duration(seconds: 60));
  return ref.watch(todayApiProvider).appointments();
});
