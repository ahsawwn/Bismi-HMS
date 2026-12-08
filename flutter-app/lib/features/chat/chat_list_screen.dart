import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/theme/tokens.dart';
import '../../shared/time.dart';
import '../../shared/widgets/app_card.dart';
import '../../shared/widgets/async_list.dart';
import 'chat_api.dart';
import 'chat_models.dart';

/// The Chat tab: my groups, most recent first, with unread counts. Tapping
/// opens `/{role}/chat/{groupId}` full screen.
class ChatListScreen extends ConsumerWidget {
  const ChatListScreen({super.key, required this.role});

  final String role;

  @override
  Widget build(BuildContext context, WidgetRef ref) =>
      AsyncList<List<ChatGroup>>(
        value: ref.watch(chatGroupsProvider),
        onRefresh: () => ref.refresh(chatGroupsProvider.future),
        emptyIcon: Icons.forum_outlined,
        empty: (_) => 'No chat groups yet.',
        items: (groups) => [
          for (final group in groups)
            _GroupTile(
              group,
              key: ValueKey(group.id),
              onTap: () =>
                  context.push('/$role/chat/${group.id}', extra: group.name),
            ),
        ],
      );
}

class _GroupTile extends StatelessWidget {
  const _GroupTile(this.group, {super.key, required this.onTap});

  final ChatGroup group;
  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
    final unread = group.unreadCount > 0;
    final preview = group.lastMessagePreview == null
        ? '${group.memberCount} members · no messages yet'
        : '${group.lastSenderName ?? ''}: ${group.lastMessagePreview}';
    return AppCard(
      onTap: onTap,
      semanticLabel: '${group.name}, ${group.unreadCount} unread',
      child: Row(
        children: [
          CircleAvatar(
            backgroundColor: scheme.primaryContainer,
            foregroundColor: scheme.onPrimaryContainer,
            child: const Icon(Icons.groups_outlined),
          ),
          const SizedBox(width: AppSpace.md),
          Expanded(
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Row(
                  children: [
                    Expanded(
                      child: Text(
                        group.name,
                        overflow: TextOverflow.ellipsis,
                        style: AppText.rowTitle.copyWith(
                          fontWeight: unread
                              ? FontWeight.w700
                              : FontWeight.w600,
                        ),
                      ),
                    ),
                    if (group.lastMessageAt != null)
                      Text(
                        dateClockText(group.lastMessageAt!),
                        style: AppText.caption.copyWith(
                          fontFeatures: AppText.tabular,
                        ),
                      ),
                  ],
                ),
                const SizedBox(height: 2),
                Row(
                  children: [
                    Expanded(
                      child: Text(
                        preview,
                        maxLines: 1,
                        overflow: TextOverflow.ellipsis,
                        style: AppText.rowSubtitle.copyWith(
                          color: unread
                              ? scheme.onSurface
                              : scheme.onSurfaceVariant,
                        ),
                      ),
                    ),
                    if (unread) CountPill(group.unreadCount),
                  ],
                ),
              ],
            ),
          ),
        ],
      ),
    );
  }
}
