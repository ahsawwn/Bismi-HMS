import 'package:material_ui/material_ui.dart';

import '../../shared/theme/tokens.dart';
import '../../shared/time.dart';
import 'chat_models.dart';

/// One message: own messages right-aligned in the primary container, others
/// left with the sender's name on the first of a run. Long-press for actions.
class MessageBubble extends StatelessWidget {
  const MessageBubble({
    super.key,
    required this.row,
    required this.mine,
    required this.highlighted,
    required this.onLongPress,
    required this.onQuoteTap,
  });

  final ThreadRow row;
  final bool mine;
  final bool highlighted;
  final VoidCallback? onLongPress;
  final VoidCallback onQuoteTap;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final scheme = theme.colorScheme;
    final message = row.message;
    final background = highlighted
        ? scheme.tertiaryContainer
        : mine
        ? scheme.primaryContainer
        : scheme.surfaceContainerHigh;
    final foreground = mine ? scheme.onPrimaryContainer : scheme.onSurface;
    final muted = foreground.withValues(alpha: 0.7);

    return Padding(
      padding: EdgeInsets.only(
        top: row.showHeader ? AppSpace.md : 2,
        left: mine ? 48 : 0,
        right: mine ? 0 : 48,
      ),
      child: Column(
        crossAxisAlignment: mine
            ? CrossAxisAlignment.end
            : CrossAxisAlignment.start,
        children: [
          if (row.showHeader && !mine)
            Padding(
              padding: const EdgeInsets.only(left: 4, bottom: 2),
              child: Text(message.senderName, style: AppText.label),
            ),
          GestureDetector(
            onLongPress: onLongPress,
            child: AnimatedContainer(
              duration: AppMotion.page,
              padding: const EdgeInsets.fromLTRB(12, 8, 12, 6),
              decoration: BoxDecoration(
                color: background,
                borderRadius: BorderRadius.circular(12),
              ),
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                mainAxisSize: MainAxisSize.min,
                children: [
                  if (message.replyToId != null)
                    _Quote(message: message, color: muted, onTap: onQuoteTap),
                  Text(
                    message.isDeleted ? 'Message deleted' : message.body,
                    style: AppText.body.copyWith(
                      color: message.isDeleted ? muted : foreground,
                      fontStyle: message.isDeleted ? FontStyle.italic : null,
                    ),
                  ),
                  const SizedBox(height: 2),
                  Text(
                    [
                      clockText(message.createdAt),
                      if (message.editedAt != null && !message.isDeleted)
                        'edited',
                    ].join(' · '),
                    style: AppText.caption.copyWith(
                      color: muted,
                      fontFeatures: AppText.tabular,
                    ),
                  ),
                ],
              ),
            ),
          ),
        ],
      ),
    );
  }
}

class _Quote extends StatelessWidget {
  const _Quote({
    required this.message,
    required this.color,
    required this.onTap,
  });

  final ChatMessage message;
  final Color color;
  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
    return GestureDetector(
      onTap: onTap,
      child: Container(
        margin: const EdgeInsets.only(bottom: 4),
        padding: const EdgeInsets.fromLTRB(8, 4, 8, 4),
        decoration: BoxDecoration(
          color: scheme.surface.withValues(alpha: 0.5),
          border: Border(left: BorderSide(color: scheme.primary, width: 3)),
          borderRadius: BorderRadius.circular(6),
        ),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Text(message.replyToSenderName ?? '', style: AppText.label),
            Text(
              message.replyToDeleted
                  ? 'Message deleted'
                  : message.replyToBody ?? '',
              maxLines: 2,
              overflow: TextOverflow.ellipsis,
              style: AppText.caption.copyWith(color: color),
            ),
          ],
        ),
      ),
    );
  }
}
