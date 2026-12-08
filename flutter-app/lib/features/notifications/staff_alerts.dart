import 'package:flutter_background_service/flutter_background_service.dart';
import 'package:flutter_callkit_incoming/flutter_callkit_incoming.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:permission_handler/permission_handler.dart' as permissions;
import 'package:permission_handler/permission_handler.dart' show Permission;

import 'chat_notifications.dart';
import 'listener_service.dart';
import 'notification_channels.dart';
import 'push_wake.dart';

/// The UI's handle on notifications. Tests replace it.
abstract interface class StaffAlerts {
  Future<void> startListening();
  Future<void> stopListening();
  Future<bool> notificationsAllowed();
  Future<void> requestNotifications();
  Future<bool> fullScreenAllowed();
  Future<void> requestFullScreen();
  Future<bool> overlayAllowed();
  Future<void> requestOverlay();
  Future<bool> batteryExempt();
  Future<void> requestBatteryExemption();
  Future<void> openSettings();

  /// This phone's push address; null when push is off.
  Future<String?> deviceToken();
  Stream<String> get deviceTokenChanges;

  /// A staff call was acknowledged while the UI is alive.
  Stream<void> get acknowledged;
}

class AndroidStaffAlerts implements StaffAlerts {
  final _service = FlutterBackgroundService();

  /// Before `runApp`: the service refuses to start without its channel.
  static Future<void> setUp() async {
    await setUpNotificationChannels(onTap: onNotificationTapped);
    await readChatLaunch();
    await PushWake.setUp();
    await FlutterBackgroundService().configure(
      iosConfiguration: IosConfiguration(autoStart: false),
      androidConfiguration: AndroidConfiguration(
        onStart: listenerServiceMain,
        isForegroundMode: true,
        autoStart: false,
        autoStartOnBoot: true,
        notificationChannelId: serviceChannelId,
        foregroundServiceNotificationId: serviceNotificationId,
        initialNotificationTitle: 'Bismi Hospital — listening',
        initialNotificationContent: 'Ready for staff calls',
        foregroundServiceTypes: [AndroidForegroundType.specialUse],
      ),
    );
  }

  @override
  Future<void> startListening() async {
    await clearSignedOutNotification();
    if (await _service.isRunning()) {
      _service.invoke(reloadCommand);
    } else {
      await _service.startService();
    }
  }

  @override
  Future<void> stopListening() async => _service.invoke(stopCommand);

  @override
  Future<bool> notificationsAllowed() => Permission.notification.isGranted;

  @override
  Future<void> requestNotifications() => Permission.notification.request();

  @override
  Future<bool> fullScreenAllowed() =>
      FlutterCallkitIncoming.canUseFullScreenIntent();

  @override
  Future<void> requestFullScreen() =>
      FlutterCallkitIncoming.requestFullIntentPermission();

  @override
  Future<bool> overlayAllowed() => Permission.systemAlertWindow.isGranted;

  @override
  Future<void> requestOverlay() => Permission.systemAlertWindow.request();

  @override
  Future<bool> batteryExempt() =>
      Permission.ignoreBatteryOptimizations.isGranted;

  @override
  Future<void> requestBatteryExemption() =>
      Permission.ignoreBatteryOptimizations.request();

  @override
  Future<void> openSettings() => permissions.openAppSettings();

  @override
  Future<String?> deviceToken() => PushWake.deviceToken();

  @override
  Stream<String> get deviceTokenChanges => PushWake.deviceTokenChanges;

  @override
  Stream<void> get acknowledged => _service.on(acknowledgedEvent);
}

final staffAlertsProvider = Provider<StaffAlerts>(
  (ref) => AndroidStaffAlerts(),
);
