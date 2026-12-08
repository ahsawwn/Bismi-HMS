import 'package:material_ui/material_ui.dart';

import '../../shared/theme/tokens.dart';
import 'chat_models.dart';
import 'message_bubble.dart';

/// The thread, newest at the bottom (`reverse: true`, so an older page added
/// at the top keeps the reader's place). Every row is built so a quoted
/// message can be scrolled to by its key.
class ThreadList extends StatelessWidget {
  const ThreadList({
    super.key,
    required this.controller,
    required this.rows,
    required this.keys,
    required this.userId,
    required this.highlight,
    required this.loadingOlder,
    required this.onActions,
    required this.onJump,
  });

  final ScrollController controller;
  final List<ThreadRow> rows;
  final Map<int, GlobalKey> keys;
  final int? userId;
  final int? highlight;
  final bool loadingOlder;
  final void Function(ChatMessage message) onActions;
  final void Function(int messageId) onJump;

  @override
  Widget build(BuildContext context) => SingleChildScrollView(
    controller: controller,
    reverse: true,
    padding: const EdgeInsets.fromLTRB(12, 8, 12, 12),
    child: Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        if (loadingOlder)
          const Padding(
            padding: EdgeInsets.all(AppSpace.sm),
            child: Center(child: CircularProgressIndicator(strokeWidth: 2)),
          ),
        for (final row in rows) ...[
          if (row.day != null)
            Padding(
              padding: const EdgeInsets.symmetric(vertical: AppSpace.md),
              child: Center(child: Text(row.day!, style: AppText.caption)),
            ),
          MessageBubble(
            key: keys.putIfAbsent(row.message.id, GlobalKey.new),
            row: row,
            mine: row.message.senderId == userId,
            highlighted: highlight == row.message.id,
            onLongPress: row.message.isDeleted
                ? null
                : () => onActions(row.message),
            onQuoteTap: () => onJump(row.message.replyToId!),
          ),
        ],
      ],
    ),
  );
}

/// Scrolls to a message, loading older pages (up to 10) until it is built.
Future<bool> scrollToMessage(
  Map<int, GlobalKey> keys,
  int messageId,
  Future<bool> Function() loadOlder,
) async {
  for (var attempt = 0; attempt <= 10; attempt++) {
    final target = keys[messageId]?.currentContext;
    if (target != null && target.mounted) {
      await Scrollable.ensureVisible(
        target,
        alignment: 0.5,
        duration: AppMotion.sheet,
      );
      return true;
    }
    if (!await loadOlder()) return false;
    await WidgetsBinding.instance.endOfFrame;
  }
  return false;
}
