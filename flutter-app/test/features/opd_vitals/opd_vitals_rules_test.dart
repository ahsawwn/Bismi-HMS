import 'package:bismi_staff/features/opd_vitals/opd_vitals_rules.dart';
import 'package:flutter_test/flutter_test.dart';

void main() {
  // Defaults mirror settings_service::vitals_thresholds on the server.
  final thresholds = {
    'bpSystolicMax': 140,
    'bpSystolicCrisis': 180,
    'bpDiastolicMax': 90,
    'bpDiastolicCrisis': 120,
    'tempFMax': 100.4,
    'tempFMin': 96.0,
    'pulseMax': 100,
    'pulseMin': 60,
    'spo2Min': 94,
    'respMax': 20,
  };

  test('flags BP 145/95, pulse 110, temp 100.8°F, SpO2 92, resp 22', () {
    // 100.8°F = 38.2...°C — what the server would store.
    final vitals = {
      'bpSystolic': 145,
      'bpDiastolic': 95,
      'pulseBpm': 110,
      'temperatureC': (100.8 - 32) * 5 / 9,
      'spo2': 92,
      'respiratoryRate': 22,
      'weightKg': 68,
    };

    final badges = vitalsBadges(vitals, thresholds).map((b) => b.label).toSet();

    expect(badges, {'High BP', 'Tachycardia', 'Fever', 'Low oxygen', 'Tachypnea'});
    expect(
      vitalsBadges(vitals, thresholds).singleWhere((b) => b.label == 'Fever').critical,
      isTrue,
    );
    expect(
      vitalsBadges(vitals, thresholds).singleWhere((b) => b.label == 'High BP').critical,
      isFalse,
    );
  });

  test('crisis-level BP replaces the plain High BP badge', () {
    final vitals = {'bpSystolic': 190, 'bpDiastolic': 100};
    final badges = vitalsBadges(vitals, thresholds);
    expect(badges.map((b) => b.label), ['Hypertensive crisis']);
    expect(badges.single.critical, isTrue);
  });

  test('normal reading has no badges', () {
    final vitals = {
      'bpSystolic': 118,
      'bpDiastolic': 76,
      'pulseBpm': 72,
      'temperatureC': 37.0,
      'spo2': 98,
      'respiratoryRate': 16,
    };
    expect(vitalsBadges(vitals, thresholds), isEmpty);
  });

  test('vitalsSummary prints temperature in Fahrenheit', () {
    expect(
      vitalsSummary({'bpSystolic': 120, 'bpDiastolic': 80, 'temperatureC': 37.0}),
      'BP 120/80 · Temp 98.6 °F',
    );
  });
}
