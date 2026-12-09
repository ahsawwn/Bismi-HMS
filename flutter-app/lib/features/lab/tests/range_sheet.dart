import 'package:material_ui/material_ui.dart';

import '../../../shared/theme/app_theme.dart';
import '../../consult/consult_draft.dart';

/// Add or edit one reference range. Ages are typed in years and stored in
/// months, as the server keeps them. Returns the range, or null on cancel.
Future<Json?> showRangeSheet(BuildContext context, {Json? range}) =>
    showModalBottomSheet<Json>(
      context: context,
      isScrollControlled: true,
      useSafeArea: true,
      builder: (_) => _RangeSheet(range ?? const {}),
    );

class _RangeSheet extends StatefulWidget {
  const _RangeSheet(this.range);

  final Json range;

  @override
  State<_RangeSheet> createState() => _RangeSheetState();
}

String _years(Object? months) => months is num
    ? (months / 12).toStringAsFixed(months % 12 == 0 ? 0 : 1)
    : '';

String _text(Object? value) => value?.toString() ?? '';

class _RangeSheetState extends State<_RangeSheet> {
  late String? _gender = blankToNull(widget.range['gender']);
  late final _ageMin = TextEditingController(
    text: _years(widget.range['ageMinMonths']),
  );
  late final _ageMax = TextEditingController(
    text: _years(widget.range['ageMaxMonths']),
  );
  late final _min = TextEditingController(
    text: _text(widget.range['minValue']),
  );
  late final _max = TextEditingController(
    text: _text(widget.range['maxValue']),
  );
  late final _textRange = TextEditingController(
    text: _text(widget.range['textRange']),
  );
  late final _unit = TextEditingController(text: _text(widget.range['unit']));
  String? _error;

  int? _months(TextEditingController c) {
    final years = double.tryParse(c.text.trim());
    return years == null ? null : (years * 12).round();
  }

  void _done() {
    final min = double.tryParse(_min.text.trim());
    final max = double.tryParse(_max.text.trim());
    final text = blankToNull(_textRange.text);
    if (min == null && max == null && text == null) {
      return setState(() => _error = 'Enter a minimum, a maximum or a text');
    }
    if (min != null && max != null && min > max) {
      return setState(() => _error = 'Minimum is above maximum');
    }
    final (from, to) = (_months(_ageMin), _months(_ageMax));
    if ((from ?? 0) < 0 ||
        (to ?? 0) < 0 ||
        (from != null && to != null && from > to)) {
      return setState(() => _error = 'Check the ages');
    }
    Navigator.of(context).pop(<String, dynamic>{
      ...widget.range,
      'gender': _gender,
      'ageMinMonths': from,
      'ageMaxMonths': to,
      'minValue': min,
      'maxValue': max,
      'textRange': text,
      'unit': blankToNull(_unit.text),
    });
  }

  Widget _number(TextEditingController c, String label) => Expanded(
    child: TextField(
      controller: c,
      keyboardType: const TextInputType.numberWithOptions(decimal: true),
      decoration: InputDecoration(labelText: label),
    ),
  );

  @override
  Widget build(BuildContext context) {
    final error = _error;
    return Padding(
      padding: EdgeInsets.fromLTRB(
        AppSpace.lg,
        0,
        AppSpace.lg,
        AppSpace.lg + MediaQuery.viewInsetsOf(context).bottom,
      ),
      child: SingleChildScrollView(
        child: Column(
          mainAxisSize: MainAxisSize.min,
          crossAxisAlignment: CrossAxisAlignment.stretch,
          spacing: AppSpace.md,
          children: [
            Text('Reference range', style: AppText.title),
            DropdownButtonFormField<String?>(
              initialValue: _gender,
              decoration: const InputDecoration(labelText: 'Gender'),
              items: const [
                DropdownMenuItem(value: null, child: Text('Any')),
                DropdownMenuItem(value: 'male', child: Text('Male')),
                DropdownMenuItem(value: 'female', child: Text('Female')),
                DropdownMenuItem(value: 'other', child: Text('Other')),
              ],
              onChanged: (value) => setState(() => _gender = value),
            ),
            Row(
              spacing: AppSpace.md,
              children: [
                _number(_ageMin, 'Age from (years)'),
                _number(_ageMax, 'Age to (years)'),
              ],
            ),
            Row(
              spacing: AppSpace.md,
              children: [_number(_min, 'Minimum'), _number(_max, 'Maximum')],
            ),
            TextField(
              controller: _textRange,
              decoration: const InputDecoration(
                labelText: 'Text values (text tests)',
                helperText: 'Accepted values, e.g. Negative|Positive',
              ),
            ),
            TextField(
              controller: _unit,
              decoration: const InputDecoration(labelText: 'Unit'),
            ),
            if (error != null)
              Text(
                error,
                style: TextStyle(color: Theme.of(context).colorScheme.error),
              ),
            FilledButton(onPressed: _done, child: const Text('Done')),
          ],
        ),
      ),
    );
  }
}
