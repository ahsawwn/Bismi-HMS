import 'package:material_ui/material_ui.dart';

import '../../shared/theme/tokens.dart';
import 'chat_models.dart';

/// Compose bar above the keyboard and system navigation. A reply or edit
/// shows a banner with a close button.
class ChatComposer extends StatelessWidget {
  const ChatComposer({
    super.key,
    required this.controller,
    required this.focusNode,
    required this.sending,
    required this.onSend,
    required this.onCancel,
    this.replyTo,
    this.editing,
  });

  final TextEditingController controller;
  final FocusNode focusNode;
  final bool sending;
  final VoidCallback onSend;
  final VoidCallback onCancel;
  final ChatMessage? replyTo;
  final ChatMessage? editing;

  @override
  Widget build(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
    final banner = editing != null
        ? ('Editing message', editing!.body)
        : replyTo != null
        ? ('Replying to ${replyTo!.senderName}', replyTo!.body)
        : null;
    return DecoratedBox(
      decoration: BoxDecoration(
        color: scheme.surfaceContainer,
        border: Border(top: BorderSide(color: scheme.outline)),
      ),
      child: SafeArea(
        top: false,
        minimum: const EdgeInsets.fromLTRB(12, 8, 8, 8),
        child: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            if (banner != null)
              Container(
                margin: const EdgeInsets.only(bottom: AppSpace.sm),
                padding: const EdgeInsets.only(left: 8),
                decoration: BoxDecoration(
                  border: Border(
                    left: BorderSide(color: scheme.primary, width: 3),
                  ),
                ),
                child: Row(
                  children: [
                    Expanded(
                      child: Column(
                        crossAxisAlignment: CrossAxisAlignment.start,
                        children: [
                          Text(banner.$1, style: AppText.label),
                          Text(
                            banner.$2,
                            maxLines: 1,
                            overflow: TextOverflow.ellipsis,
                            style: AppText.caption,
                          ),
                        ],
                      ),
                    ),
                    IconButton(
                      tooltip: 'Cancel',
                      onPressed: onCancel,
                      icon: const Icon(Icons.close),
                    ),
                  ],
                ),
              ),
            Row(
              crossAxisAlignment: CrossAxisAlignment.end,
              children: [
                Expanded(
                  child: TextField(
                    controller: controller,
                    focusNode: focusNode,
                    minLines: 1,
                    maxLines: 5,
                    maxLength: 4000,
                    textCapitalization: TextCapitalization.sentences,
                    decoration: const InputDecoration(
                      hintText: 'Message',
                      counterText: '',
                      isDense: true,
                    ),
                  ),
                ),
                const SizedBox(width: AppSpace.xs),
                ListenableBuilder(
                  listenable: controller,
                  builder: (_, _) => IconButton.filled(
                    tooltip: editing != null ? 'Save' : 'Send',
                    onPressed: sending || controller.text.trim().isEmpty
                        ? null
                        : onSend,
                    icon: Icon(editing != null ? Icons.check : Icons.send),
                  ),
                ),
              ],
            ),
          ],
        ),
      ),
    );
  }
}
