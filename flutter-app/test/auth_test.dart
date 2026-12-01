import 'package:bismi_staff/app/providers.dart';
import 'package:bismi_staff/features/auth/auth_controller.dart';
import 'package:bismi_staff/features/auth/auth_state.dart';
import 'package:bismi_staff/features/connect/server_url.dart';
import 'package:bismi_staff/shared/api/api_exception.dart';
import 'package:bismi_staff/shared/api/connection_status.dart';
import 'package:flutter_test/flutter_test.dart';

import 'support.dart';

void main() {
  TestWidgetsFlutterBinding.ensureInitialized();
  late FakeServer server;

  setUp(() => server = FakeServer());

  Map<String, Object?> session(String? role) => {
    'hasUsers': true,
    'currentUser': role == null ? null : userJson(role, doctorId: 2),
    'mustChangePassword': false,
  };

  Future<AuthState> settle(dynamic container) async {
    container.listen(authProvider, (_, _) {});
    await pumpEventQueue();
    return container.read(authProvider) as AuthState;
  }

  test('a stored, still valid session signs in', () async {
    server.routes['/auth/session'] = (200, session('doctor'));
    final container = await testContainer(
      server: server,
      store: MemorySessionStore(storedSession('doctor')),
    );
    addTearDown(container.dispose);
    expect(await settle(container), isA<SignedIn>());
    expect(
      server.requests.single.headers['Authorization'],
      'Bearer stored-token',
    );
  });

  test('a rejected stored session is cleared', () async {
    server.routes['/auth/session'] = (200, session(null));
    final store = MemorySessionStore(storedSession('doctor'));
    final container = await testContainer(server: server, store: store);
    addTearDown(container.dispose);
    final state = await settle(container);
    expect(state, isA<SignedOut>().having((s) => s.expired, 'expired', true));
    expect(store.value, isNull);
  });

  test('an unreachable server keeps the session and shows offline', () async {
    final store = MemorySessionStore(storedSession('lab'));
    final container = await testContainer(server: server, store: store);
    addTearDown(container.dispose);
    expect(await settle(container), isA<SignedIn>());
    expect(store.value, isNotNull);
    expect(container.read(connectionStatusProvider), ConnectionStatus.offline);
  });

  test('SESSION_EXPIRED on any call ends the session', () async {
    server.routes['/auth/session'] = (200, session('doctor'));
    server.routes['/list_lab_orders'] = (
      401,
      {'code': 'SESSION_EXPIRED', 'message': 'Expired'},
    );
    final store = MemorySessionStore(storedSession('doctor'));
    final container = await testContainer(server: server, store: store);
    addTearDown(container.dispose);
    await settle(container);
    await expectLater(
      container.read(apiClientProvider).get<Object?>('/list_lab_orders'),
      throwsA(isA<ApiException>()),
    );
    await pumpEventQueue();
    expect(container.read(authProvider), isA<SignedOut>());
    expect(store.value, isNull);
  });

  test('the event stream also ends an expired session', () async {
    server.routes['/auth/session'] = (200, session('doctor'));
    server.routes['/events'] = (
      401,
      {'code': 'SESSION_EXPIRED', 'message': 'Expired'},
    );
    final container = await testContainer(
      server: server,
      store: MemorySessionStore(storedSession('doctor')),
    );
    addTearDown(container.dispose);
    await settle(container);
    await expectLater(
      container.read(apiClientProvider).events(),
      emitsError(isA<ApiException>()),
    );
    await pumpEventQueue();
    expect(container.read(authProvider), isA<SignedOut>());
  });

  test('a wrong password shows the server message, not an expiry', () async {
    server.routes['/auth/login'] = (
      401,
      {'code': 'INVALID_CREDENTIALS', 'message': 'Wrong username or password'},
    );
    final container = await testContainer(
      server: server,
      store: MemorySessionStore(),
    );
    addTearDown(container.dispose);
    await settle(container);
    await expectLater(
      container.read(authProvider.notifier).login('a', 'b'),
      throwsA(
        isA<ApiException>().having(
          errorText,
          'text',
          'Wrong username or password',
        ),
      ),
    );
    final state = container.read(authProvider);
    expect(state, isA<SignedOut>().having((s) => s.expired, 'expired', false));
  });

  test('changing server signs out and forgets the address', () async {
    final store = MemorySessionStore(storedSession('doctor'));
    final container = await testContainer(server: server, store: store);
    addTearDown(container.dispose);
    await settle(container);
    await container.read(authProvider.notifier).changeServer();
    expect(container.read(serverUrlProvider), isNull);
    expect(store.value, isNull);
    expect(container.read(sessionHolderProvider).token, isNull);
  });
}
