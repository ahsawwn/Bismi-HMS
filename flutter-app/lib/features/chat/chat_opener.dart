import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../app/router.dart';
import '../auth/auth_controller.dart';
import '../auth/auth_state.dart';
import '../notifications/chat_notifications.dart';

/// Opens the thread a tapped chat notification names, once someone is
/// signed in (a cold start waits for the session to load).
final chatOpenerProvider = Provider<void>((ref) {
  final auth = ref.watch(authProvider);
  if (auth is! SignedIn || auth.mustChangePassword) return;
  final role = auth.user.role.name;

  void open() {
    final group = pendingChatGroup.value;
    if (group == null) return;
    pendingChatGroup.value = null;
    ref.read(routerProvider).push('/$role/chat/$group');
  }

  pendingChatGroup.addListener(open);
  Future.microtask(open);
  ref.onDispose(() => pendingChatGroup.removeListener(open));
});
