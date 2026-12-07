import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/models/app_notification.dart';
import '../../shared/theme/app_theme.dart';
import '../../shared/widgets/app_messages.dart';
import 'notification_center_api.dart';

/// Shown under an unread row while it is swiped.
class SwipeReadBackground extends StatelessWidget {
  const SwipeReadBackground(this.alignment, {super.key});

  final Alignment alignment;

  @override
  Widget build(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
    return Container(
      alignment: alignment,
      padding: const EdgeInsets.symmetric(horizontal: AppSpace.xl),
      decoration: BoxDecoration(
        color: scheme.secondaryContainer,
        borderRadius: BorderRadius.circular(radiusCard),
      ),
      child: Row(
        mainAxisSize: MainAxisSize.min,
        spacing: 6,
        children: [
          Icon(Icons.done_all, size: 20, color: scheme.primary),
          Text(
            'Mark read',
            style: AppText.label.copyWith(color: scheme.primary),
          ),
        ],
      ),
    );
  }
}

/// Marks [row] read and refreshes the list and the badges.
Future<void> markNotificationRead(
  BuildContext context,
  WidgetRef ref,
  AppNotification row,
) async {
  if (!row.unread) return;
  try {
    await ref.read(notificationCenterApiProvider).markRead(row.id);
  } catch (error) {
    showFailure(error);
  }
  if (!context.mounted) return;
  ref.invalidate(notificationListProvider);
  ref.invalidate(unreadCountProvider);
}
