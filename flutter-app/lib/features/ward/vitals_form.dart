import 'dart:async';

import 'package:flutter/services.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/widgets/app_messages.dart';
import '../../shared/widgets/sticky_action_bar.dart';
import '../consult/consult_draft.dart';
import 'vital_input.dart';
import 'vitals_rules.dart';
import 'ward_api.dart';

/// Saves the readings (keyed like the fields) and refreshes what shows them.
typedef VitalsSubmit = Future<void> Function(WidgetRef ref, Json values);

Future<void> showVitalsForm(BuildContext context, int admissionId) =>
    showVitalsSheet(
      context,
      VitalsForm(
        onSubmit: (ref, values) async {
          await ref.read(wardApiProvider).recordVitals(admissionId, values);
          refreshAdmission(ref, admissionId);
        },
      ),
    );

/// Full height: a complex form gets the whole screen.
Future<void> showVitalsSheet(BuildContext context, VitalsForm form) =>
    showModalBottomSheet<void>(
      context: context,
      isScrollControlled: true,
      useSafeArea: true,
      showDragHandle: false,
      builder: (_) => FractionallySizedBox(heightFactor: 1, child: form),
    );

/// Every field optional, at least one reading required. Unusual values only
/// warn (amber); impossible ones are refused before sending. Admission vitals
/// use [vitalFields]; OPD passes its own list (°F, height).
class VitalsForm extends ConsumerStatefulWidget {
  const VitalsForm({
    super.key,
    required this.onSubmit,
    this.fields = vitalFields,
    this.title = 'Record vitals',
  });

  final VitalsSubmit onSubmit;
  final List<VitalField> fields;
  final String title;

  @override
  ConsumerState<VitalsForm> createState() => _VitalsFormState();
}

class _VitalsFormState extends ConsumerState<VitalsForm> {
  late final _fields = {
    for (final f in widget.fields) f.key: TextEditingController(),
  };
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
    unawaited(HapticFeedback.lightImpact());
    final values = <String, Object?>{};
    for (final field in widget.fields) {
      final value = _value(field);
      if (_fields[field.key]!.text.trim().isNotEmpty && value == null) {
        return setState(() => _error = '${field.label}: enter a number');
      }
      if (field.isImpossible(value)) {
        return setState(
          () => _error =
              '${field.label} must be ${field.min}–${field.max} ${field.unit}',
        );
      }
      if (value != null) values[field.key] = value;
    }
    if (values.isEmpty) {
      return setState(() => _error = 'Enter at least one reading');
    }
    if (values.containsKey('bpSystolic') != values.containsKey('bpDiastolic')) {
      return setState(() => _error = 'Enter both systolic and diastolic BP');
    }
    values['notes'] = blankToNull(_notes.text);
    setState(() {
      _saving = true;
      _error = null;
    });
    try {
      await widget.onSubmit(ref, values);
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
    // The whole sheet sits above the keyboard, so the save bar stays visible.
    return Padding(
      padding: EdgeInsets.only(bottom: MediaQuery.viewInsetsOf(context).bottom),
      child: Column(
        children: [
          Padding(
            padding: const EdgeInsets.fromLTRB(16, 8, 4, 0),
            child: Row(
              children: [
                Expanded(
                  child: Text(
                    widget.title,
                    style: Theme.of(context).textTheme.titleLarge,
                  ),
                ),
                // Reachable with the keyboard up, when the bar may be hidden.
                IconButton(
                  tooltip: 'Save vitals',
                  color: scheme.primary,
                  onPressed: _saving ? null : _save,
                  icon: const Icon(Icons.check),
                ),
                IconButton(
                  tooltip: 'Close',
                  onPressed: _saving ? null : () => Navigator.of(context).pop(),
                  icon: const Icon(Icons.close),
                ),
              ],
            ),
          ),
          Expanded(
            child: ListView(
              // Room below the last field so it can scroll clear of the bar.
              padding: const EdgeInsets.fromLTRB(16, 8, 16, 80),
              children: [
                // One full-width row per reading.
                for (final field in widget.fields)
                  Padding(
                    padding: const EdgeInsets.only(bottom: 4),
                    child: VitalInput(
                      field: field,
                      controller: _fields[field.key]!,
                      value: _value(field),
                      onChanged: () => setState(() {}),
                    ),
                  ),
                TextField(
                  controller: _notes,
                  maxLength: 500,
                  minLines: 3,
                  maxLines: 5,
                  decoration: const InputDecoration(
                    labelText: 'Notes (optional)',
                    alignLabelWithHint: true,
                  ),
                ),
                if (_error != null)
                  Text(
                    _error!,
                    style: TextStyle(color: scheme.error, fontSize: 12),
                  ),
              ],
            ),
          ),
          StickyActionBar(
            child: FilledButton.icon(
              onPressed: _saving ? null : _save,
              icon: _saving
                  ? const SizedBox.square(
                      dimension: 18,
                      child: CircularProgressIndicator(strokeWidth: 2),
                    )
                  : const Icon(Icons.save_outlined),
              label: const Text('Save vitals'),
            ),
          ),
        ],
      ),
    );
  }
}
