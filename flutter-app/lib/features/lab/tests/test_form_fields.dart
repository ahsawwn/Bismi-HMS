import 'package:material_ui/material_ui.dart';

import '../../../shared/theme/app_theme.dart';
import '../../lab_catalog/lab_catalog_logic.dart';
import 'lab_tests_list.dart';

import 'test_form_state.dart';

/// Name, code, category, sample, unit, result type, calculated and active.
/// [locked] freezes code and result type once a result exists (the server
/// refuses those changes: `LAB_CODE_LOCKED`, `LAB_RESULT_TYPE_LOCKED`).
class TestFormFields extends StatelessWidget {
  const TestFormFields({
    super.key,
    required this.form,
    required this.locked,
    required this.isNew,
    required this.onChanged,
  });

  final TestFormState form;
  final bool locked;
  final bool isNew;
  final VoidCallback onChanged;

  @override
  Widget build(BuildContext context) {
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      spacing: AppSpace.md,
      children: [
        TextField(
          controller: form.name,
          maxLength: 100,
          textCapitalization: TextCapitalization.words,
          decoration: const InputDecoration(labelText: 'Name *'),
        ),
        TextField(
          controller: form.code,
          enabled: !locked,
          maxLength: 20,
          textCapitalization: TextCapitalization.characters,
          onChanged: (_) => onChanged(),
          decoration: InputDecoration(
            labelText: 'Code',
            helperText: locked ? 'Locked: this test has results' : null,
          ),
        ),
        DropdownButtonFormField<String>(
          initialValue: form.category,
          decoration: const InputDecoration(labelText: 'Category'),
          items: [
            for (final c in [...labCategories, otherCategory])
              DropdownMenuItem(value: c, child: Text(c)),
          ],
          onChanged: (v) => form.category = v ?? form.category,
        ),
        Row(
          spacing: AppSpace.md,
          children: [
            Expanded(
              child: TextField(
                controller: form.sampleType,
                decoration: const InputDecoration(labelText: 'Sample type'),
              ),
            ),
            Expanded(
              child: TextField(
                controller: form.unit,
                decoration: const InputDecoration(labelText: 'Unit'),
              ),
            ),
          ],
        ),
        DropdownButtonFormField<String>(
          initialValue: form.resultType,
          decoration: InputDecoration(
            labelText: 'Result type',
            helperText: locked ? 'Locked: this test has results' : null,
          ),
          items: [
            for (final e in resultTypeLabels.entries)
              DropdownMenuItem(value: e.key, child: Text(e.value)),
          ],
          onChanged: locked
              ? null
              : (v) {
                  form.resultType = v ?? form.resultType;
                  if (form.resultType != 'numeric') form.calculated = false;
                  onChanged();
                },
        ),
        if (form.resultType == 'numeric')
          SwitchListTile(
            contentPadding: EdgeInsets.zero,
            title: const Text('Calculated from other tests'),
            value: form.calculated,
            onChanged: (on) {
              form.calculated = on;
              onChanged();
            },
          ),
        if (!isNew)
          SwitchListTile(
            contentPadding: EdgeInsets.zero,
            title: const Text('Active'),
            subtitle: const Text('Inactive tests cannot be ordered'),
            value: form.active,
            onChanged: (on) {
              form.active = on;
              onChanged();
            },
          ),
      ],
    );
  }
}
