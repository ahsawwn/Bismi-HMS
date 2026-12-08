import 'package:flutter/services.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/widgets/app_messages.dart';
import '../../shared/widgets/confirm.dart';
import 'chat_api.dart';
import 'chat_models.dart';
import 'chat_thread_controller.dart';

enum MessageAction { reply, copy, edit, delete }

/// Runs the long-press choice: Reply and Edit go back to the composer, Copy
/// and Delete (after a red confirm) happen here.
Future<void> onMessageLongPress(
  BuildContext context,
  WidgetRef ref,
  ChatMessage message,
  int? userId, {
  required void Function(ChatMessage) onReply,
  required void Function(ChatMessage) onEdit,
}) async {
  final action = await showMessageActions(context, message, userId);
  if (!context.mounted || action == null) return;
  switch (action) {
    case MessageAction.reply:
      onReply(message);
    case MessageAction.edit:
      onEdit(message);
    case MessageAction.copy:
      await Clipboard.setData(ClipboardData(text: message.body));
      showMessage('Copied');
    case MessageAction.delete:
      final yes = await confirm(
        context,
        title: 'Delete message?',
        message:
            'Everyone sees "Message deleted" instead. This cannot be undone.',
        action: 'Delete',
        destructive: true,
      );
      if (!yes) return;
      try {
        final deleted = await ref.read(chatApiProvider).delete(message.id);
        ref.read(chatThreadProvider(message.groupId).notifier).put(deleted);
      } catch (error) {
        showFailure(error);
      }
  }
}

/// Long-press sheet: Reply, Copy, Edit (own, <15 min), Delete (own, <1 min).
Future<MessageAction?> showMessageActions(
  BuildContext context,
  ChatMessage message,
  int? userId,
) {
  HapticFeedback.lightImpact();
  return showModalBottomSheet<MessageAction>(
    context: context,
    showDragHandle: true,
    builder: (context) => SafeArea(
      child: Column(
        mainAxisSize: MainAxisSize.min,
        children: [
          _item(context, MessageAction.reply, Icons.reply, 'Reply'),
          _item(context, MessageAction.copy, Icons.copy, 'Copy'),
          if (message.canEdit(userId))
            _item(context, MessageAction.edit, Icons.edit_outlined, 'Edit'),
          if (message.canDelete(userId))
            _item(
              context,
              MessageAction.delete,
              Icons.delete_outline,
              'Delete',
              color: Theme.of(context).colorScheme.error,
            ),
        ],
      ),
    ),
  );
}

Widget _item(
  BuildContext context,
  MessageAction action,
  IconData icon,
  String label, {
  Color? color,
}) => ListTile(
  leading: Icon(icon, color: color),
  title: Text(label, style: TextStyle(color: color)),
  onTap: () => Navigator.pop(context, action),
);
