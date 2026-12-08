import 'dart:async';
import 'dart:convert';

import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../app/providers.dart';
import '../auth/auth_controller.dart';
import '../auth/auth_state.dart';
import '../chat/chat_api.dart';
import '../lab/lab_api.dart';
import '../notifications/notification_center_api.dart';
import '../print_approvals/print_approvals_api.dart';
import '../queue/queue_api.dart';
import '../tasks/task_api.dart';

const _reconnectDelay = Duration(seconds: 5);

/// Holds `/api/events` open while someone is signed in and the app is on
/// screen. It keeps the connection indicator live and refreshes the lists when
/// something arrives; alerts come from the background listener service.
final eventStreamProvider = Provider<void>((ref) {
  final userId = ref.watch(
    authProvider.select((auth) => auth is SignedIn ? auth.user.id : null),
  );
  if (userId == null) return;
  final client = ref.watch(apiClientProvider);

  StreamSubscription<Object?>? subscription;
  Timer? retry;

  void stop() {
    retry?.cancel();
    subscription?.cancel();
    subscription = null;
  }

  void refresh() {
    ref.invalidate(doctorQueueProvider);
    ref.invalidate(labOrdersProvider);
    ref.invalidate(pendingPrintsProvider);
    ref.invalidate(myTasksProvider);
    ref.invalidate(notificationListProvider);
    ref.invalidate(unreadCountProvider);
    ref.invalidate(chatGroupsProvider);
  }

  /// Chat events refresh only chat: the open thread merges the newest page.
  void chat(String data) {
    ref.invalidate(chatGroupsProvider);
    try {
      if (jsonDecode(data) case {'groupId': final int groupId}) {
        ref.read(chatPulseProvider.notifier).bump(groupId);
      }
    } on FormatException {
      // The group list refresh above still shows it.
    }
  }

  void start() {
    stop();
    subscription = client.events().listen(
      (event) => event.name.startsWith('chat_') ? chat(event.data) : refresh(),
      onError: (_) {},
      onDone: () => retry = Timer(_reconnectDelay, start),
    );
  }

  final lifecycle = AppLifecycleListener(onShow: start, onHide: stop);
  start();
  ref.onDispose(() {
    lifecycle.dispose();
    stop();
  });
});
