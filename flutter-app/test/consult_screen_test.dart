import 'package:bismi_staff/app/app.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

import 'consult_test.dart' show MemoryDraftStore;
import 'support.dart';

void main() {
  testWidgets('a doctor fills in and completes a consult', (tester) async {
    tester.view
      ..physicalSize = const Size(360, 720)
      ..devicePixelRatio = 1;
    addTearDown(tester.view.reset);
    final server = FakeServer();
    server.routes.addAll({
      '/auth/session': (
        200,
        {
          'hasUsers': true,
          'currentUser': userJson('doctor', doctorId: 2),
          'mustChangePassword': false,
        },
      ),
      '/get_current_shift': (200, {'businessDate': '2026-11-30'}),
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
              'patientName': 'Test Patient',
              'tokenLabel': 'T-042',
              'status': 'in_consult',
              'createdAt': '2026-11-30 10:00:00',
            },
          },
        ],
      ),
      '/get_visit': (
        200,
        {
          'id': 40,
          'patientId': 1,
          'patientName': 'Test Patient',
          'patientAge': 30,
          'patientGender': 'female',
        },
      ),
      '/get_patient': (200, {'id': 1, 'allergies': 'Penicillin'}),
      '/get_consultation': (200, null),
      '/save_consultation': (200, <String, Object>{}),
      '/list_prescriptions': (200, <Object>[]),
      '/create_prescription': (200, <String, Object>{}),
      '/list_patient_prescriptions': (
        200,
        [
          {
            'visitId': 3,
            'items': [
              {'medicineName': 'Paracetamol 500 mg'},
            ],
          },
        ],
      ),
      '/list_lab_tests': (
        200,
        [
          {'id': 1, 'name': 'CBC', 'active': true},
          {'id': 2, 'name': 'Old test', 'active': false},
        ],
      ),
      '/list_lab_profiles': (200, <Object>[]),
      '/list_visit_lab_orders': (200, <Object>[]),
      '/create_lab_order': (200, <String, Object>{}),
      '/list_visit_iv_recordings': (200, <Object>[]),
      '/create_iv_recording': (200, <String, Object>{}),
    });
    final container = await testContainer(
      server: server,
      store: MemorySessionStore(storedSession('doctor', doctorId: 2)),
      drafts: MemoryDraftStore(),
    );
    await tester.pumpWidget(
      UncontrolledProviderScope(
        container: container,
        child: const BismiStaffApp(),
      ),
    );
    Future<void> settle() async {
      for (var i = 0; i < 8; i++) {
        await tester.pump(const Duration(milliseconds: 150));
      }
    }

    Future<void> tap(String text) async {
      await tester.ensureVisible(find.text(text).last);
      await settle();
      await tester.tap(find.text(text).last);
      await settle();
    }

    Future<void> type(String label, String text) async {
      final field = find.widgetWithText(TextFormField, label);
      await tester.ensureVisible(field);
      await tester.enterText(field, text);
      await settle();
    }

    Map<String, dynamic> sent(String path) =>
        (server.requests.lastWhere((r) => r.path == path).data as Map)['input']
            as Map<String, dynamic>;

    await settle();
    expect(find.textContaining('30 y · Female'), findsOneWidget);
    await tap('Resume · T-042');
    expect(find.text('Allergies: Penicillin'), findsOneWidget);
    await tester.ensureVisible(find.byKey(const ValueKey('diagnosis')));
    await tester.enterText(find.byKey(const ValueKey('diagnosis')), 'Fever');
    await tap('Add medicine');
    await type('Medicine name', 'para');
    await tap('Paracetamol 500 mg');
    await type('Days', '5');
    await tap('Choose lab tests');
    expect(find.text('Old test'), findsNothing);
    await tap('CBC');
    await tap('Use selection');
    expect(find.text('1 test(s) selected'), findsOneWidget);
    await tap('Fluid');
    await tap('Normal saline 0.9% (NS)');
    await tap('500 ml');
    await tap('KCl');
    expect(find.text('Custom'), findsNothing);
    await tap('Needs follow-up');
    await tap('Tomorrow');
    await tap('Needs follow-up');
    expect(find.text('Custom'), findsNothing);
    await tap('Complete Consult');

    expect(sent('/save_consultation')['complete'], true);
    expect(sent('/save_consultation')['diagnosis'], 'Fever');
    expect(sent('/save_consultation')['followUpOn'], null);
    expect(sent('/create_prescription')['items'], [
      {
        'medicineName': 'Paracetamol 500 mg',
        'dosage': null,
        'frequency': null,
        'durationDays': 5,
        'instructions': null,
      },
    ]);
    expect(sent('/create_lab_order')['testIds'], [1]);
    expect(
      sent('/create_iv_recording')['medicineName'],
      'Normal saline 0.9% (NS) + KCl',
    );
    expect(
      find.text('Consult complete · Print IV slip at reception · T-042'),
      findsOneWidget,
    );
    expect(find.text('Resume · T-042'), findsOneWidget);

    await tester.pumpWidget(const SizedBox());
    container.dispose();
    await tester.pump(const Duration(seconds: 10));
  });
}
