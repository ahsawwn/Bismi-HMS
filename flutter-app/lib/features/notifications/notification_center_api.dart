import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../app/providers.dart';
import '../../shared/api/api_client.dart';
import '../../shared/api/polling.dart';
import '../../shared/models/app_notification.dart';

const notificationPageSize = 100;

/// SSE tells of new rows; this picks up the ones read elsewhere, for example
/// by answering a call.
const unreadPollInterval = Duration(seconds: 15);

class NotificationCenterApi {
  const NotificationCenterApi(this._client);

  final ApiClient _client;

  /// Newest first.
  Future<List<AppNotification>> list({int? beforeId}) async {
    final rows = await _client.get<List<dynamic>>(
      '/notifications',
      query: {'limit': notificationPageSize, 'beforeId': ?beforeId},
    );
    return rows
        .cast<Map<String, dynamic>>()
        .map(AppNotification.fromJson)
        .toList(growable: false);
  }

  Future<int> unreadCount() => _client.get<int>('/notifications/unread-count');

  Future<void> markRead(int id) =>
      _client.post<Object?>('/notifications/$id/read');

  /// The server marks one row at a time.
  Future<void> markAllRead() async {
    int? beforeId;
    while (true) {
      final page = await list(beforeId: beforeId);
      for (final row in page) {
        if (row.unread) await markRead(row.id);
      }
      if (page.length < notificationPageSize) return;
      beforeId = page.last.id;
      if (await unreadCount() == 0) return;
    }
  }
}

final notificationCenterApiProvider = Provider<NotificationCenterApi>(
  (ref) => NotificationCenterApi(ref.watch(apiClientProvider)),
);

final notificationListProvider =
    FutureProvider.autoDispose<List<AppNotification>>(
      (ref) => ref.watch(notificationCenterApiProvider).list(),
    );

final unreadCountProvider = FutureProvider.autoDispose<int>((ref) {
  pollWhileVisible(ref, unreadPollInterval);
  return ref.watch(notificationCenterApiProvider).unreadCount();
});

/// For the bell and the navigation badge.
final unreadBadgeProvider = Provider.autoDispose<int>(
  (ref) => ref.watch(unreadCountProvider).value ?? 0,
);
