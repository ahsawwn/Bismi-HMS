import 'package:bismi_staff/features/patients/patients_api.dart';
import 'package:bismi_staff/features/permissions/permissions.dart';
import 'package:bismi_staff/features/registration/new_patient_fab.dart';
import 'package:bismi_staff/features/registration/new_visit_screen.dart';
import 'package:bismi_staff/features/registration/registration_api.dart';
import 'package:bismi_staff/features/registration/registration_logic.dart';
import 'package:bismi_staff/shared/api/api_exception.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

typedef Json = Map<String, dynamic>;

class FakeRegistrationApi implements RegistrationApi {
  FakeRegistrationApi({this.offline = false});

  final bool offline;
  final created = <Map<String, Object?>>[];

  @override
  Future<Json> createVisit({
    required int patientId,
    required int doctorId,
    String? notes,
    String? relation,
    bool allowSecondVisit = false,
  }) async {
    if (offline) throw const NetworkException();
    created.add({
      'patientId': patientId,
      'doctorId': doctorId,
      'relation': relation,
    });
    return {
      'visit': {'id': 9, 'patientId': patientId, 'totalPaise': 0},
      'token': {
        'tokenLabel': 'T-042',
        'patientName': 'Ayesha Khan',
        'doctorName': 'Dr Ahmed',
      },
      'patientRelation': relation,
    };
  }

  @override
  dynamic noSuchMethod(Invocation invocation) => super.noSuchMethod(invocation);
}

const _doctor = {
  'id': 3,
  'name': 'Dr Ahmed Raza',
  'specialty': 'General Medicine',
  'defaultFeePaise': 50000,
};

Widget _visitApp(FakeRegistrationApi api, {Json? shift}) => ProviderScope(
  overrides: [
    registrationApiProvider.overrideWithValue(api),
    myShiftProvider.overrideWith((ref) async => shift),
    onDutyDoctorsProvider.overrideWith((ref) async => [_doctor]),
    patientLookupProvider(1).overrideWith(
      (ref) async => {
        'patient': {'id': 1, 'name': 'Ayesha Khan', 'phone': '0300-1234567'},
      },
    ),
  ],
  child: const MaterialApp(home: NewVisitScreen(patientId: 1)),
);

const _activeShift = {
  'id': 4,
  'own': true,
  'state': 'active',
  'shiftType': 'morning',
  'businessDate': '2026-12-09',
};

void main() {
  test('CNIC and phone are formatted as typed', () {
    expect(formatCnic('3520212345671'), '35202-1234567-1');
    expect(formatCnic('35202123'), '35202-123');
    expect(formatCnic('35202-1234567-19999'), '35202-1234567-1');
    expect(formatPhone('03001234567'), '0300-1234567');
    expect(formatPhone('030'), '030');
    expect(isPakistaniMobile('0300-1234567'), isTrue);
    expect(isPakistaniMobile('0421234567'), isFalse);
    expect(isCompleteCnic('35202-1234567-1'), isTrue);
  });

  test(
    'a walk-in sends the desktop reason and age, never both age and DOB',
    () {
      final walkIn = patientInput(
        name: ' Bilal ',
        cnic: null,
        phone: '03001234567',
        gender: 'male',
        ageYears: 40,
      );
      expect(walkIn['cnicReason'], walkInReason);
      expect(walkIn['phone'], '0300-1234567');
      expect(walkIn['name'], 'Bilal');
      final dob = patientInput(
        name: 'Sara',
        cnic: '35202-1234567-1',
        phone: '03001234567',
        gender: 'female',
        ageYears: 30,
        dateOfBirth: '1996-01-01',
      );
      expect(dob['cnicReason'], isNull);
      expect(dob['ageYears'], isNull);
    },
  );

  test('registration never pretends to work offline', () {
    expect(
      registrationErrorText(const NetworkException()),
      offlineRegistrationText,
    );
    expect(
      registrationErrorText(const ApiException('PERMISSION_DENIED', 'x')),
      noPatientPermissionText,
    );
  });

  test('a visit needs the user\'s own running shift', () {
    expect(shiftBlocker(null), 'Open a shift on desktop first.');
    expect(shiftBlocker({..._activeShift, 'own': false}), isNotNull);
    expect(
      shiftBlocker({..._activeShift, 'state': 'paused'}),
      contains('paused'),
    );
    expect(shiftBlocker(_activeShift), isNull);
  });

  testWidgets('no shift blocks the visit form', (tester) async {
    await tester.pumpWidget(_visitApp(FakeRegistrationApi()));
    await tester.pumpAndSettle();
    expect(find.text('Open a shift on desktop first.'), findsOneWidget);
    expect(find.text('Dr Ahmed Raza'), findsNothing);
  });

  testWidgets('pick a doctor, create, and the token shows large', (
    tester,
  ) async {
    final api = FakeRegistrationApi();
    await tester.pumpWidget(_visitApp(api, shift: _activeShift));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Dr Ahmed Raza'));
    await tester.pump();
    await tester.tap(find.text('Child'));
    await tester.pump();
    await tester.tap(find.text('Create visit + token'));
    await tester.pumpAndSettle();
    expect(api.created.single, {
      'patientId': 1,
      'doctorId': 3,
      'relation': 'child',
    });
    expect(find.byKey(const Key('token-label')), findsOneWidget);
    expect(find.text('T-042'), findsOneWidget);
    expect(find.text('Dr Ahmed · Rs 500.00'), findsOneWidget);
    expect(
      find.text(
        'Show this number to the patient. Print the slip at the reception desk.',
      ),
      findsOneWidget,
    );
  });

  testWidgets('offline keeps the form and creates nothing', (tester) async {
    final api = FakeRegistrationApi(offline: true);
    await tester.pumpWidget(_visitApp(api, shift: _activeShift));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Dr Ahmed Raza'));
    await tester.pump();
    await tester.tap(find.text('Create visit + token'));
    await tester.pumpAndSettle();
    expect(find.text('T-042'), findsNothing);
    expect(find.text('Create visit + token'), findsOneWidget);
  });

  testWidgets('New Patient FAB is hidden without edit_patients', (
    tester,
  ) async {
    Widget app(Set<String> effective) => ProviderScope(
      key: ValueKey(effective.join()),
      overrides: [
        myPermissionsProvider.overrideWith(
          (ref) async => MyPermissions(
            isAdmin: false,
            effective: effective,
            grants: const {},
            catalogue: const [],
          ),
        ),
      ],
      child: const MaterialApp(
        home: Scaffold(floatingActionButton: NewPatientFab()),
      ),
    );
    await tester.pumpWidget(app({'view_patients'}));
    await tester.pumpAndSettle();
    expect(find.text('New Patient'), findsNothing);
    await tester.pumpWidget(app({'edit_patients'}));
    await tester.pumpAndSettle();
    expect(find.text('New Patient'), findsOneWidget);
  });
}
