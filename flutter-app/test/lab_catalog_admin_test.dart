import 'package:bismi_staff/features/lab/tests/formula_field.dart';
import 'package:bismi_staff/features/lab/tests/ranges_section.dart';
import 'package:bismi_staff/features/lab/tests/test_form_state.dart';
import 'package:flutter_test/flutter_test.dart';

void main() {
  test('formula dependencies read like the server: upper case, no repeats', () {
    expect(formulaDependencies('({{hct}} / {{ RBC }}) * 10 + {{HCT}}'), [
      'HCT',
      'RBC',
    ]);
    expect(formulaDependencies('42'), isEmpty);
  });

  test('range text', () {
    expect(
      rangeValues({'minValue': 13, 'maxValue': 17.5, 'unit': 'g/dL'}),
      '13–17.5 g/dL',
    );
    expect(rangeValues({'maxValue': 200}), '< 200');
    expect(
      rangeValues({'textRange': 'Negative|Positive'}),
      'Negative / Positive',
    );
    expect(
      rangeAudience({
        'gender': 'male',
        'ageMinMonths': 216,
        'ageMaxMonths': 720,
      }),
      'Male · 18–60 y',
    );
    expect(rangeAudience({}), 'Anyone');
  });

  test(
    'form input keeps the stored category spelling and drops an off formula',
    () {
      final form = TestFormState()
        ..name.text = ' Hemoglobin '
        ..code.text = 'hb'
        ..formula.text = '{{X}}'
        ..category = 'Hematology';
      final input = form.toInput({
        'id': 1,
        'name': 'Hb',
        'category': 'haematology',
        'active': true,
      }, const []);
      expect(input['name'], 'Hemoglobin');
      expect(input['code'], 'HB');
      expect(input['category'], 'haematology');
      expect(input['formula'], isNull);
      expect(input.containsKey('pricePaise'), isFalse);
      form.dispose();
    },
  );
}
