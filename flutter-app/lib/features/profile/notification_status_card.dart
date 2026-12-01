import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../notifications/alert_permissions.dart';
import '../notifications/staff_alerts.dart';

class NotificationStatusCard extends ConsumerWidget {
  const NotificationStatusCard({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final allowed = ref.watch(alertPermissionsProvider).value?.notifications;
    return Card(
      child: Column(
        children: [
          ListTile(
            leading: const Icon(Icons.notifications_outlined),
            title: const Text('Notifications'),
            subtitle: Text(switch (allowed) {
              null => 'Checking…',
              true => 'Allowed',
              false => 'Not allowed — staff calls will not reach you',
            }),
          ),
          if (allowed == false)
            Padding(
              padding: const EdgeInsets.fromLTRB(16, 0, 16, 16),
              child: FilledButton(
                onPressed: ref.read(staffAlertsProvider).openSettings,
                child: const Text('Enable notifications'),
              ),
            ),
        ],
      ),
    );
  }
}
