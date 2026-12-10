import 'package:bismi_staff/features/opd_vitals/opd_vitals_rules.dart';
import 'package:bismi_staff/features/opd_vitals/opd_vitals_screen.dart';
import 'package:flutter_test/flutter_test.dart';

void main() {
  test('OPD temperature is typed in °F and sent in °C', () {
    final sent = toServerVitals({'temperatureF': 98.6, 'pulseBpm': 76});
    expect(sent.containsKey('temperatureF'), isFalse);
    expect(sent['temperatureC'], 37.0);
    expect(sent['pulseBpm'], 76);
    expect(
      toServerVitals({'pulseBpm': 80}).containsKey('temperatureC'),
      isFalse,
    );
  });

  test('summary shows only the readings taken', () {
    expect(
      vitalsSummary({
        'bpSystolic': 120,
        'bpDiastolic': 80,
        'pulseBpm': 76,
        'temperatureC': 37.0,
        'spo2': 98,
        'weightKg': 72.0,
      }),
      'BP 120/80 · Pulse 76 · Temp 98.6 °F · SpO₂ 98% · Wt 72 kg',
    );
    expect(vitalsSummary({'pulseBpm': 90}), 'Pulse 90');
  });

  test(
    'OPD form keeps every admission field, °F instead of °C, plus height',
    () {
      final keys = opdVitalFields.map((field) => field.key).toList();
      expect(keys.first, 'temperatureF');
      expect(keys, isNot(contains('temperatureC')));
      expect(keys.last, 'heightCm');
    },
  );

  test('search matches name or token', () {
    final rows = [
      {'patientName': 'Ali Raza', 'tokenLabel': 'T-004'},
      {'patientName': 'Sana Khan', 'tokenLabel': null},
    ];
    expect(filterOpdQueue(rows, 'ali').length, 1);
    expect(filterOpdQueue(rows, 't-004').single['patientName'], 'Ali Raza');
    expect(filterOpdQueue(rows, '  ').length, 2);
  });
}
