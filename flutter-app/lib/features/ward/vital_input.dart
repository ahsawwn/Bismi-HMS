import 'package:flutter/services.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/theme/app_theme.dart';
import 'vitals_rules.dart';

/// One reading of the vitals form, coloured by where the value falls.
class VitalInput extends StatelessWidget {
  const VitalInput({
    super.key,
    required this.field,
    required this.controller,
    required this.value,
    required this.onChanged,
  });

  final VitalField field;
  final TextEditingController controller;
  final num? value;
  final VoidCallback onChanged;

  @override
  Widget build(BuildContext context) {
    final impossible = field.isImpossible(value);
    final warn = field.isAbnormal(value) && !impossible;
    // Visual only: green in range, amber outside the clinical range, red for
    // a reading that cannot be real. Saving rules live in vitals_rules.dart.
    final tone = value == null
        ? null
        : impossible
        ? StatusTone.danger
        : warn
        ? StatusTone.warning
        : StatusTone.success;
    final note = impossible
        ? 'Not a possible reading'
        : warn
        ? 'Outside ${field.low}–${field.high}'
        : ' ';
    final dark = Theme.of(context).brightness == Brightness.dark;
    final noteColor = impossible
        ? Theme.of(context).colorScheme.error
        : dark
        ? StatusTone.warning
        : warningColor;
    return TextField(
      controller: controller,
      onChanged: (_) => onChanged(),
      keyboardType: TextInputType.numberWithOptions(decimal: field.decimal),
      inputFormatters: [
        FilteringTextInputFormatter.allow(
          RegExp(field.decimal ? r'[0-9.]' : r'[0-9]'),
        ),
      ],
      style: const TextStyle(fontSize: 16, fontFeatures: AppText.tabular),
      decoration: InputDecoration(
        labelText: field.label,
        suffixText: field.unit,
        enabledBorder: tone == null
            ? null
            : OutlineInputBorder(
                borderRadius: BorderRadius.circular(radiusInput),
                borderSide: BorderSide(color: tone, width: 1.5),
              ),
        helperText: note,
        helperStyle: warn || impossible
            ? TextStyle(color: noteColor, fontWeight: FontWeight.w600)
            : null,
      ),
    );
  }
}
