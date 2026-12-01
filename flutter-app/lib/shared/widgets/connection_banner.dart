import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../features/connect/change_server_button.dart';
import '../../features/attendance/attendance_api.dart';
import '../../features/lab/lab_api.dart';
import '../../features/notifications/notification_center_api.dart';
import '../../features/queue/queue_api.dart';
import '../api/connection_status.dart';

/// Shown while the last call could not reach the server.
class ConnectionBanner extends ConsumerWidget {
  const ConnectionBanner({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    if (ref.watch(connectionStatusProvider) != ConnectionStatus.offline) {
      return const SizedBox.shrink();
    }
    return MaterialBanner(
      content: const Text("Can't reach the hospital server."),
      leading: const Icon(Icons.cloud_off_outlined),
      actions: [
        TextButton(
          onPressed: () {
            ref.invalidate(doctorQueueProvider);
            ref.invalidate(labOrdersProvider);
            ref.invalidate(myAttendanceProvider);
            ref.invalidate(notificationListProvider);
          },
          child: const Text('Retry'),
        ),
        const ChangeServerButton(),
      ],
    );
  }
}

/// The dot in the top bar.
class ConnectionDot extends ConsumerWidget {
  const ConnectionDot({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final scheme = Theme.of(context).colorScheme;
    final (color, label) = switch (ref.watch(connectionStatusProvider)) {
      ConnectionStatus.online => (scheme.primary, 'Connected'),
      ConnectionStatus.offline => (scheme.error, 'Server unreachable'),
      ConnectionStatus.unknown => (scheme.onSurfaceVariant, 'Connecting'),
    };
    return Tooltip(
      message: label,
      child: Icon(Icons.circle, size: 12, color: color, semanticLabel: label),
    );
  }
}
