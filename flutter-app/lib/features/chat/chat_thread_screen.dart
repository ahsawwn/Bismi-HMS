import 'dart:async';

import 'package:flutter/services.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/theme/tokens.dart';
import '../../shared/widgets/app_messages.dart';
import '../../shared/widgets/error_card.dart';
import '../auth/auth_controller.dart';
import '../auth/auth_state.dart';
import '../notifications/chat_notifications.dart';
import 'chat_api.dart';
import 'chat_composer.dart';
import 'chat_models.dart';
import 'chat_thread_controller.dart';
import 'message_actions.dart';
import 'thread_list.dart';

/// Full-screen thread. Newest at the bottom; scrolling up loads older pages;
/// tapping a quote scrolls to (and loads up to) the original.
class ChatThreadScreen extends ConsumerStatefulWidget {
  const ChatThreadScreen({super.key, required this.groupId, this.title});

  final int groupId;
  final String? title;

  @override
  ConsumerState<ChatThreadScreen> createState() => _ChatThreadScreenState();
}

class _ChatThreadScreenState extends ConsumerState<ChatThreadScreen> {
  final _text = TextEditingController();
  final _focus = FocusNode();
  final _scroll = ScrollController();
  final _keys = <int, GlobalKey>{};
  ChatMessage? _replyTo;
  ChatMessage? _editing;
  bool _sending = false;
  int? _highlight;
  late final AppLifecycleListener _lifecycle;

  @override
  void initState() {
    super.initState();
    _scroll.addListener(_onScroll);
    setChatFocus(widget.groupId);
    _lifecycle = AppLifecycleListener(
      onShow: () => setChatFocus(widget.groupId),
      onHide: () => setChatFocus(null),
    );
  }

  @override
  void dispose() {
    setChatFocus(null);
    _lifecycle.dispose();
    _text.dispose();
    _focus.dispose();
    _scroll.dispose();
    super.dispose();
  }

  ChatThread get _thread =>
      ref.read(chatThreadProvider(widget.groupId).notifier);

  void _onScroll() {
    // reverse: true, so the top of the thread is the far end.
    if (_scroll.position.pixels > _scroll.position.maxScrollExtent - 200) {
      unawaited(_thread.loadOlder());
    }
  }

  Future<void> _jumpTo(int messageId) async {
    if (!await scrollToMessage(_keys, messageId, _thread.loadOlder)) {
      return showMessage('The original message is no longer available');
    }
    setState(() => _highlight = messageId);
    Timer(const Duration(milliseconds: 1600), () {
      if (mounted && _highlight == messageId) setState(() => _highlight = null);
    });
  }

  Future<void> _send() async {
    final body = _text.text.trim();
    if (body.isEmpty || _sending) return;
    setState(() => _sending = true);
    try {
      final api = ref.read(chatApiProvider);
      final saved = _editing != null
          ? await api.edit(_editing!.id, body)
          : await api.send(widget.groupId, body, _replyTo?.id);
      _thread.put(saved);
      _text.clear();
      setState(() => _replyTo = _editing = null);
      HapticFeedback.lightImpact();
      if (_scroll.hasClients) {
        unawaited(
          _scroll.animateTo(
            0,
            duration: AppMotion.page,
            curve: AppMotion.curve,
          ),
        );
      }
    } catch (error) {
      showFailure(error);
    } finally {
      if (mounted) setState(() => _sending = false);
    }
  }

  void _reply(ChatMessage message) {
    setState(() {
      _editing = null;
      _replyTo = message;
    });
    _focus.requestFocus();
  }

  void _edit(ChatMessage message) {
    setState(() {
      _replyTo = null;
      _editing = message;
    });
    _text.text = message.body;
    _focus.requestFocus();
  }

  @override
  Widget build(BuildContext context) {
    final state = ref.watch(chatThreadProvider(widget.groupId));
    final userId = ref.watch(
      authProvider.select((a) => a is SignedIn ? a.user.id : null),
    );
    final groups = ref.watch(chatGroupsProvider).value ?? const [];
    final group = groups.where((g) => g.id == widget.groupId).firstOrNull;

    return Scaffold(
      appBar: AppBar(
        title: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Text(
              group?.name ?? widget.title ?? 'Chat',
              overflow: TextOverflow.ellipsis,
            ),
            if (group != null)
              Text('${group.memberCount} members', style: AppText.caption),
          ],
        ),
      ),
      body: Column(
        children: [
          Expanded(
            child: state.loading
                ? const Center(child: CircularProgressIndicator())
                : state.messages.isEmpty && state.error != null
                ? ErrorCard(
                    state.error!,
                    onRetry: () => unawaited(_thread.refreshLatest()),
                  )
                : state.messages.isEmpty
                ? const Center(child: Text('No messages yet. Say hello.'))
                : ThreadList(
                    controller: _scroll,
                    rows: threadRows(state.messages),
                    keys: _keys,
                    userId: userId,
                    highlight: _highlight,
                    loadingOlder: state.loadingOlder,
                    onActions: (message) => onMessageLongPress(
                      context,
                      ref,
                      message,
                      userId,
                      onReply: _reply,
                      onEdit: _edit,
                    ),
                    onJump: _jumpTo,
                  ),
          ),
          ChatComposer(
            controller: _text,
            focusNode: _focus,
            sending: _sending,
            replyTo: _replyTo,
            editing: _editing,
            onSend: _send,
            onCancel: () {
              if (_editing != null) _text.clear();
              setState(() => _replyTo = _editing = null);
            },
          ),
        ],
      ),
    );
  }
}
