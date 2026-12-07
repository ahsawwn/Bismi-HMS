import 'package:flutter/services.dart';
import 'package:material_ui/material_ui.dart';

import '../gynec/drug_warning.dart';
import 'consult_draft.dart';
import 'text_section.dart';

const _searchDelay = Duration(milliseconds: 250);

class MedicineRow extends StatefulWidget {
  const MedicineRow({
    super.key,
    required this.number,
    required this.row,
    required this.locked,
    required this.names,
    required this.onChanged,
    this.pregnant = false,
    this.pregnancyWeeks,
  });

  final int number;
  final Json row;
  final bool locked;
  final List<String> names;
  final void Function(String key, Object? value) onChanged;

  /// An active pregnancy in a gynec consult turns on drug advice.
  final bool pregnant;
  final int? pregnancyWeeks;

  @override
  State<MedicineRow> createState() => _MedicineRowState();
}

class _MedicineRowState extends State<MedicineRow> {
  int _search = 0;

  Future<Iterable<String>> _suggest(TextEditingValue value) async {
    final search = ++_search;
    final text = value.text.trim().toLowerCase();
    if (text.isEmpty) return const [];
    await Future<void>.delayed(_searchDelay);
    if (search != _search || !mounted) return const [];
    return widget.names
        .where((name) {
          final option = name.toLowerCase();
          return option != text && option.contains(text);
        })
        .take(8);
  }

  Widget _field(String key, String label, int limit, {bool number = false}) =>
      TextFormField(
        initialValue: widget.row[key]?.toString(),
        readOnly: widget.locked,
        keyboardType: number ? TextInputType.number : null,
        inputFormatters: [
          LengthLimitingTextInputFormatter(limit),
          if (number) FilteringTextInputFormatter.digitsOnly,
        ],
        scrollPadding: fieldScrollPadding,
        decoration: InputDecoration(labelText: label),
        onChanged: (text) => widget.onChanged(
          key,
          number ? int.tryParse(text) : blankToNull(text),
        ),
      );

  @override
  Widget build(BuildContext context) => Padding(
    padding: const EdgeInsets.only(bottom: 16),
    child: Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      spacing: 8,
      children: [
        Text(
          'Medicine ${widget.number}',
          style: Theme.of(context).textTheme.bodySmall,
        ),
        Autocomplete<String>(
          initialValue: TextEditingValue(
            text: widget.row['medicineName'] as String? ?? '',
          ),
          optionsBuilder: _suggest,
          onSelected: (name) => widget.onChanged('medicineName', name),
          fieldViewBuilder: (context, controller, focus, submit) =>
              TextFormField(
                controller: controller,
                focusNode: focus,
                readOnly: widget.locked,
                inputFormatters: [LengthLimitingTextInputFormatter(200)],
                // Leaves room for the suggestions below the field.
                scrollPadding: const EdgeInsets.fromLTRB(20, 20, 20, 220),
                decoration: const InputDecoration(labelText: 'Medicine name'),
                onChanged: (text) =>
                    widget.onChanged('medicineName', blankToNull(text)),
              ),
        ),
        Row(
          spacing: 8,
          children: [
            Expanded(child: _field('dosage', 'Dosage', 100)),
            Expanded(child: _field('frequency', 'Frequency', 100)),
          ],
        ),
        Row(
          spacing: 8,
          children: [
            Expanded(child: _field('durationDays', 'Days', 3, number: true)),
            Expanded(
              flex: 2,
              child: _field('instructions', 'Instructions', 300),
            ),
          ],
        ),
        if (widget.pregnant)
          DrugWarning(
            name: widget.row['medicineName'] as String?,
            weeks: widget.pregnancyWeeks,
          ),
      ],
    ),
  );
}
