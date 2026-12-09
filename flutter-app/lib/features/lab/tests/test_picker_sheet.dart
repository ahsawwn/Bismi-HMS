import 'package:material_ui/material_ui.dart';

import '../../../shared/theme/app_theme.dart';
import '../../consult/consult_draft.dart';
import '../../lab_catalog/lab_catalog_logic.dart';

/// Searchable multi-select of active tests, grouped by category. Returns
/// the chosen ids, or null when closed without Done.
Future<Set<int>?> pickTests(
  BuildContext context, {
  required List<Json> tests,
  required Set<int> selected,
}) => showModalBottomSheet<Set<int>>(
  context: context,
  isScrollControlled: true,
  useSafeArea: true,
  builder: (_) => FractionallySizedBox(
    heightFactor: 0.9,
    child: _Picker(tests: tests, initial: selected),
  ),
);

class _Picker extends StatefulWidget {
  const _Picker({required this.tests, required this.initial});

  final List<Json> tests;
  final Set<int> initial;

  @override
  State<_Picker> createState() => _PickerState();
}

class _PickerState extends State<_Picker> {
  late final _chosen = {...widget.initial};
  String _query = '';

  @override
  Widget build(BuildContext context) {
    final groups = groupTests(widget.tests, _query);
    return Column(
      children: [
        Padding(
          padding: const EdgeInsets.fromLTRB(16, 0, 8, 8),
          child: Row(
            children: [
              Expanded(
                child: Text(
                  'Tests · ${_chosen.length} selected',
                  style: AppText.heading,
                ),
              ),
              FilledButton(
                onPressed: () => Navigator.of(context).pop(_chosen),
                child: const Text('Done'),
              ),
            ],
          ),
        ),
        Padding(
          padding: const EdgeInsets.symmetric(horizontal: 16),
          child: TextField(
            autofocus: false,
            decoration: const InputDecoration(
              prefixIcon: Icon(Icons.search),
              hintText: 'Search tests',
            ),
            onChanged: (v) => setState(() => _query = v),
          ),
        ),
        Expanded(
          child: ListView(
            children: [
              for (final (category, rows) in groups) ...[
                Padding(
                  padding: const EdgeInsets.fromLTRB(16, 12, 16, 4),
                  child: Text(category, style: AppText.heading),
                ),
                for (final test in rows)
                  CheckboxListTile(
                    dense: true,
                    value: _chosen.contains(test['id']),
                    title: Text(test['name'] as String),
                    subtitle: blankToNull(test['code']) == null
                        ? null
                        : Text(test['code'] as String),
                    onChanged: (on) => setState(
                      () => on == true
                          ? _chosen.add(test['id'] as int)
                          : _chosen.remove(test['id']),
                    ),
                  ),
              ],
            ],
          ),
        ),
      ],
    );
  }
}

/// The chosen tests in order, each with a remove button.
class SelectedTests extends StatelessWidget {
  const SelectedTests({
    super.key,
    required this.ids,
    required this.tests,
    required this.onRemove,
  });

  final List<int> ids;
  final List<Json> tests;
  final ValueChanged<int> onRemove;

  @override
  Widget build(BuildContext context) {
    final byId = {for (final t in tests) t['id'] as int: t};
    return Column(
      children: [
        for (final id in ids)
          ListTile(
            contentPadding: EdgeInsets.zero,
            title: Text(byId[id]?['name'] as String? ?? 'Test #$id'),
            subtitle: blankToNull(byId[id]?['code']) == null
                ? null
                : Text(byId[id]!['code'] as String),
            trailing: IconButton(
              tooltip: 'Remove',
              icon: const Icon(Icons.remove_circle_outline),
              onPressed: () => onRemove(id),
            ),
          ),
        if (ids.length < 2)
          const ListTile(
            contentPadding: EdgeInsets.zero,
            title: Text('Choose at least 2 tests.'),
          ),
      ],
    );
  }
}
