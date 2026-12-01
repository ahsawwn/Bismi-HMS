import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../app/providers.dart';
import 'staff_alerts.dart';

const _batteryAskedKey = 'notifications.battery_asked';

typedef AlertPermissions = ({
  bool notifications,
  bool fullScreen,
  bool overlay,
});

/// Asks for POST_NOTIFICATIONS once per launch. Android itself stops showing
/// the dialog after the second refusal; the banner takes over from there.
final notificationRequestProvider = FutureProvider<void>((ref) async {
  final alerts = ref.watch(staffAlertsProvider);
  if (!await alerts.notificationsAllowed()) await alerts.requestNotifications();
});

/// What the phone currently lets a staff call do; re-read on every resume.
final alertPermissionsProvider = FutureProvider<AlertPermissions>((ref) async {
  final alerts = ref.watch(staffAlertsProvider);
  return (
    notifications: await alerts.notificationsAllowed(),
    fullScreen: await alerts.fullScreenAllowed(),
    overlay: await alerts.overlayAllowed(),
  );
});

/// True once per install.
Future<bool> takeBatteryQuestion(WidgetRef ref) async {
  final prefs = ref.read(sharedPreferencesProvider);
  if (prefs.getBool(_batteryAskedKey) ?? false) return false;
  if (await ref.read(staffAlertsProvider).batteryExempt()) return false;
  await prefs.setBool(_batteryAskedKey, true);
  return true;
}
