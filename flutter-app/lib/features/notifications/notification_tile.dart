import 'dart:async';

import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/models/app_notification.dart';
import '../../shared/time.dart';
import '../../shared/widgets/app_messages.dart';
import 'notification_center_api.dart';
import 'notification_event.dart' show staffCallKind;

IconData notificationIcon(String kind) => switch (kind) {
  staffCallKind => Icons.phone_in_talk_outlined,
  _ when kind.startsWith('roster') => Icons.calendar_month_outlined,
  _ when kind.startsWith('shift') => Icons.schedule,
  _ => Icons.notifications_outlined,
};

class NotificationTile extends ConsumerWidget {
  const NotificationTile(this.row, {super.key});

  final AppNotification row;

  /// A staff call names the caller's token, and token numbers restart for each
  /// doctor, so it cannot tell which patient is meant. Its text is shown
  /// instead of guessing a visit.
  Future<void> _open(BuildContext context, WidgetRef ref) async {
    if (row.kind == staffCallKind) {
      unawaited(
        showDialog<void>(
          context: context,
          builder: (context) => AlertDialog(
            title: Text(row.title),
            content: Text('${row.body}\n\n${dateClockText(row.scheduledFor)}'),
            actions: [
              TextButton(
                onPressed: () => Navigator.pop(context),
                child: const Text('Close'),
              ),
            ],
          ),
        ),
      );
    }
    if (!row.unread) return;
    final api = ref.read(notificationCenterApiProvider);
    try {
      await api.markRead(row.id);
    } catch (error) {
      showFailure(error);
    }
    if (!context.mounted) return;
    ref.invalidate(notificationListProvider);
    ref.invalidate(unreadCountProvider);
  }

  @override
  Widget build(BuildContext context, WidgetRef ref) => Card(
    child: ListTile(
      leading: Icon(notificationIcon(row.kind)),
      title: Text(
        row.title,
        style: row.unread ? const TextStyle(fontWeight: FontWeight.w600) : null,
      ),
      subtitle: Text('${row.body}\n${dateClockText(row.scheduledFor)}'),
      trailing: row.unread
          ? Icon(
              Icons.circle,
              size: 10,
              color: Theme.of(context).colorScheme.primary,
              semanticLabel: 'Unread',
            )
          : null,
      onTap: () => _open(context, ref),
    ),
  );
}
