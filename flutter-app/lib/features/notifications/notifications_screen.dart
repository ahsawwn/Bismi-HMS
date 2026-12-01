import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/models/app_notification.dart';
import '../../shared/widgets/app_messages.dart';
import '../../shared/widgets/async_list.dart';
import 'notification_center_api.dart';
import 'notification_tile.dart';

class NotificationsScreen extends ConsumerStatefulWidget {
  const NotificationsScreen({super.key});

  @override
  ConsumerState<NotificationsScreen> createState() =>
      _NotificationsScreenState();
}

class _NotificationsScreenState extends ConsumerState<NotificationsScreen> {
  bool _busy = false;

  Future<void> _markAll() async {
    setState(() => _busy = true);
    try {
      await ref.read(notificationCenterApiProvider).markAllRead();
    } catch (error) {
      showFailure(error);
    }
    if (!mounted) return;
    ref.invalidate(notificationListProvider);
    ref.invalidate(unreadCountProvider);
    setState(() => _busy = false);
  }

  @override
  Widget build(BuildContext context) {
    // A row read elsewhere (an answered call) only changes the count.
    ref.listen(unreadBadgeProvider, (_, _) {
      ref.invalidate(notificationListProvider);
    });
    final unread = ref.watch(unreadBadgeProvider);
    return Column(
      children: [
        Padding(
          padding: const EdgeInsets.fromLTRB(16, 4, 8, 0),
          child: Row(
            children: [
              Expanded(
                child: Text(unread == 0 ? 'All read' : '$unread unread'),
              ),
              TextButton(
                onPressed: _busy || unread == 0 ? null : _markAll,
                child: const Text('Mark all as read'),
              ),
            ],
          ),
        ),
        Expanded(
          child: AsyncList<List<AppNotification>>(
            value: ref.watch(notificationListProvider),
            onRefresh: () {
              ref.invalidate(unreadCountProvider);
              return ref.refresh(notificationListProvider.future);
            },
            empty: (_) => 'No notifications yet.',
            items: (rows) => [
              for (final row in rows)
                NotificationTile(row, key: ValueKey(row.id)),
            ],
          ),
        ),
      ],
    );
  }
}
