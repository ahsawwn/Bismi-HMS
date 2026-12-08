import 'dart:async';
import 'dart:math';

import '../../shared/api/api_client.dart';
import '../../shared/api/api_exception.dart';
import '../../shared/api/sse.dart';
import '../../shared/time.dart';
import 'chat_notifications.dart';
import 'notification_event.dart';

/// Older missed calls stay in the unread list instead of ringing late.
const missedCallRingWindow = Duration(minutes: 2);

/// 1s, 2s, 4s … 60s.
Duration backoffDelay(int failures) =>
    Duration(seconds: min(60, 1 << min(failures, 6)));

/// Holds `/api/events` open, reconnecting with backoff, until the session ends.
class EventListener {
  EventListener({
    required this.client,
    required this.token,
    required this.onEvent,
    required this.lastSeenId,
    required this.saveLastSeenId,
    this.onChat,
    this.wakeId,
    this.wait = Future<void>.delayed,
  });

  final ApiClient client;
  final String token;
  final Future<void> Function(NotificationEvent event) onEvent;
  final Future<void> Function(int id) saveLastSeenId;
  final Future<void> Function(Duration delay) wait;

  /// Chat messages: a quiet notification, never the ringer or catch-up.
  final Future<void> Function(ChatEvent event)? onChat;

  /// The call a push woke the phone for. It rings whatever the phone's clock
  /// says: the push itself expires after a minute.
  final int? wakeId;

  /// The highest row handled; null until the first connection.
  int? lastSeenId;

  /// Rows delivered by a catch-up whose push may still be in the stream.
  final _caughtUp = <int, String>{};
  bool _stopped = false;
  int _failures = 0;

  void stop() {
    _stopped = true;
    client.close();
  }

  /// Completes true when the server rejected the session, false on [stop].
  Future<bool> run() async {
    while (!_stopped) {
      try {
        await for (final event in client.events(token: token)) {
          if (_stopped) return false;
          await _handle(event);
          _failures = 0;
        }
      } on ApiException catch (error) {
        if (error.isSessionExpired) return !_stopped;
      } on Exception {
        // Offline or a dropped stream: retry below.
      }
      if (_stopped) return false;
      await wait(backoffDelay(_failures++));
    }
    return false;
  }

  Future<void> _handle(SseEvent event) async {
    if (event.name == 'ready' || event.name == 'resync') return _catchUp();
    if (ChatEvent.fromSse(event) case final chat?) return onChat?.call(chat);
    final notification = NotificationEvent.fromSse(event);
    if (notification == null) return;
    await _saw(notification.id);
    if (_caughtUp.remove(notification.id) == notification.body) return;
    await onEvent(notification);
  }

  /// Delivers what arrived while the phone was disconnected.
  Future<void> _catchUp() async {
    _caughtUp.clear();
    final rows = await client.get<List<dynamic>>(
      '/notifications',
      query: {'limit': 50},
    );
    final known = lastSeenId;
    await _saw(0);
    for (final row in rows.reversed) {
      final event = NotificationEvent.fromRow(row);
      if (event == null || (known != null && event.id <= known)) continue;
      await _saw(event.id);
      // The first connection only records where the list stands.
      final woken = event.id == wakeId;
      if ((known == null && !woken) || row['readAt'] != null) continue;
      if (event.rings && !woken && !_isRecent(row['createdAt'])) continue;
      _caughtUp[event.id] = event.body;
      await onEvent(event);
    }
  }

  bool _isRecent(Object? createdAt) {
    final at = createdAt is String ? parseServerTime(createdAt) : null;
    return at != null && DateTime.now().difference(at) < missedCallRingWindow;
  }

  Future<void> _saw(int id) async {
    if (id <= (lastSeenId ?? -1)) return;
    lastSeenId = id;
    await saveLastSeenId(id);
  }
}
