import 'package:bismi_staff/features/lab_walkin/lab_walkin_api.dart';
import 'package:flutter_test/flutter_test.dart';

void main() {
  test('intake input is money-free and sorted, without allowSharedPhone on the patient', () {
    final input = intakeInput(
      patient: {'name': 'Ali', 'allowSharedPhone': true},
      tests: {9, 2},
      profiles: {4},
      notes: '  ',
    );
    expect(input['patient'], {'name': 'Ali'});
    expect(input['testIds'], [2, 9]);
    expect(input['profileIds'], [4]);
    expect(input['notes'], isNull);
    expect(input['allowSharedPhone'], false);
    expect(input['existingPatientId'], isNull);
    expect(input.keys.any((k) => k.toLowerCase().contains('paise')), isFalse);
  });

  test('a same-person answer carries the existing record id', () {
    final input = intakeInput(
      patient: const {},
      tests: {1},
      profiles: const {},
      existingPatientId: 7,
    );
    expect(input['existingPatientId'], 7);
  });
}
