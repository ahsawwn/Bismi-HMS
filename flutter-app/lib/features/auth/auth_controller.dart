import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../app/providers.dart';
import '../../shared/api/api_exception.dart';
import '../../shared/api/session_store.dart';
import '../../shared/pdf_viewer.dart';
import '../connect/server_url.dart';
import 'auth_api.dart';
import 'auth_state.dart';

class AuthController extends Notifier<AuthState> {
  SessionStore get _store => ref.read(sessionStoreProvider);

  @override
  AuthState build() {
    final holder = ref.watch(sessionHolderProvider);
    final subscription = holder.expired.listen((_) => _end(expired: true));
    ref.onDispose(subscription.cancel);
    Future.microtask(restore);
    return const AuthLoading();
  }

  /// Reads the stored session and checks it. If the server is unreachable the
  /// user stays signed in; the first call that gets through re-checks it.
  Future<void> restore() async {
    StoredSession? stored;
    try {
      stored = await _store.read();
    } catch (_) {
      // Unreadable storage (for example a lost keystore key): sign in again.
      return _end();
    }
    if (stored == null || ref.read(serverUrlProvider) == null) {
      return _end(clear: stored != null);
    }
    ref.read(sessionHolderProvider).token = stored.token;
    try {
      await _applyCheck(stored.token);
    } on ApiException catch (error) {
      // A 401 already ended the session through the holder.
      if (!error.isSessionExpired) state = SignedIn(stored.user);
    } on NetworkException {
      state = SignedIn(stored.user);
    }
  }

  Future<void> login(String username, String password) async {
    final session = await ref.read(authApiProvider).login(username, password);
    ref.read(sessionHolderProvider).token = session.token;
    await _store.write(session);
    try {
      await _applyCheck(session.token);
    } on NetworkException {
      state = SignedIn(session.user);
    }
  }

  /// Asks the server again, for example after a password change elsewhere.
  Future<void> recheck() async {
    final token = ref.read(sessionHolderProvider).token;
    if (token != null) await _applyCheck(token);
  }

  Future<void> logout() async {
    try {
      await ref.read(authApiProvider).logout();
    } on Exception {
      // Signing out must work offline; the server session times out itself.
    }
    await _end();
  }

  Future<void> changeServer() async {
    if (state is SignedIn) await logout();
    await ref.read(serverUrlProvider.notifier).clear();
  }

  Future<void> _applyCheck(String token) async {
    final check = await ref.read(authApiProvider).session();
    final user = check.user;
    if (ref.read(sessionHolderProvider).token != token) return;
    if (user == null) return _end(expired: true);
    await _store.write((token: token, user: user));
    state = SignedIn(user, mustChangePassword: check.mustChangePassword);
  }

  Future<void> _end({bool expired = false, bool clear = true}) async {
    ref.read(sessionHolderProvider).token = null;
    state = SignedOut(expired: expired);
    if (!clear) return;
    try {
      await _store.clear();
    } catch (_) {
      // Nothing readable is left behind: the in-memory token is gone.
    }
    try {
      await clearPdfs();
    } catch (_) {
      // Opened reports sit in the app's private cache, cleared on next use.
    }
  }
}

final authProvider = NotifierProvider<AuthController, AuthState>(
  AuthController.new,
);
