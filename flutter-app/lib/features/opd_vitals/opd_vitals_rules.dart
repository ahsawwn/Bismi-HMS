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
