import 'dart:async';

import 'package:flutter_riverpod/flutter_riverpod.dart';

import 'chat_api.dart';
import 'chat_models.dart';

/// The loaded part of one thread, oldest first.
class ThreadState {
  const ThreadState({
    this.messages = const [],
    this.hasMore = false,
    this.loading = true,
    this.loadingOlder = false,
    this.error,
  });

  final List<ChatMessage> messages;
  final bool hasMore;
  final bool loading;
  final bool loadingOlder;
  final Object? error;

  ThreadState copyWith({
    List<ChatMessage>? messages,
    bool? hasMore,
    bool? loading,
    bool? loadingOlder,
    Object? error,
  }) => ThreadState(
    messages: messages ?? this.messages,
    hasMore: hasMore ?? this.hasMore,
    loading: loading ?? this.loading,
    loadingOlder: loadingOlder ?? this.loadingOlder,
    error: error,
  );
}

/// Merges by id (a newer copy wins) and keeps id order.
List<ChatMessage> mergeMessages(
  List<ChatMessage> current,
  List<ChatMessage> incoming,
) {
  final byId = {for (final m in current) m.id: m};
  for (final m in incoming) {
    byId[m.id] = m;
  }
  return byId.values.toList()..sort((a, b) => a.id.compareTo(b.id));
}

/// One open thread. A chat SSE event for this group (or the screen coming
/// back) re-reads the newest page and merges it, so edits and deletes show
/// too; scrolling up loads older pages.
class ChatThread extends Notifier<ThreadState> {
  ChatThread(this.groupId);

  final int groupId;

  ChatApi get _api => ref.read(chatApiProvider);

  @override
  ThreadState build() {
    ref.listen(chatPulseProvider, (_, pulse) {
      if (pulse.groupId == groupId) unawaited(refreshLatest());
    });
    unawaited(Future.microtask(refreshLatest));
    return const ThreadState();
  }

  Future<void> refreshLatest() async {
    try {
      final page = await _api.messages(groupId);
      if (!ref.mounted) return;
      final first = state.messages.isEmpty;
      state = state.copyWith(
        messages: mergeMessages(state.messages, page.messages),
        hasMore: first ? page.hasMore : state.hasMore,
        loading: false,
      );
      await _markRead();
    } on Exception catch (error) {
      if (ref.mounted) state = state.copyWith(loading: false, error: error);
    }
  }

  Future<bool> loadOlder() async {
    if (!state.hasMore || state.loadingOlder || state.messages.isEmpty) {
      return false;
    }
    state = state.copyWith(loadingOlder: true);
    try {
      final page = await _api.messages(
        groupId,
        beforeId: state.messages.first.id,
      );
      if (!ref.mounted) return false;
      state = state.copyWith(
        messages: mergeMessages(state.messages, page.messages),
        hasMore: page.hasMore,
        loadingOlder: false,
      );
      return page.messages.isNotEmpty;
    } on Exception catch (error) {
      if (ref.mounted) {
        state = state.copyWith(loadingOlder: false, error: error);
      }
      return false;
    }
  }

  void put(ChatMessage message) => state = state.copyWith(
    messages: mergeMessages(state.messages, [message]),
  );

  int? _markedId;

  Future<void> _markRead() async {
    final last = state.messages.isEmpty ? null : state.messages.last.id;
    if (last == null || last == _markedId) return;
    _markedId = last;
    try {
      await _api.markRead(groupId, last);
      if (ref.mounted) ref.invalidate(chatGroupsProvider);
    } on Exception {
      _markedId = null; // the next refresh tries again
    }
  }
}

final chatThreadProvider = NotifierProvider.autoDispose
    .family<ChatThread, ThreadState, int>(ChatThread.new);
