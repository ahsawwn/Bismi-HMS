import '../consult/consult_draft.dart';
import '../ward/vitals_rules.dart';

/// The OPD form: temperature in °F (what the clinic thermometers read) and a
/// height row. Everything else is the admission form's fields. The server
/// stores °C, so [toServerVitals] converts before sending.
final opdVitalFields = <VitalField>[
  const VitalField(
    'temperatureF',
    'Temperature',
    '°F',
    low: 96.8,
    high: 100.2,
    min: 77,
    max: 113,
    decimal: true,
  ),
  for (final field in vitalFields)
    if (field.key != 'temperatureC') field,
  const VitalField(
    'heightCm',
    'Height',
    'cm',
    low: 0,
    high: 250,
    min: 20,
    max: 250,
    decimal: true,
  ),
];

/// °F → °C (two decimals, so 98.6 comes back as 98.6 on paper).
Json toServerVitals(Json values) {
  final out = Json.of(values);
  final fahrenheit = out.remove('temperatureF') as num?;
  if (fahrenheit != null) {
    out['temperatureC'] = (((fahrenheit - 32) * 5 / 9) * 100).round() / 100;
  }
  return out;
}

String _trim(num value) => value == value.roundToDouble()
    ? '${value.round()}'
    : value.toStringAsFixed(1);

/// One abnormal-vitals flag: informational only, never blocks anything.
typedef VitalsBadge = ({String label, bool critical});

/// Badges for a reading against the hospital's (settings-configurable)
/// thresholds. The doctor decides what to do; nothing here is a refusal.
List<VitalsBadge> vitalsBadges(Json v, Json thresholds) {
  num? n(String key) => v[key] as num?;
  int t(String key) => thresholds[key] as int? ?? 0;
  double f(String key) => (thresholds[key] as num?)?.toDouble() ?? 0;
  final badges = <VitalsBadge>[];

  final sys = n('bpSystolic'), dia = n('bpDiastolic');
  if (sys != null || dia != null) {
    final crisis =
        (sys != null && sys > t('bpSystolicCrisis')) ||
        (dia != null && dia > t('bpDiastolicCrisis'));
    final high =
        (sys != null && sys > t('bpSystolicMax')) ||
        (dia != null && dia > t('bpDiastolicMax'));
    if (crisis) {
      badges.add((label: 'Hypertensive crisis', critical: true));
    } else if (high) {
      badges.add((label: 'High BP', critical: false));
    }
  }

  if (n('temperatureC') case final celsius?) {
    final fahrenheit = celsius * 9 / 5 + 32;
    if (fahrenheit > f('tempFMax')) {
      badges.add((label: 'Fever', critical: true));
    } else if (fahrenheit < f('tempFMin')) {
      badges.add((label: 'Hypothermia', critical: false));
    }
  }

  if (n('pulseBpm') case final pulse?) {
    if (pulse > t('pulseMax')) {
      badges.add((label: 'Tachycardia', critical: false));
    } else if (pulse < t('pulseMin')) {
      badges.add((label: 'Bradycardia', critical: false));
    }
  }

  if (n('spo2') case final spo2?) {
    if (spo2 < t('spo2Min')) badges.add((label: 'Low oxygen', critical: true));
  }

  if (n('respiratoryRate') case final resp?) {
    if (resp > t('respMax')) badges.add((label: 'Tachypnea', critical: false));
  }

  return badges;
}

/// "BP 120/80 · Pulse 76 · Temp 98.6 °F · SpO₂ 98% · Wt 72 kg": taken readings only.
String vitalsSummary(Json v) {
  num? n(String key) => v[key] as num?;
  final celsius = n('temperatureC');
  return [
    if (n('bpSystolic') != null && n('bpDiastolic') != null)
      'BP ${n('bpSystolic')}/${n('bpDiastolic')}',
    if (n('pulseBpm') != null) 'Pulse ${n('pulseBpm')}',
    if (celsius != null) 'Temp ${_trim(celsius * 9 / 5 + 32)} °F',
    if (n('spo2') != null) 'SpO₂ ${n('spo2')}%',
    if (n('respiratoryRate') != null) 'RR ${n('respiratoryRate')}',
    if (n('bloodSugarMgdl') != null) 'BSR ${n('bloodSugarMgdl')} mg/dL',
    if (n('weightKg') != null) 'Wt ${_trim(n('weightKg')!)} kg',
    if (n('heightCm') != null) 'Ht ${_trim(n('heightCm')!)} cm',
    if (n('painScore') != null) 'Pain ${n('painScore')}/10',
  ].join(' · ');
}
