import 'dart:ui';

import 'package:flutter_local_notifications/flutter_local_notifications.dart';

import 'notification_event.dart';

const callsChannelId = 'bismi_calls';
const callsChannelName = 'Incoming Staff Calls';
const generalChannelId = 'bismi_general';
const generalChannelName = 'Bismi Updates';
const serviceChannelId = 'bismi_service';

/// Outside the range of server row ids, which number the general notifications.
const serviceNotificationId = 2147483001;
const signedOutNotificationId = 2147483002;

final _plugin = FlutterLocalNotificationsPlugin();

/// Runs in both the UI and the service isolate; only the UI passes [onTap].
Future<void> setUpNotificationChannels({
  DidReceiveNotificationResponseCallback? onTap,
}) async {
  await _plugin.initialize(
    settings: const InitializationSettings(
      android: AndroidInitializationSettings('ic_notification'),
    ),
    onDidReceiveNotificationResponse: onTap,
  );
  final android = _plugin
      .resolvePlatformSpecificImplementation<
        AndroidFlutterLocalNotificationsPlugin
      >();
  // flutter_callkit_incoming posts the call itself on its own channel (the id
  // is hard-coded) under the same display name.
  await android?.createNotificationChannel(
    const AndroidNotificationChannel(
      callsChannelId,
      callsChannelName,
      importance: Importance.high,
      playSound: false,
      enableVibration: true,
      enableLights: true,
      ledColor: Color(0xFFFF0000),
    ),
  );
  await android?.createNotificationChannel(
    const AndroidNotificationChannel(
      generalChannelId,
      generalChannelName,
      importance: Importance.defaultImportance,
    ),
  );
  await android?.createNotificationChannel(
    const AndroidNotificationChannel(
      serviceChannelId,
      'Listening for calls',
      importance: Importance.low,
    ),
  );
}

/// Everything except `staff_call_urgent`, which rings. Tapping it opens the app.
Future<void> showGeneralNotification(NotificationEvent event) =>
    _show(event.id, event.title, event.body);

Future<void> showSignedOutNotification() => _show(
  signedOutNotificationId,
  'Signed out',
  'Open the app and sign in to keep receiving staff calls.',
);

Future<void> clearSignedOutNotification() =>
    _plugin.cancel(id: signedOutNotificationId);

Future<void> _show(int id, String title, String body) => _plugin.show(
  id: id,
  title: title,
  body: body,
  notificationDetails: NotificationDetails(
    android: AndroidNotificationDetails(
      generalChannelId,
      generalChannelName,
      styleInformation: BigTextStyleInformation(body),
    ),
  ),
);
