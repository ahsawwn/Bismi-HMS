import 'package:bismi_staff/app/app.dart';
import 'package:dio/dio.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

import 'support.dart';

const _patient = {
  'id': 10,
  'name': 'Sara Khan',
  'cnic': '35202-1234567-1',
  'phone': '0300-1234567',
  'gender': 'female',
  'ageYears': 41,
  'allergies': 'Penicillin',
  'chronicConditions': 'Asthma',
};

void main() {
  late FakeServer server;

  Future<void> settle(WidgetTester tester) async {
    for (var i = 0; i < 8; i++) {
      await tester.pump(const Duration(milliseconds: 150));
    }
  }

  Future<void> tap(WidgetTester tester, Finder finder) async {
    await tester.ensureVisible(finder.last);
    await settle(tester);
    await tester.tap(finder.last);
    await settle(tester);
  }

  Iterable<RequestOptions> sent(String path) =>
      server.requests.where((request) => request.path == path);

  Map<String, dynamic> input(String path) =>
      (sent(path).last.data as Map)['input'] as Map<String, dynamic>;

  Future<void> start(WidgetTester tester) async {
    tester.view
      ..physicalSize = const Size(400, 800)
      ..devicePixelRatio = 1;
    addTearDown(tester.view.reset);
    server = FakeServer()
      ..routes.addAll({
        '/auth/session': (
          200,
          {
            'hasUsers': true,
            'currentUser': userJson('doctor', doctorId: 2),
            'mustChangePassword': false,
          },
        ),
        '/get_current_shift': (200, {'businessDate': '2026-12-02'}),
        '/get_queue_for_date': (
          200,
          [
            {
              'doctorId': 2,
              'doctorName': 'Dr',
              'waiting': <Object>[],
              'inConsult': {
                'id': 9,
                'visitId': 40,
                'patientName': 'Omar',
                'tokenLabel': 'T-042',
                'status': 'in_consult',
                'createdAt': '2026-12-02 10:00:00',
              },
            },
          ],
        ),
        '/lookup_patients': (
          200,
          [
            {
              'patient': _patient,
              'lastVisitAt': '2026-11-20 09:00:00',
              'lastDiagnosis': 'Migraine',
              'lastDoctorName': 'Dr Kamran',
            },
          ],
        ),
        '/get_patient_lookup': (
          200,
          {
            'patient': _patient,
            'otherDoctorVisit': {
              'visitId': 101,
              'tokenLabel': 'K-003',
              'doctorName': 'Dr Kamran',
              'doctorUserId': 7,
            },
          },
        ),
        '/get_patient_history': (
          200,
          {
            'visits': [
              {
                'id': 100,
                'businessDate': '2026-11-20',
                'doctorName': 'Dr Kamran',
                'status': 'completed',
                'createdAt': '2026-11-20 09:00:00',
              },
            ],
          },
        ),
        '/list_patient_prescriptions': (
          200,
          [
            {
              'visitId': 100,
              'doctorName': 'Dr Kamran',
              'createdAt': '2026-11-20 09:30:00',
              'items': [
                {'medicineName': 'Sumatriptan 50 mg', 'dosage': '1 tab'},
              ],
            },
          ],
        ),
        '/list_patient_lab_orders': (200, <Object>[]),
        '/list_patient_iv_recordings': (200, <Object>[]),
        '/list_call_targets': (
          200,
          [
            {'id': 7, 'fullName': 'Dr Kamran', 'roleLabel': 'Doctor'},
          ],
        ),
        '/call_role': (200, {'sent': 4}),
        '/call_staff': (200, <String, Object>{}),
      });
    final container = await testContainer(
      server: server,
      store: MemorySessionStore(storedSession('doctor', doctorId: 2)),
    );
    addTearDown(container.dispose);
    await tester.pumpWidget(
      UncontrolledProviderScope(
        container: container,
        child: const BismiStaffApp(),
      ),
    );
    await settle(tester);
  }

  testWidgets('a doctor finds a patient by CNIC and reads the history', (
    tester,
  ) async {
    await start(tester);
    await tap(tester, find.text('Patients'));
    await tester.enterText(find.byType(TextField), '3520212345671');
    await settle(tester);
    expect(
      sent('/lookup_patients').last.queryParameters['query'],
      '3520212345671',
    );
    expect(find.textContaining('Seen by Dr Kamran'), findsOneWidget);

    await tap(tester, find.text('Sara Khan'));
    expect(find.text('Allergies: Penicillin'), findsOneWidget);
    expect(find.text('Call Dr Kamran'), findsOneWidget);
    expect(find.textContaining('2026-11-20 · Dr Kamran'), findsOneWidget);

    await tap(tester, find.text('Prescriptions'));
    await tap(tester, find.text('Sumatriptan 50 mg'));
    expect(find.text('℞ Sumatriptan 50 mg · 1 tab'), findsOneWidget);
  });

  testWidgets('the queue FAB names the token and Emergency calls everyone', (
    tester,
  ) async {
    await start(tester);
    await tap(tester, find.text('Call staff'));
    expect(find.text('From queue · T-042'), findsOneWidget);

    await tap(tester, find.text('Emergency'));
    await tester.enterText(
      find.widgetWithText(TextField, 'Message'),
      'Code blue',
    );
    await tap(tester, find.text('Send emergency call'));
    expect(input('/call_role'), {
      'role': 'all',
      'message': 'Code blue',
      'visitId': 40,
      'urgent': true,
    });

    // The "sent" message covers the button until it times out.
    await tester.pump(const Duration(seconds: 5));
    await settle(tester);
    await tap(tester, find.text('Call staff'));
    expect(find.text('Recent calls'), findsOneWidget);
    await tap(tester, find.byTooltip('Send again'));
    expect(sent('/call_role'), hasLength(2));
  });

  testWidgets('calling the current doctor goes to that person, not urgent', (
    tester,
  ) async {
    await start(tester);
    await tap(tester, find.text('Patients'));
    await tap(tester, find.text('Sara Khan'));
    await tap(tester, find.text('Call Dr Kamran'));
    await tap(tester, find.text('Send'));
    expect(input('/call_staff'), {
      'targetUserId': 7,
      'message': 'About patient Sara Khan',
      'visitId': 101,
      'urgent': false,
    });
  });
}
