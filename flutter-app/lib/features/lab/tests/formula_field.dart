import 'package:material_ui/material_ui.dart';

import '../../../shared/theme/app_theme.dart';
import '../../consult/consult_draft.dart';

/// Codes referenced by `{{CODE}}`, as the server reads them (`lab_formula`).
List<String> formulaDependencies(String formula) => {
  for (final m in RegExp(r'\{\{\s*([^}]+?)\s*\}\}').allMatches(formula))
    m.group(1)!.toUpperCase(),
}.toList();

/// The formula of a calculated test, with chips that insert `{{CODE}}` at
/// the cursor. Chips used by the formula are shown selected; an unknown
/// code is listed in red (the server refuses it too).
class FormulaField extends StatefulWidget {
  const FormulaField({
    super.key,
    required this.controller,
    required this.tests,
    required this.ownCode,
  });

  final TextEditingController controller;

  /// The catalog, to offer the numeric tests that have a code.
  final List<Json> tests;
  final String? ownCode;

  @override
  State<FormulaField> createState() => _FormulaFieldState();
}

class _FormulaFieldState extends State<FormulaField> {
  void _insert(String code) {
    final c = widget.controller;
    final token = '{{$code}}';
    final sel = c.selection;
    final start = sel.isValid ? sel.start : c.text.length;
    final end = sel.isValid ? sel.end : c.text.length;
    c.value = TextEditingValue(
      text: c.text.replaceRange(start, end, token),
      selection: TextSelection.collapsed(offset: start + token.length),
    );
    setState(() {});
  }

  @override
  Widget build(BuildContext context) {
    final own = widget.ownCode?.trim().toUpperCase();
    final codes = <String>{
      for (final t in widget.tests)
        if (t['active'] != false && t['resultType'] == 'numeric')
          if (blankToNull(t['code'])?.toUpperCase() case final code?)
            if (code != own) code,
    }.toList()..sort();
    final used = formulaDependencies(widget.controller.text);
    final unknown = used.where((c) => !codes.contains(c)).toList();
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      spacing: AppSpace.sm,
      children: [
        TextField(
          controller: widget.controller,
          minLines: 2,
          maxLines: 4,
          maxLength: 500,
          onChanged: (_) => setState(() {}),
          decoration: const InputDecoration(
            labelText: 'Formula',
            alignLabelWithHint: true,
            helperText: 'e.g. ({{HCT}} / {{RBC}}) * 10 — tap a code to insert',
          ),
        ),
        if (unknown.isNotEmpty)
          Text(
            'Unknown code: ${unknown.join(', ')}',
            style: TextStyle(color: Theme.of(context).colorScheme.error),
          ),
        Wrap(
          spacing: AppSpace.sm,
          runSpacing: AppSpace.xs,
          children: [
            for (final code in codes)
              FilterChip(
                label: Text(code),
                selected: used.contains(code),
                onSelected: (_) => _insert(code),
              ),
          ],
        ),
      ],
    );
  }
}
