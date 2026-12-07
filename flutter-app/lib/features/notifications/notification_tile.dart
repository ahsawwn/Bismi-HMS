import 'dart:async';

import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/models/app_notification.dart';
import '../../shared/time.dart';
import '../../shared/widgets/app_messages.dart';
import 'notification_center_api.dart';
import 'notification_event.dart' show staffCallKind, staffCallUrgentKind;

IconData notificationIcon(String kind) => switch (kind) {
  staffCallKind => Icons.phone_in_talk_outlined,
  staffCallUrgentKind => Icons.emergency_outlined,
  _ when kind.startsWith('roster') => Icons.calendar_month_outlined,
  _ when kind.startsWith('shift') => Icons.schedule,
  _ when kind.startsWith('lab_') => Icons.science_outlined,
  'surgery_completed' => Icons.healing_outlined,
  _ when kind.startsWith('print_request_') => Icons.print_outlined,
  _ => Icons.notifications_outlined,
};

/// The page a lab hand-off is about; null when there is none.
String? notificationRoute(AppNotification row) => switch (row) {
  AppNotification(
    kind: 'lab_order_new',
    payload: {'lab_order_id': final int id},
  ) =>
    '/lab/order/$id',
  AppNotification(kind: 'print_request_pending') => '/lab/print-approvals',
  AppNotification(
    kind: 'surgery_completed',
    payload: {'admissionId': final int id},
  ) =>
    '/nurse/admission/$id',
  _ => null,
};

class NotificationTile extends ConsumerWidget {
  const NotificationTile(this.row, {super.key});

  final AppNotification row;

  /// A staff call names the caller's token, and token numbers restart for each
  /// doctor, so it cannot tell which patient is meant. Its text is shown
  /// instead of guessing a visit.
  Future<void> _open(BuildContext context, WidgetRef ref) async {
    if (row.kind == staffCallKind || row.kind == staffCallUrgentKind) {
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
    if (notificationRoute(row) case final route?) {
      // An order opens above the tabs, so Back returns here; approvals is a tab.
      route.startsWith('/lab/order/') || route.startsWith('/nurse/admission/')
          ? unawaited(context.push(route))
          : context.go(route);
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
