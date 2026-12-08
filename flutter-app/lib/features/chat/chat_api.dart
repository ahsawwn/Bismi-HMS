import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../app/providers.dart';
import '../../shared/api/api_client.dart';
import '../../shared/api/polling.dart';
import 'chat_models.dart';

typedef _Json = Map<String, dynamic>;

/// Group chat over the LAN. Membership, sender and the edit (15 min) and
/// delete (1 min) windows are checked by the server.
class ChatApi {
  const ChatApi(this._client);

  final ApiClient _client;

  Future<List<ChatGroup>> groups() async {
    final rows = await _client.get<List<dynamic>>('/list_chat_groups');
    return [for (final row in rows) ChatGroup.fromJson(row as _Json)];
  }

  /// Oldest first; `hasMore` = older messages exist before the first.
  Future<({List<ChatMessage> messages, bool hasMore})> messages(
    int groupId, {
    int? beforeId,
  }) async {
    final page = await _client.get<_Json>(
      '/list_chat_messages',
      query: {'groupId': groupId, 'beforeId': ?beforeId, 'limit': 50},
    );
    return (
      messages: [
        for (final row in page['messages'] as List<dynamic>)
          ChatMessage.fromJson(row as _Json),
      ],
      hasMore: page['hasMore'] as bool? ?? false,
    );
  }

  Future<ChatMessage> send(int groupId, String body, int? replyToId) async =>
      ChatMessage.fromJson(
        await _client.post<_Json>('/send_chat_message', {
          'groupId': groupId,
          'body': body,
          'replyToId': replyToId,
        }),
      );

  Future<ChatMessage> edit(int messageId, String body) async =>
      ChatMessage.fromJson(
        await _client.post<_Json>('/edit_chat_message', {
          'messageId': messageId,
          'body': body,
        }),
      );

  Future<ChatMessage> delete(int messageId) async => ChatMessage.fromJson(
    await _client.post<_Json>('/delete_chat_message', {'messageId': messageId}),
  );

  Future<void> markRead(int groupId, int messageId) => _client.post<Object?>(
    '/mark_chat_read',
    {'groupId': groupId, 'messageId': messageId},
  );
}

final chatApiProvider = Provider<ChatApi>(
  (ref) => ChatApi(ref.watch(apiClientProvider)),
);

/// Every 20s while visible, and on any SSE chat event.
final chatGroupsProvider = FutureProvider.autoDispose<List<ChatGroup>>((ref) {
  pollWhileVisible(ref, const Duration(seconds: 20));
  return ref.watch(chatApiProvider).groups();
});

/// Unread chat across groups: the Chat tab badge. Separate from the bell.
final chatBadgeProvider = Provider.autoDispose<int>((ref) {
  final groups = ref.watch(chatGroupsProvider).value ?? const [];
  return groups.fold(0, (sum, group) => sum + group.unreadCount);
});

/// Bumped by the foreground SSE stream for each chat event, with the group.
class ChatPulse extends Notifier<({int groupId, int seq})> {
  @override
  ({int groupId, int seq}) build() => (groupId: 0, seq: 0);

  void bump(int groupId) => state = (groupId: groupId, seq: state.seq + 1);
}

final chatPulseProvider = NotifierProvider<ChatPulse, ({int groupId, int seq})>(
  ChatPulse.new,
);
