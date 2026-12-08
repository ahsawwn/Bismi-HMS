import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';
import 'package:material_ui/material_ui.dart';

import '../features/auth/auth_controller.dart';
import '../features/auth/auth_state.dart';
import '../features/auth/login_screen.dart';
import '../features/auth/password_change_screen.dart';
import '../features/auth/unsupported_role_screen.dart';
import '../features/connect/connect_screen.dart';
import '../features/connect/server_url.dart';
import '../shared/models/user.dart';
import '../shared/widgets/splash_screen.dart';
import 'shell_routes.dart';

/// Where a signed-in user belongs.
String homeFor(AuthState auth) => switch (auth) {
  SignedIn(mustChangePassword: true) => '/change-password',
  SignedIn(user: User(role: UserRole.doctor)) => '/doctor/queue',
  SignedIn(user: User(role: UserRole.lab)) => '/lab/queue',
  SignedIn(user: User(role: UserRole.nurse)) => '/nurse/beds',
  SignedIn(user: User(role: UserRole.cleaner)) => '/cleaner/tasks',
  SignedIn(user: User(role: UserRole.admin)) => '/admin/today',
  SignedIn(user: User(role: UserRole.reception)) => '/reception/today',
  SignedIn() => '/unsupported',
  SignedOut() => '/login',
  AuthLoading() => '/splash',
};

/// Route guard. Returns null when [location] is allowed.
String? redirectFor({
  required String? serverUrl,
  required AuthState auth,
  required String location,
}) {
  if (serverUrl == null) return location == '/connect' ? null : '/connect';
  final home = homeFor(auth);
  if (location == home) return null;
  if (home == '/doctor/queue' && location.startsWith('/doctor/')) return null;
  if (home == '/lab/queue' && location.startsWith('/lab/')) return null;
  if (home == '/nurse/beds' && location.startsWith('/nurse/')) return null;
  if (home == '/cleaner/tasks' && location.startsWith('/cleaner/')) return null;
  if (home == '/admin/today' && location.startsWith('/admin/')) return null;
  if (home == '/reception/today' && location.startsWith('/reception/')) {
    return null;
  }
  return home;
}

final routerProvider = Provider<GoRouter>((ref) {
  final refresh = ValueNotifier(0);
  ref.listen(authProvider, (_, _) => refresh.value++);
  ref.listen(serverUrlProvider, (_, _) => refresh.value++);

  final router = GoRouter(
    initialLocation: '/splash',
    refreshListenable: refresh,
    redirect: (context, state) => redirectFor(
      serverUrl: ref.read(serverUrlProvider),
      auth: ref.read(authProvider),
      location: state.matchedLocation,
    ),
    routes: [
      GoRoute(path: '/splash', builder: (_, _) => const SplashScreen()),
      GoRoute(path: '/connect', builder: (_, _) => const ConnectScreen()),
      GoRoute(path: '/login', builder: (_, _) => const LoginScreen()),
      GoRoute(
        path: '/change-password',
        builder: (_, _) => const PasswordChangeScreen(),
      ),
      GoRoute(
        path: '/unsupported',
        builder: (_, _) => const UnsupportedRoleScreen(),
      ),
      ...shellRoutes,
    ],
  );
  ref.onDispose(() {
    router.dispose();
    refresh.dispose();
  });
  return router;
});
