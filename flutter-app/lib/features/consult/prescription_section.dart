import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/widgets/confirm.dart';
import '../gynec/gynec_api.dart';
import 'consult_api.dart';
import 'consult_controller.dart';
import 'consult_draft.dart';
import 'medicine_row.dart';
import 'section_card.dart';

class PrescriptionSection extends ConsumerWidget {
  const PrescriptionSection(this.consult, {super.key, required this.locked});

  final ConsultController consult;
  final bool locked;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final visit = ref.watch(visitProvider(consult.visitId)).value;
    final patientId = visit?['patientId'] as int?;
    final names = patientId == null
        ? null
        : ref.watch(medicineNamesProvider(patientId)).value;
    final gynec = ref.watch(gynecContextProvider(consult.visitId)).value;
    final pregnancy = gynec?['enabled'] == true
        ? gynec!['activePregnancy'] as Json?
        : null;
    final weeks = (pregnancy?['gestation'] as Json?)?['weeks'] as int?;
    final rows = consult.draft.medicines;
    final scheme = Theme.of(context).colorScheme;
    return SectionCard(
      title: 'Prescription',
      summary: rows.isEmpty ? null : '${rows.length} medicine(s)',
      children: [
        for (final (index, row) in rows.indexed)
          Dismissible(
            key: ObjectKey(row),
            direction: locked
                ? DismissDirection.none
                : DismissDirection.endToStart,
            background: Container(
              alignment: Alignment.centerRight,
              padding: const EdgeInsets.only(right: 16),
              color: scheme.error,
              child: Icon(Icons.delete_outline, color: scheme.onError),
            ),
            confirmDismiss: (_) {
              closeKeyboard();
              return confirm(
                context,
                title: 'Remove medicine?',
                message:
                    blankToNull(row['medicineName']) ?? 'Medicine ${index + 1}',
                action: 'Remove',
                destructive: true,
              );
            },
            onDismissed: (_) => consult.change(
              (draft) => draft.medicines = [
                for (final other in draft.medicines)
                  if (!identical(other, row)) other,
              ],
            ),
            child: MedicineRow(
              number: index + 1,
              row: row,
              locked: locked,
              names: names ?? const [],
              pregnant: pregnancy != null,
              pregnancyWeeks: weeks,
              onChanged: (key, value) =>
                  consult.change((_) => row[key] = value),
            ),
          ),
        if (!locked)
          OutlinedButton.icon(
            onPressed: () => consult.change(
              (draft) => draft.medicines = [...draft.medicines, medicine()],
            ),
            icon: const Icon(Icons.add),
            label: const Text('Add medicine'),
          ),
      ],
    );
  }
}
