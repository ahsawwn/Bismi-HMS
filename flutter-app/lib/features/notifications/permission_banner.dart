import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import 'alert_permissions.dart';
import 'staff_alerts.dart';

/// Stays on screen while the phone would hide or shrink a staff call, and asks
/// once for the battery exemption.
class PermissionBanner extends ConsumerStatefulWidget {
  const PermissionBanner({super.key});

  @override
  ConsumerState<PermissionBanner> createState() => _PermissionBannerState();
}

class _PermissionBannerState extends ConsumerState<PermissionBanner> {
  late final AppLifecycleListener _lifecycle;

  @override
  void initState() {
    super.initState();
    _lifecycle = AppLifecycleListener(
      onResume: () => ref.invalidate(alertPermissionsProvider),
    );
    WidgetsBinding.instance.addPostFrameCallback((_) => _ask());
  }

  @override
  void dispose() {
    _lifecycle.dispose();
    super.dispose();
  }

  Future<void> _ask() async {
    // One system dialog at a time.
    await ref.read(notificationRequestProvider.future);
    if (!mounted) return;
    ref.invalidate(alertPermissionsProvider);
    if (!await takeBatteryQuestion(ref) || !mounted) return;
    final agreed = await showDialog<bool>(
      context: context,
      builder: (context) => AlertDialog(
        title: const Text('Keep staff calls working'),
        content: const Text(
          'Background calls need to be exempt from battery optimization.',
        ),
        actions: [
          TextButton(
            onPressed: () => Navigator.pop(context, false),
            child: const Text('Not now'),
          ),
          FilledButton(
            onPressed: () => Navigator.pop(context, true),
            child: const Text('Continue'),
          ),
        ],
      ),
    );
    if (!mounted || agreed != true) return;
    await ref.read(staffAlertsProvider).requestBatteryExemption();
  }

  @override
  Widget build(BuildContext context) {
    final permissions = ref.watch(alertPermissionsProvider).value;
    if (permissions == null) return const SizedBox.shrink();
    final alerts = ref.read(staffAlertsProvider);
    if (!permissions.notifications) {
      return _banner(
        'Enable notifications in Settings to receive calls and updates',
        alerts.openSettings,
      );
    }
    if (!permissions.fullScreen) {
      return _banner(
        'Allow full-screen notifications so calls show over the lock screen',
        alerts.requestFullScreen,
      );
    }
    if (!permissions.overlay) {
      return _banner(
        'Allow display over other apps so calls fill the screen while the '
        'phone is in use',
        alerts.requestOverlay,
      );
    }
    return const SizedBox.shrink();
  }

  Widget _banner(String message, VoidCallback onOpen) => MaterialBanner(
    content: Text(message),
    leading: const Icon(Icons.notifications_off_outlined),
    actions: [
      TextButton(onPressed: onOpen, child: const Text('Open settings')),
    ],
  );
}
