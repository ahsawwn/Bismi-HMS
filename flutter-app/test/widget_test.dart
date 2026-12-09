import 'package:bismi_staff/app/app.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

import 'support.dart';

void main() {
  late FakeServer server;

  setUp(() => server = FakeServer());

  void signedInAs(String role) => server.routes['/auth/session'] = (
    200,
    {
      'hasUsers': true,
      'currentUser': userJson(role, doctorId: 2),
      'mustChangePassword': false,
    },
  );

  Future<ProviderContainer> start(
    WidgetTester tester,
    MemorySessionStore store, {
    String? serverUrl = 'http://10.0.0.5:3777',
    bool probeAnswer = false,
  }) async {
    final container = await testContainer(
      server: server,
      store: store,
      serverUrl: serverUrl,
      probe: (_) async => probeAnswer,
    );
    await tester.pumpWidget(
      UncontrolledProviderScope(
        container: container,
        child: const BismiStaffApp(),
      ),
    );
    await tester.pump(const Duration(milliseconds: 100));
    await tester.pump(const Duration(milliseconds: 500));
    return container;
  }

  Future<void> stop(WidgetTester tester, ProviderContainer container) async {
    await tester.pumpWidget(const SizedBox());
    container.dispose();
    await tester.pump(const Duration(seconds: 1));
  }

  testWidgets('connect needs a successful test, then goes to login', (
    tester,
  ) async {
    final container = await start(
      tester,
      MemorySessionStore(),
      serverUrl: null,
    );
    expect(find.text('Connect to the hospital server'), findsOneWidget);
    final button = tester.widget<FilledButton>(find.byType(FilledButton));
    expect(button.onPressed, isNull);
    await tester.enterText(find.byType(TextField), 'not an address');
    await tester.tap(find.text('Test connection'));
    await tester.pump();
    expect(
      find.text('Use an address such as 192.168.1.10:3777'),
      findsOneWidget,
    );
    await stop(tester, container);
  });

  testWidgets('a doctor sees only their own waiting patients', (tester) async {
    signedInAs('doctor');
    server.routes['/get_current_shift'] = (
      200,
      {
        'id': 1,
        'shiftType': 'day',
        'businessDate': '2026-11-30',
        'openedAt': '',
      },
    );
    Map<String, Object?> group(int doctor, String patient) => {
      'doctorId': doctor,
      'doctorName': 'Dr',
      'specialty': null,
      'waiting': [
        {
          'id': doctor,
          'visitId': 40,
          'patientId': 1,
          'patientName': patient,
          'doctorId': doctor,
          'doctorName': 'Dr',
          'tokenNumber': 4,
          'tokenLabel': 'A-004',
          'businessDate': '2026-11-30',
          'status': 'waiting',
          'calledAt': null,
          'completedAt': null,
          'createdAt': '2026-11-30 10:00:00',
        },
      ],
      'inConsult': null,
      'recentlyDone': <Object>[],
      'skipped': <Object>[],
    };
    server.routes['/get_queue_for_date'] = (
      200,
      [group(1, 'Someone Else'), group(2, 'Test Patient')],
    );
    final container = await start(
      tester,
      MemorySessionStore(storedSession('doctor', doctorId: 2)),
    );
    expect(find.text('Test Patient'), findsOneWidget);
    expect(find.text('Someone Else'), findsNothing);
    final query = server.requests.lastWhere(
      (request) => request.path == '/get_queue_for_date',
    );
    expect(query.queryParameters, {'business_date': '2026-11-30'});
    await tester.tap(find.text('Test Patient'));
    await tester.pump();
    await tester.pump(const Duration(seconds: 1));
    expect(find.text('This patient is next.'), findsOneWidget);
    await stop(tester, container);
  });

  testWidgets('lab sees pending orders', (tester) async {
    signedInAs('lab');
    server.routes['/list_lab_orders'] = (
      200,
      [
        {
          'id': 5,
          'visitId': 12,
          'patientId': 1,
          'patientName': 'Lab Patient',
          'doctorName': 'Dr Ayesha',
          'tokenLabel': 'T-004',
          'status': 'ordered',
          'orderedAt': '2026-11-30 10:00:00',
          'completedAt': null,
          'testCount': 3,
        },
      ],
    );
    final container = await start(
      tester,
      MemorySessionStore(storedSession('lab')),
    );
    expect(find.text('Lab Patient'), findsOneWidget);
    expect(find.text('T-004 · Dr Ayesha · Visit #12'), findsOneWidget);
    expect(find.text('3 tests'), findsOneWidget);
    expect(find.text('PENDING · 1'), findsOneWidget);
    expect(find.text('Approvals'), findsOneWidget);
    await stop(tester, container);
  });

  testWidgets('pharmacy is told to use the desktop app', (tester) async {
    signedInAs('pharmacy');
    final container = await start(
      tester,
      MemorySessionStore(storedSession('pharmacy')),
    );
    expect(find.text('Use the desktop app'), findsOneWidget);
    await stop(tester, container);
  });

  testWidgets('reception gets Today, Patients, Chat, Notifications, Profile', (
    tester,
  ) async {
    signedInAs('reception');
    final container = await start(
      tester,
      MemorySessionStore(storedSession('reception')),
    );
    for (final tab in [
      'Today',
      'Patients',
      'Chat',
      'Notifications',
      'Profile',
    ]) {
      expect(find.text(tab), findsWidgets);
    }
    await stop(tester, container);
  });

  testWidgets('an unreachable server offers Change server', (tester) async {
    final container = await start(
      tester,
      MemorySessionStore(storedSession('lab')),
    );
    expect(find.text("Can't reach the hospital server."), findsOneWidget);
    expect(find.text('Change server'), findsOneWidget);
    await stop(tester, container);
  });

  testWidgets('a passing probe unlocks Continue', (tester) async {
    final container = await start(
      tester,
      MemorySessionStore(),
      serverUrl: null,
      probeAnswer: true,
    );
    await tester.enterText(find.byType(TextField), '192.168.1.10');
    await tester.tap(find.text('Test connection'));
    await tester.pump();
    await tester.pump();
    expect(find.text('Connected to http://192.168.1.10:3777'), findsOneWidget);
    await tester.tap(find.text('Continue'));
    await tester.pump(const Duration(milliseconds: 100));
    await tester.pump(const Duration(seconds: 1));
    expect(find.text('Password'), findsOneWidget);
    await stop(tester, container);
  });
}
