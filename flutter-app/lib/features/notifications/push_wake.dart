import 'dart:async';
import 'dart:ui';

import 'package:firebase_core/firebase_core.dart';
import 'package:firebase_messaging/firebase_messaging.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_background_service/flutter_background_service.dart';
import 'package:shared_preferences/shared_preferences.dart';

import 'listener_service.dart';

/// A high-priority push unfreezes the app where the system has frozen it. It
/// carries only a notification id: the listener gets the call over the LAN.
class PushWake {
  static bool _available = false;

  /// Leaves push off when the APK was built without `google-services.json`.
  static Future<void> setUp() async {
    try {
      await Firebase.initializeApp();
    } catch (error) {
      // Must never keep the app from starting.
      debugPrint('push: off ($error)');
      return;
    }
    _available = true;
    FirebaseMessaging.onBackgroundMessage(onPushWake);
    FirebaseMessaging.onMessage.listen(onPushWake);
  }

  /// Null when push is off or Google cannot be reached. The deprecated token is
  /// deliberate: its replacement is an installation id, and the server sends to
  /// FCM's `token` field.
  static Future<String?> deviceToken() async {
    if (!_available) return null;
    try {
      // ignore: deprecated_member_use
      return await FirebaseMessaging.instance.getToken();
    } on Exception catch (error) {
      debugPrint('push: no token ($error)');
      return null;
    }
  }

  static Stream<String> get deviceTokenChanges => _available
      // ignore: deprecated_member_use
      ? FirebaseMessaging.instance.onTokenRefresh
      : const Stream.empty();
}

/// Runs in Firebase's own isolate when the app is not on screen.
@pragma('vm:entry-point')
Future<void> onPushWake(RemoteMessage message) async {
  final id = int.tryParse('${message.data['notificationId']}');
  if (id == null) return;
  WidgetsFlutterBinding.ensureInitialized();
  DartPluginRegistrant.ensureInitialized();
  final prefs = await SharedPreferences.getInstance();
  await prefs.setInt(wakeIdKey, id);
  final service = FlutterBackgroundService();
  if (await service.isRunning()) {
    service.invoke(reloadCommand);
  } else {
    await service.startService();
  }
}
