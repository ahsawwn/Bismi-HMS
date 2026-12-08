import 'dart:async';
import 'dart:ui';

import 'package:flutter/widgets.dart';
import 'package:flutter_background_service/flutter_background_service.dart';
import 'package:shared_preferences/shared_preferences.dart';

import '../../shared/api/api_client.dart';
import '../../shared/api/session_holder.dart';
import '../../shared/api/session_store.dart';
import '../connect/server_url.dart';
import 'chat_notifications.dart';
import 'event_listener.dart';
import 'notification_channels.dart';
import 'notification_event.dart';
import 'staff_call.dart';

const stopCommand = 'stop';
const reloadCommand = 'reload';
const acknowledgedEvent = 'acknowledged';

/// The notification a push asked for, read on the next reload.
const wakeIdKey = 'notifications.wake_id';

/// Set when a call is accepted, so a UI that starts afterwards can say so.
const lastAcknowledgedKey = 'notifications.last_acknowledged';

String _lastSeenKey(String serverUrl, int userId) =>
    'notifications.last_seen.$serverUrl.$userId';

/// The foreground service's isolate. It keeps running with the UI closed and
/// is restarted by the plugin after a reboot.
@pragma('vm:entry-point')
Future<void> listenerServiceMain(ServiceInstance service) async {
  WidgetsFlutterBinding.ensureInitialized();
  DartPluginRegistrant.ensureInitialized();

  final listener = _ListenerService(service);
  service.on(stopCommand).listen((_) => unawaited(listener.stop()));
  service.on(reloadCommand).listen((_) => unawaited(listener.reload()));
  service.on(chatFocusCommand).listen(listener.focusChat);
  await setUpNotificationChannels();
  await listener.start();
}

class _ListenerService {
  _ListenerService(this._service);

  final ServiceInstance _service;
  late final _ringer = StaffCallRinger(onAcknowledged: _acknowledge);

  EventListener? _listener;
  ApiClient? _client;
  int _generation = 0;
  bool _stopping = false;

  /// The chat thread on screen; its messages need no notification.
  int? _focusedChat;

  void focusChat(Map<String, dynamic>? data) =>
      _focusedChat = data?['groupId'] as int?;

  Future<void> start() async {
    _ringer.listen();
    await reload();
  }

  Future<void> stop() async {
    if (_stopping) return;
    _stopping = true;
    _listener?.stop();
    await _ringer.dispose();
    await _service.stopSelf();
  }

  /// Reads the session and server again and reopens the stream.
  Future<void> reload() async {
    final generation = ++_generation;
    _listener?.stop();
    final prefs = await SharedPreferences.getInstance();
    await prefs.reload();
    final serverUrl = prefs.getString(serverUrlKey);
    StoredSession? session;
    try {
      session = await SecureSessionStore().read();
    } on Exception {
      // Unreadable storage: the app itself asks staff to sign in again.
    }
    if (generation != _generation || _stopping) return;
    if (session == null || serverUrl == null) return stop();

    final wakeId = prefs.getInt(wakeIdKey);
    if (wakeId != null) await prefs.remove(wakeIdKey);
    if (generation != _generation || _stopping) return;

    final client = ApiClient(
      baseUrl: serverUrl,
      session: SessionHolder()..token = session.token,
      onReachable: (_) {},
    );
    final seenKey = _lastSeenKey(serverUrl, session.user.id);
    final listener = EventListener(
      client: client,
      token: session.token,
      onEvent: _deliver,
      lastSeenId: prefs.getInt(seenKey),
      saveLastSeenId: (id) => prefs.setInt(seenKey, id),
      onChat: _deliverChat,
      wakeId: wakeId,
    );
    _client = client;
    _listener = listener;
    unawaited(_run(listener));
  }

  Future<void> _run(EventListener listener) async {
    final expired = await listener.run();
    if (!expired || listener != _listener || _stopping) return;
    await showSignedOutNotification();
    await stop();
  }

  Future<void> _deliver(NotificationEvent event) async {
    try {
      event.rings
          ? await _ringer.ring(event)
          : await showGeneralNotification(event);
    } on Exception catch (error) {
      // One bad notification must not end the stream.
      debugPrint('notification ${event.id} failed: $error');
    }
  }

  Future<void> _deliverChat(ChatEvent event) async {
    if (event.groupId == _focusedChat) return;
    try {
      await showChatNotification(event);
    } on Exception catch (error) {
      debugPrint('chat notification ${event.groupId} failed: $error');
    }
  }

  Future<void> _acknowledge(int notificationId) async {
    final prefs = await SharedPreferences.getInstance();
    await prefs.setInt(
      lastAcknowledgedKey,
      DateTime.now().millisecondsSinceEpoch,
    );
    _service.invoke(acknowledgedEvent);
    for (var attempt = 0; attempt < 5; attempt++) {
      try {
        await _client?.post<Object?>('/notifications/$notificationId/read');
        return;
      } on Exception catch (error) {
        debugPrint('mark read $notificationId failed: $error');
        await Future<void>.delayed(backoffDelay(attempt));
      }
    }
  }
}
