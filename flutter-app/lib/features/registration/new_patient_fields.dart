import 'package:flutter/services.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/theme/tokens.dart';
import '../../shared/time.dart';
import 'new_patient_draft.dart';
import 'registration_logic.dart';

/// The fields of the new-patient form, top to bottom like the desktop:
/// name, CNIC (or walk-in), phone, gender, age or DOB, address, notes.
class NewPatientFields extends StatelessWidget {
  const NewPatientFields(this.draft, {super.key});

  final NewPatientDraft draft;

  @override
  Widget build(BuildContext context) => ListenableBuilder(
    listenable: draft,
    builder: (context, _) => Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      spacing: AppSpace.md,
      children: [
        TextField(
          controller: draft.name,
          decoration: const InputDecoration(labelText: 'Name *'),
          textCapitalization: TextCapitalization.words,
          textInputAction: TextInputAction.next,
        ),
        TextField(
          controller: draft.cnic,
          enabled: !draft.noCnic,
          decoration: const InputDecoration(
            labelText: 'CNIC',
            hintText: '35202-1234567-1',
          ),
          keyboardType: TextInputType.number,
          inputFormatters: const [cnicFormatter],
          textInputAction: TextInputAction.next,
        ),
        CheckboxListTile(
          value: draft.noCnic,
          onChanged: (v) => draft.set(() => draft.noCnic = v ?? false),
          title: const Text('No CNIC (walk-in)'),
          controlAffinity: ListTileControlAffinity.leading,
          contentPadding: EdgeInsets.zero,
          dense: true,
        ),
        TextField(
          controller: draft.phone,
          decoration: const InputDecoration(
            labelText: 'Phone *',
            hintText: '0300-1234567',
          ),
          keyboardType: TextInputType.phone,
          inputFormatters: const [phoneFormatter],
          textInputAction: TextInputAction.next,
        ),
        Text('Gender *', style: Theme.of(context).textTheme.labelLarge),
        SegmentedButton<String>(
          segments: const [
            ButtonSegment(value: 'male', label: Text('Male')),
            ButtonSegment(value: 'female', label: Text('Female')),
            ButtonSegment(value: 'other', label: Text('Other')),
          ],
          selected: {?draft.gender},
          emptySelectionAllowed: true,
          showSelectedIcon: false,
          onSelectionChanged: (s) =>
              draft.set(() => draft.gender = s.firstOrNull),
        ),
        SegmentedButton<bool>(
          segments: const [
            ButtonSegment(value: false, label: Text('Age')),
            ButtonSegment(value: true, label: Text('Date of birth')),
          ],
          selected: {draft.useDob},
          showSelectedIcon: false,
          onSelectionChanged: (s) => draft.set(() => draft.useDob = s.first),
        ),
        if (draft.useDob)
          OutlinedButton.icon(
            icon: const Icon(Icons.cake_outlined),
            label: Text(
              draft.dob == null ? 'Pick date of birth *' : isoDate(draft.dob!),
            ),
            onPressed: () => _pickDob(context),
          )
        else
          TextField(
            controller: draft.age,
            decoration: const InputDecoration(labelText: 'Age (years) *'),
            keyboardType: TextInputType.number,
            inputFormatters: [
              FilteringTextInputFormatter.digitsOnly,
              LengthLimitingTextInputFormatter(3),
            ],
          ),
        TextField(
          controller: draft.address,
          decoration: const InputDecoration(labelText: 'Address'),
          minLines: 2,
          maxLines: 2,
        ),
        TextField(
          controller: draft.notes,
          decoration: const InputDecoration(labelText: 'Notes'),
          minLines: 1,
          maxLines: 3,
        ),
      ],
    ),
  );

  Future<void> _pickDob(BuildContext context) async {
    final now = DateTime.now();
    final picked = await showDatePicker(
      context: context,
      initialDate: draft.dob ?? DateTime(now.year - 30),
      firstDate: DateTime(now.year - 150),
      lastDate: now,
    );
    if (picked != null) draft.set(() => draft.dob = picked);
  }
}
