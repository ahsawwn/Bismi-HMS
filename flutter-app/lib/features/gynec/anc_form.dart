import 'package:flutter/services.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/widgets/app_messages.dart';
import '../consult/consult_draft.dart';
import 'gynec_api.dart';

const _numbers = [
  ('weightKg', 'Weight (kg)', true),
  ('bpSystolic', 'BP systolic', false),
  ('bpDiastolic', 'BP diastolic', false),
  ('fundalHeightCm', 'Fundal height (cm)', false),
  ('fetalHeartRate', 'FHR (bpm)', false),
  ('hemoglobin', 'Hb (g/dL)', true),
];
const _choices = [
  (
    'presentation',
    'Presentation',
    ['cephalic', 'breech', 'transverse', 'variable'],
  ),
  ('edema', 'Edema', ['none', 'mild', 'moderate', 'severe']),
  ('proteinuria', 'Proteinuria', ['nil', 'trace', '1+', '2+', '3+']),
  ('fetalMovement', 'Fetal movement', ['normal', 'reduced', 'absent']),
];

/// ANC readings for this consult, all optional, same rules as the desktop.
/// One row per pregnancy per visit; saving again updates it.
class AncForm extends ConsumerStatefulWidget {
  const AncForm({
    super.key,
    required this.pregnancyId,
    required this.visitId,
    required this.anc,
    required this.locked,
  });

  final int pregnancyId;
  final int visitId;
  final Json? anc;
  final bool locked;

  @override
  ConsumerState<AncForm> createState() => _AncFormState();
}

class _AncFormState extends ConsumerState<AncForm> {
  late final Json _values = {...?widget.anc};
  bool _saving = false;
  bool _dirty = false;

  void _set(String key, Object? value) => setState(() {
    _values[key] = value;
    _dirty = true;
  });

  Future<void> _save() async {
    setState(() => _saving = true);
    try {
      final input = {
        for (final (key, _, _) in _numbers) key: _values[key],
        for (final (key, _, _) in _choices) key: _values[key],
        'ultrasoundAdvised': _values['ultrasoundAdvised'] == true,
        'notes': blankToNull(_values['notes']),
      };
      await ref
          .read(gynecApiProvider)
          .recordAnc(widget.pregnancyId, widget.visitId, input);
      if (mounted) setState(() => _dirty = false);
      showMessage('ANC saved');
    } catch (error) {
      showFailure(error);
    } finally {
      if (mounted) setState(() => _saving = false);
    }
  }

  Widget _number(String key, String label, bool decimal) => TextFormField(
    initialValue: _values[key]?.toString(),
    readOnly: widget.locked,
    keyboardType: TextInputType.numberWithOptions(decimal: decimal),
    inputFormatters: [
      FilteringTextInputFormatter.allow(RegExp(decimal ? r'[0-9.]' : r'[0-9]')),
      LengthLimitingTextInputFormatter(6),
    ],
    decoration: InputDecoration(labelText: label),
    onChanged: (text) =>
        _set(key, decimal ? double.tryParse(text) : int.tryParse(text)),
  );

  Widget _choice(String key, String label, List<String> options) =>
      DropdownButtonFormField<String?>(
        initialValue: _values[key] as String?,
        decoration: InputDecoration(labelText: label),
        items: [
          const DropdownMenuItem(value: null, child: Text('—')),
          for (final option in options)
            DropdownMenuItem(value: option, child: Text(option)),
        ],
        onChanged: widget.locked ? null : (value) => _set(key, value),
      );

  @override
  Widget build(BuildContext context) => Column(
    crossAxisAlignment: CrossAxisAlignment.stretch,
    spacing: 8,
    children: [
      Text('ANC readings', style: Theme.of(context).textTheme.titleSmall),
      for (var i = 0; i < _numbers.length; i += 2)
        Row(
          spacing: 8,
          children: [
            for (final (key, label, decimal) in _numbers.skip(i).take(2))
              Expanded(child: _number(key, label, decimal)),
          ],
        ),
      for (final (key, label, options) in _choices)
        _choice(key, label, options),
      TextFormField(
        initialValue: _values['notes'] as String?,
        readOnly: widget.locked,
        maxLines: 2,
        decoration: const InputDecoration(labelText: 'ANC notes'),
        onChanged: (text) => _set('notes', text),
      ),
      SwitchListTile(
        contentPadding: EdgeInsets.zero,
        title: const Text('Ultrasound advised'),
        value: _values['ultrasoundAdvised'] == true,
        onChanged: widget.locked
            ? null
            : (value) => _set('ultrasoundAdvised', value),
      ),
      if (!widget.locked)
        FilledButton.tonal(
          onPressed: _saving || !_dirty ? null : _save,
          child: Text(
            _saving
                ? 'Saving…'
                : _dirty
                ? 'Save ANC'
                : 'ANC saved',
          ),
        ),
    ],
  );
}
