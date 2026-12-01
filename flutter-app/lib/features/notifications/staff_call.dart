import 'dart:async';

import 'package:flutter_callkit_incoming/entities/entities.dart';
import 'package:flutter_callkit_incoming/flutter_callkit_incoming.dart';
import 'package:permission_handler/permission_handler.dart';
import 'package:vibration/vibration.dart';

import 'notification_channels.dart' show callsChannelName;
import 'notification_event.dart';

const ringDuration = Duration(seconds: 30);
const _idPrefix = 'staff-call-';

String staffCallId(int notificationId) => '$_idPrefix$notificationId';

int? notificationIdOf(String callId) => callId.startsWith(_idPrefix)
    ? int.tryParse(callId.substring(_idPrefix.length))
    : null;

/// Rings and shows the full-screen call. Lives in the service isolate, which
/// outlives the UI.
class StaffCallRinger {
  StaffCallRinger({required this.onAcknowledged});

  final Future<void> Function(int notificationId) onAcknowledged;

  final _ringing = <String, Timer>{};
  StreamSubscription<CallEvent?>? _events;

  void listen() {
    _events = FlutterCallkitIncoming.onEvent.listen((event) {
      switch (event) {
        case CallEventActionCallAccept(:final callKitParams):
          unawaited(_accepted(callKitParams.id));
        // Declined and timed-out calls stay unread on the server.
        case CallEventActionCallDecline(:final callKitParams):
          _stopped(callKitParams.id);
        case CallEventActionCallEnded(:final callKitParams):
          _stopped(callKitParams.id);
        case CallEventActionCallTimeout(:final id):
          _stopped(id);
        default:
          break;
      }
    });
  }

  Future<void> ring(NotificationEvent event) async {
    final id = staffCallId(event.id);
    if (_ringing.containsKey(id)) return;
    // A backstop in case the system never reports the timeout.
    _ringing[id] = Timer(
      ringDuration + const Duration(seconds: 2),
      () => unawaited(_end(id)),
    );
    await FlutterCallkitIncoming.showCallkitIncoming(staffCallParams(event));
    // While the phone is in use Android shrinks the call to a heads-up. With
    // "display over other apps" the same call may also open full screen; this
    // second request only opens the screen, the first one does the ringing.
    if (await Permission.systemAlertWindow.isGranted) {
      await FlutterCallkitIncoming.showCallkitIncoming(
        staffCallParams(event, openScreen: true),
      );
    }
    // callkit stays still when the phone is on silent; this vibrates as an
    // alarm, which silent mode lets through.
    if (_ringing.containsKey(id)) {
      await Vibration.vibrate(pattern: const [0, 1000, 1000], repeat: 0);
    }
  }

  Future<void> dispose() async {
    for (final id in _ringing.keys.toList()) {
      await _end(id);
    }
    await _events?.cancel();
  }

  Future<void> _accepted(String id) async {
    // Not a voice call: end it at once so no "ongoing call" is left behind.
    await _end(id);
    final notificationId = notificationIdOf(id);
    if (notificationId != null) await onAcknowledged(notificationId);
  }

  Future<void> _end(String id) async {
    _stopped(id);
    await FlutterCallkitIncoming.endCall(id);
  }

  void _stopped(String id) {
    _ringing.remove(id)?.cancel();
    if (_ringing.isEmpty) unawaited(Vibration.cancel());
  }
}

/// With [openScreen] the plugin only opens the call screen: it neither rings
/// nor posts a notification, so it is never used alone.
CallKitParams staffCallParams(
  NotificationEvent event, {
  bool openScreen = false,
}) => CallKitParams(
  id: staffCallId(event.id),
  nameCaller: event.callerName,
  appName: 'Bismi Complex Hospital',
  handle: event.body,
  type: 0,
  duration: ringDuration.inMilliseconds,
  extra: {'notification_id': event.id},
  missedCallNotification: const NotificationParams(showNotification: false),
  callingNotification: const NotificationParams(showNotification: false),
  android: AndroidParams(
    ringtonePath: 'staff_call',
    isCustomNotification: true,
    // The plugin's only logo is its own "Callkit" placeholder.
    isShowLogo: false,
    isShowFullLockedScreen: true,
    isImportant: true,
    isShowCallID: true,
    isFullScreen: openScreen,
    incomingCallNotificationChannelName: callsChannelName,
    textAccept: 'Acknowledge',
    textDecline: 'Dismiss',
  ),
);
