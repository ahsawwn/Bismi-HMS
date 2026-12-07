import 'package:flutter/services.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/widgets/app_messages.dart';
import '../consult/consult_draft.dart';
import 'gynec_api.dart';
import 'obstetric_section.dart';

const _scanTypes = [
  'obstetric_early',
  'obstetric_dating',
  'obstetric_anomaly',
  'obstetric_growth',
  'obstetric_doppler',
  'pelvic',
  'transvaginal',
  'follicular_study',
  'other',
];
const _obstetricNumbers = [
  ('gestationalAgeWeeks', 'GA weeks', false),
  ('gestationalAgeDays', 'GA days', false),
  ('bpdMm', 'BPD (mm)', true),
  ('hcMm', 'HC (mm)', true),
  ('acMm', 'AC (mm)', true),
  ('flMm', 'FL (mm)', true),
  ('efwGrams', 'EFW (g)', false),
  ('afiCm', 'AFI (cm)', true),
  ('fetalHeartRate', 'FHR (bpm)', false),
  ('numberOfFetuses', 'Fetuses', false),
];

/// Full-screen ultrasound report, same fields and rules as the desktop dialog.
/// Save a draft any time; signing locks it (reopening is done on the desktop).
/// Images are attached on the desktop; phones never print.
class UltrasoundScreen extends ConsumerStatefulWidget {
  const UltrasoundScreen({
    super.key,
    required this.patientId,
    required this.visitId,
    required this.pregnancy,
    this.report,
  });

  final int patientId;
  final int visitId;
  final Json? pregnancy;
  final Json? report;

  @override
  ConsumerState<UltrasoundScreen> createState() => _UltrasoundScreenState();
}

class _UltrasoundScreenState extends ConsumerState<UltrasoundScreen> {
  late Json _values = {
    'scanType': widget.pregnancy == null ? 'pelvic' : 'obstetric_dating',
    'numberOfFetuses': 1,
    'freeFluid': false,
    ...?widget.report,
  };
  bool _busy = false;

  int? get _id => _values['id'] as int?;
  bool get _signed => _values['signedAt'] != null;
  bool get _obstetric =>
      (_values['scanType'] as String).startsWith('obstetric_');

  Json get _input => {
    for (final key in const [
      'scanType',
      'referralReason',
      'placentaPosition',
      'placentaGrade',
      'fetalPresentation',
      'uterusSize',
      'ovariesFindings',
      'findings',
      'impression',
      'freeFluid',
    ])
      key: _values[key] is String ? blankToNull(_values[key]) : _values[key],
    for (final (key, _, _) in _obstetricNumbers) key: _values[key],
    'patientId': widget.patientId,
    'visitId': widget.visitId,
    'pregnancyId': _obstetric
        ? (widget.pregnancy?['id'] ?? _values['pregnancyId'])
        : null,
  };

  Future<void> _run(
    Future<Json> Function(GynecApi api) action,
    String done,
  ) async {
    FocusManager.instance.primaryFocus?.unfocus();
    setState(() => _busy = true);
    try {
      final saved = await action(ref.read(gynecApiProvider));
      if (mounted) setState(() => _values = saved);
      showMessage(done);
    } catch (error) {
      showFailure(error);
    } finally {
      if (mounted) setState(() => _busy = false);
    }
  }

  Future<Json> _persist(GynecApi api) => _id == null
      ? api.createUltrasound(_input)
      : api.updateUltrasound(_id!, _input);

  Widget _text(String key, String label, {int lines = 1}) => TextFormField(
    initialValue: _values[key] as String?,
    readOnly: _signed,
    maxLines: lines,
    decoration: InputDecoration(labelText: label),
    onChanged: (text) => _values[key] = text,
  );

  Widget _number(String key, String label, bool decimal) => TextFormField(
    initialValue: _values[key]?.toString(),
    readOnly: _signed,
    keyboardType: TextInputType.numberWithOptions(decimal: decimal),
    inputFormatters: [
      FilteringTextInputFormatter.allow(RegExp(decimal ? r'[0-9.]' : r'[0-9]')),
    ],
    decoration: InputDecoration(labelText: label),
    onChanged: (text) =>
        _values[key] = decimal ? double.tryParse(text) : int.tryParse(text),
  );

  @override
  Widget build(BuildContext context) {
    final pregnancy = widget.pregnancy;
    return Scaffold(
      appBar: AppBar(
        title: Text(_signed ? 'Ultrasound (signed)' : 'Ultrasound report'),
      ),
      body: ListView(
        padding: const EdgeInsets.fromLTRB(16, 16, 16, 96),
        children: [
          DropdownButtonFormField<String>(
            initialValue: _values['scanType'] as String,
            decoration: const InputDecoration(labelText: 'Scan type'),
            items: [
              for (final t in _scanTypes)
                DropdownMenuItem(value: t, child: Text(scanLabel(t))),
            ],
            onChanged: _signed
                ? null
                : (v) => setState(() => _values['scanType'] = v),
          ),
          const SizedBox(height: 8),
          Text(
            _obstetric
                ? (pregnancy == null
                      ? 'No active pregnancy: choose a pelvic scan'
                      : pregnancyLine(pregnancy))
                : 'Non-obstetric',
          ),
          const SizedBox(height: 8),
          _text('referralReason', 'Referral reason'),
          if (_obstetric) ...[
            for (var i = 0; i < _obstetricNumbers.length; i += 2)
              Row(
                spacing: 8,
                children: [
                  for (final (key, label, decimal)
                      in _obstetricNumbers.skip(i).take(2))
                    Expanded(child: _number(key, label, decimal)),
                ],
              ),
            _text('placentaPosition', 'Placenta position'),
            _text('placentaGrade', 'Placenta grade (0, I, II, III)'),
            _text('fetalPresentation', 'Presentation'),
          ] else ...[
            _text('uterusSize', 'Uterus size'),
            _text('ovariesFindings', 'Ovaries', lines: 2),
            SwitchListTile(
              contentPadding: EdgeInsets.zero,
              title: const Text('Free fluid seen'),
              value: _values['freeFluid'] == true,
              onChanged: _signed
                  ? null
                  : (v) => setState(() => _values['freeFluid'] = v),
            ),
          ],
          _text('findings', 'Findings', lines: 4),
          _text('impression', 'Impression', lines: 2),
        ],
      ),
      bottomNavigationBar: _signed
          ? null
          : SafeArea(
              child: Padding(
                padding: const EdgeInsets.all(12),
                child: Row(
                  spacing: 8,
                  children: [
                    Expanded(
                      child: OutlinedButton(
                        onPressed: _busy
                            ? null
                            : () => _run(_persist, 'Draft saved'),
                        child: const Text('Save draft'),
                      ),
                    ),
                    Expanded(
                      child: FilledButton(
                        onPressed: _busy
                            ? null
                            : () => _run(
                                (api) async => api.signUltrasound(
                                  (await _persist(api))['id'] as int,
                                ),
                                'Signed and locked',
                              ),
                        child: const Text('Sign'),
                      ),
                    ),
                  ],
                ),
              ),
            ),
    );
  }
}
