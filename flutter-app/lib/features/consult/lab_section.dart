import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import 'consult_api.dart';
import 'consult_controller.dart';
import 'consult_draft.dart';
import 'lab_picker.dart';
import 'section_card.dart';

/// Doctors see no prices, so the running total is a count of tests.
class LabSection extends ConsumerWidget {
  const LabSection(this.consult, {super.key, required this.locked});

  final ConsultController consult;
  final bool locked;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final draft = consult.draft;
    final tests = ref.watch(labTestsProvider).value ?? const <Json>[];
    final profiles = ref.watch(labProfilesProvider).value ?? const <Json>[];
    final ordered =
        ref.watch(visitLabOrdersProvider(consult.visitId)).value ??
        const <Json>[];
    final count = {
      ...draft.tests,
      ...profileTests(profiles, draft.profiles),
    }.length;

    Widget chip(Set<int> selection, int id, List<Json> rows) {
      final row = rows.where((row) => row['id'] == id).firstOrNull;
      return InputChip(
        label: Text(row?['name'] as String? ?? '#$id'),
        onDeleted: locked
            ? null
            : () => consult.change((_) => selection.remove(id)),
      );
    }

    return SectionCard(
      title: 'Lab tests',
      summary: count == 0 ? null : '$count test(s) selected',
      children: [
        for (final order in ordered)
          Padding(
            padding: const EdgeInsets.only(bottom: 8),
            child: Text(
              'Ordered (${order['status']}): '
              '${(order['items'] as List).map((item) => (item as Json)['testName']).join(', ')}',
              style: Theme.of(context).textTheme.bodySmall,
            ),
          ),
        Wrap(
          spacing: 8,
          children: [
            for (final id in draft.profiles) chip(draft.profiles, id, profiles),
            for (final id in draft.tests) chip(draft.tests, id, tests),
          ],
        ),
        if (!locked)
          OutlinedButton.icon(
            onPressed: () {
              closeKeyboard();
              showLabPicker(context, consult);
            },
            icon: const Icon(Icons.science_outlined),
            label: const Text('Choose lab tests'),
          ),
      ],
    );
  }
}
