import 'dart:async';

import 'package:flutter/services.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/models/app_notification.dart';
import '../../shared/theme/app_theme.dart';
import '../../shared/time.dart';
import '../../shared/widgets/app_card.dart';
import 'notification_kinds.dart';
import 'notification_swipe.dart';

export 'notification_kinds.dart';
import '../auth/auth_controller.dart';
import '../auth/auth_state.dart';
import 'notification_event.dart'
    show staffCallKind, staffCallUrgentKind, taskUrgentKind;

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
    // Task notifications open this role's Tasks tab (/doctor/tasks, /cleaner/tasks…).
    final auth = ref.read(authProvider);
    if (row.kind.startsWith('task_') && auth is SignedIn) {
      context.go('/${auth.user.role.name}/tasks');
    } else if (notificationRoute(row) case final route?) {
      // Orders and records open above the tabs, so Back returns here; approvals is a tab.
      route.startsWith('/lab/order/') ||
              route.startsWith('/nurse/admission/') ||
              route.startsWith('/doctor/patient/')
          ? unawaited(context.push(route))
          : context.go(route);
    }
    await markNotificationRead(context, ref, row);
  }

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final scheme = Theme.of(context).colorScheme;
    final urgent =
        row.kind == staffCallUrgentKind || row.kind == taskUrgentKind;
    final tile = AppCard(
      onTap: () => _open(context, ref),
      semanticLabel: row.unread ? 'Unread: ${row.title}' : row.title,
      padding: const EdgeInsets.fromLTRB(
        AppSpace.lg,
        AppSpace.md,
        AppSpace.md,
        AppSpace.md,
      ),
      child: Row(
        crossAxisAlignment: CrossAxisAlignment.start,
        spacing: AppSpace.md,
        children: [
          CircleAvatar(
            radius: 20,
            backgroundColor: urgent
                ? scheme.error.withValues(alpha: 0.12)
                : scheme.surfaceContainerHighest,
            child: Icon(
              notificationIcon(row.kind),
              size: 20,
              color: urgent ? scheme.error : scheme.onSurfaceVariant,
            ),
          ),
          Expanded(
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              spacing: 2,
              children: [
                Text(
                  row.title,
                  style: AppText.rowTitle.copyWith(
                    fontWeight: row.unread ? FontWeight.w600 : FontWeight.w500,
                  ),
                ),
                Text(
                  row.body,
                  style: AppText.rowSubtitle.copyWith(
                    color: scheme.onSurfaceVariant,
                  ),
                ),
              ],
            ),
          ),
          Column(
            crossAxisAlignment: CrossAxisAlignment.end,
            spacing: 6,
            children: [
              Text(
                dateClockText(row.scheduledFor),
                style: AppText.caption.copyWith(
                  color: scheme.onSurfaceVariant,
                  fontFeatures: AppText.tabular,
                ),
              ),
              if (row.unread)
                Icon(
                  Icons.circle,
                  size: 10,
                  color: scheme.primary,
                  semanticLabel: 'Unread',
                ),
            ],
          ),
        ],
      ),
    );
    if (!row.unread) return tile;
    // Swiping marks it read without opening anything; the row stays.
    return Dismissible(
      key: ValueKey('swipe-${row.id}'),
      confirmDismiss: (_) async {
        unawaited(HapticFeedback.selectionClick());
        await markNotificationRead(context, ref, row);
        return false;
      },
      background: const SwipeReadBackground(Alignment.centerLeft),
      secondaryBackground: const SwipeReadBackground(Alignment.centerRight),
      child: tile,
    );
  }
}
