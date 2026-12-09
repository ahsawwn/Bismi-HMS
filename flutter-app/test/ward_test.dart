import 'package:bismi_staff/features/ward/vitals_rules.dart';
import 'package:bismi_staff/features/ward/ward_patients_screen.dart';
import 'package:flutter_test/flutter_test.dart';

String ago(Duration d) {
  final at = DateTime.now().toUtc().subtract(d);
  return at.toIso8601String().substring(0, 19).replaceFirst('T', ' ');
}

void main() {
  test('vitals age: ok under 2 h, amber 2-4 h, red over 4 h or never', () {
    expect(vitalsDue(ago(const Duration(minutes: 30))), VitalsDue.ok);
    expect(vitalsDue(ago(const Duration(hours: 3))), VitalsDue.soon);
    expect(vitalsDue(ago(const Duration(hours: 5))), VitalsDue.overdue);
    expect(vitalsDue(null), VitalsDue.overdue);
    expect(lastVitalsText(ago(Duration.zero)), 'Just now');
    expect(
      lastVitalsText(ago(const Duration(hours: 3, minutes: 5))),
      '3 h ago',
    );
    expect(lastVitalsText(null), 'No vitals yet');
  });

  test('temp 38.5 and pulse 115 are flagged, normal readings are not', () {
    final readings = readingsOf({
      'temperatureC': 38.5,
      'pulseBpm': 115,
      'spo2': 98,
    });
    expect(readings.map((r) => (r.label, r.abnormal)), [
      ('Temp', true),
      ('Pulse', true),
      ('SpO₂', false),
    ]);
    expect(fieldFor('pulseBpm').isImpossible(400), isTrue);
  });

  test('needs-vitals-first puts never-recorded, then oldest, on top', () {
    final rows = [
      {'admissionId': 1, 'lastVitalsAt': ago(const Duration(minutes: 10))},
      {'admissionId': 2, 'lastVitalsAt': null},
      {'admissionId': 3, 'lastVitalsAt': ago(const Duration(hours: 6))},
    ];
    expect(sortByVitalsDue(rows).map((r) => r['admissionId']), [2, 3, 1]);
  });
}
