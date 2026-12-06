import 'package:flutter/services.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/theme/app_theme.dart';
import 'vitals_rules.dart';

/// One reading of the vitals form; warns in amber outside the clinical range.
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
    final warn = field.isAbnormal(value) && !field.isImpossible(value);
    return TextField(
      controller: controller,
      onChanged: (_) => onChanged(),
      keyboardType: TextInputType.numberWithOptions(decimal: field.decimal),
      inputFormatters: [
        FilteringTextInputFormatter.allow(
          RegExp(field.decimal ? r'[0-9.]' : r'[0-9]'),
        ),
      ],
      decoration: InputDecoration(
        labelText: field.label,
        suffixText: field.unit,
        helperText: warn ? 'Outside ${field.low}–${field.high}' : ' ',
        helperStyle: warn
            ? const TextStyle(color: warningColor, fontWeight: FontWeight.w600)
            : null,
      ),
    );
  }
}
