import '../../shared/time.dart';
import '../consult/consult_draft.dart';

/// How overdue a patient's vitals are.
enum VitalsDue { ok, soon, overdue }

/// Under 2 h ok, 2-4 h soon (amber), over 4 h or never overdue (red).
VitalsDue vitalsDue(String? lastVitalsAt, {DateTime? now}) {
  final at = lastVitalsAt == null ? null : parseServerTime(lastVitalsAt);
  if (at == null) return VitalsDue.overdue;
  final minutes = (now ?? DateTime.now()).difference(at).inMinutes;
  if (minutes < 120) return VitalsDue.ok;
  if (minutes <= 240) return VitalsDue.soon;
  return VitalsDue.overdue;
}

/// "Just now", "45 min ago", "3 h ago", "No vitals yet".
String lastVitalsText(String? lastVitalsAt, {DateTime? now}) {
  final at = lastVitalsAt == null ? null : parseServerTime(lastVitalsAt);
  if (at == null) return 'No vitals yet';
  final minutes = (now ?? DateTime.now()).difference(at).inMinutes;
  if (minutes < 1) return 'Just now';
  if (minutes < 60) return '$minutes min ago';
  final hours = minutes ~/ 60;
  if (hours < 48) return '$hours h ago';
  return '${hours ~/ 24} days ago';
}

/// One measurable field of the vitals form.
class VitalField {
  const VitalField(
    this.key,
    this.label,
    this.unit, {
    required this.low,
    required this.high,
    required this.min,
    required this.max,
    this.decimal = false,
  });

  final String key, label, unit;

  /// Clinical range: outside it the reading is flagged (never blocked).
  final num low, high;

  /// Physical range: outside it the server refuses the value.
  final num min, max;
  final bool decimal;

  bool isAbnormal(num? value) => value != null && (value < low || value > high);

  bool isImpossible(num? value) =>
      value != null && (value < min || value > max);
}

const vitalFields = [
  VitalField(
    'temperatureC',
    'Temperature',
    '°C',
    low: 36,
    high: 37.9,
    min: 25,
    max: 45,
    decimal: true,
  ),
  VitalField('pulseBpm', 'Pulse', 'bpm', low: 60, high: 100, min: 20, max: 250),
  VitalField(
    'bpSystolic',
    'BP systolic',
    'mmHg',
    low: 90,
    high: 140,
    min: 40,
    max: 300,
  ),
  VitalField(
    'bpDiastolic',
    'BP diastolic',
    'mmHg',
    low: 60,
    high: 90,
    min: 20,
    max: 200,
  ),
  VitalField('spo2', 'SpO₂', '%', low: 94, high: 100, min: 50, max: 100),
  VitalField(
    'respiratoryRate',
    'Resp. rate',
    '/min',
    low: 12,
    high: 20,
    min: 4,
    max: 80,
  ),
  VitalField(
    'bloodSugarMgdl',
    'Blood sugar',
    'mg/dL',
    low: 70,
    high: 180,
    min: 10,
    max: 1000,
  ),
  VitalField(
    'weightKg',
    'Weight',
    'kg',
    low: 0,
    high: 400,
    min: 0.3,
    max: 400,
    decimal: true,
  ),
  VitalField(
    'painScore',
    'Pain score',
    '/10',
    low: 0,
    high: 6,
    min: 0,
    max: 10,
  ),
];

VitalField fieldFor(String key) => vitalFields.firstWhere((f) => f.key == key);

/// A reading as shown on the timeline.
typedef Reading = ({String label, String value, bool abnormal});

List<Reading> readingsOf(Json vitals) {
  num? n(String key) => vitals[key] as num?;
  final out = <Reading>[];
  void add(String key, String label, String unit) {
    final value = n(key);
    if (value == null) return;
    out.add((
      label: label,
      value: '$value$unit',
      abnormal: fieldFor(key).isAbnormal(value),
    ));
  }

  add('temperatureC', 'Temp', ' °C');
  add('pulseBpm', 'Pulse', '');
  if (n('bpSystolic') case final sys?) {
    final dia = n('bpDiastolic');
    out.add((
      label: 'BP',
      value: '$sys/${dia ?? '-'}',
      abnormal:
          fieldFor('bpSystolic').isAbnormal(sys) ||
          fieldFor('bpDiastolic').isAbnormal(dia),
    ));
  }
  add('spo2', 'SpO₂', '%');
  add('respiratoryRate', 'RR', '');
  add('bloodSugarMgdl', 'Sugar', '');
  add('weightKg', 'Wt', ' kg');
  add('painScore', 'Pain', '/10');
  return out;
}
