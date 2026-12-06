import 'package:flutter/services.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/theme/app_theme.dart';
import '../../shared/widgets/app_messages.dart';
import '../consult/consult_draft.dart';
import 'vitals_rules.dart';
import 'ward_api.dart';

Future<void> showVitalsForm(BuildContext context, int admissionId) =>
    showModalBottomSheet<void>(
      context: context,
      isScrollControlled: true,
      useSafeArea: true,
      builder: (_) => VitalsForm(admissionId: admissionId),
    );

/// Every field optional, at least one reading required. Unusual values only
/// warn (amber); impossible ones are refused before sending.
class VitalsForm extends ConsumerStatefulWidget {
  const VitalsForm({super.key, required this.admissionId});

  final int admissionId;

  @override
  ConsumerState<VitalsForm> createState() => _VitalsFormState();
}

class _VitalsFormState extends ConsumerState<VitalsForm> {
  final _fields = {for (final f in vitalFields) f.key: TextEditingController()};
  final _notes = TextEditingController();
  bool _saving = false;
  String? _error;

  @override
  void dispose() {
    for (final controller in [..._fields.values, _notes]) {
      controller.dispose();
    }
    super.dispose();
  }

  num? _value(VitalField field) {
    final text = _fields[field.key]!.text.trim();
    if (text.isEmpty) return null;
    return field.decimal ? double.tryParse(text) : int.tryParse(text);
  }

  Future<void> _save() async {
    final values = <String, Object?>{};
    for (final field in vitalFields) {
      final value = _value(field);
      if (_fields[field.key]!.text.trim().isNotEmpty && value == null) {
        return setState(() => _error = '${field.label}: enter a number');
      }
      if (field.isImpossible(value)) {
        return setState(() => _error = '${field.label} must be ${field.min}–${field.max} ${field.unit}');
      }
      if (value != null) values[field.key] = value;
    }
    if (values.isEmpty) return setState(() => _error = 'Enter at least one reading');
    if (values.containsKey('bpSystolic') != values.containsKey('bpDiastolic')) {
      return setState(() => _error = 'Enter both systolic and diastolic BP');
    }
    values['notes'] = blankToNull(_notes.text);
    setState(() {
      _saving = true;
      _error = null;
    });
    try {
      await ref.read(wardApiProvider).recordVitals(widget.admissionId, values);
      refreshAdmission(ref, widget.admissionId);
      showMessage('Vitals saved');
      if (mounted) Navigator.of(context).pop();
    } catch (error) {
      showFailure(error);
      if (mounted) setState(() => _saving = false);
    }
  }

  @override
  Widget build(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
    return Padding(
      padding: EdgeInsets.only(bottom: MediaQuery.viewInsetsOf(context).bottom),
      child: ListView(
        shrinkWrap: true,
        padding: const EdgeInsets.all(16),
        children: [
          Text('Record vitals', style: Theme.of(context).textTheme.titleLarge),
          const SizedBox(height: 12),
          Wrap(
            spacing: 12,
            runSpacing: 4,
            children: [
              for (final field in vitalFields)
                SizedBox(width: 160, child: _field(field)),
            ],
          ),
          TextField(
            controller: _notes,
            maxLength: 500,
            maxLines: 2,
            decoration: const InputDecoration(labelText: 'Notes (optional)'),
          ),
          if (_error != null)
            Padding(
              padding: const EdgeInsets.only(bottom: 8),
              child: Text(_error!, style: TextStyle(color: scheme.error)),
            ),
          FilledButton.icon(
            onPressed: _saving ? null : _save,
            icon: _saving
                ? const SizedBox.square(dimension: 18, child: CircularProgressIndicator(strokeWidth: 2))
                : const Icon(Icons.save_outlined),
            label: const Text('Save vitals'),
          ),
        ],
      ),
    );
  }

  Widget _field(VitalField field) {
    final value = _value(field);
    final warn = field.isAbnormal(value) && !field.isImpossible(value);
    return TextField(
      controller: _fields[field.key],
      onChanged: (_) => setState(() {}),
      keyboardType: TextInputType.numberWithOptions(decimal: field.decimal),
      inputFormatters: [
        FilteringTextInputFormatter.allow(RegExp(field.decimal ? r'[0-9.]' : r'[0-9]')),
      ],
      decoration: InputDecoration(
        labelText: field.label,
        suffixText: field.unit,
        helperText: warn ? 'Outside ${field.low}–${field.high}' : ' ',
        helperStyle: warn ? const TextStyle(color: warningColor, fontWeight: FontWeight.w600) : null,
      ),
    );
  }
}
