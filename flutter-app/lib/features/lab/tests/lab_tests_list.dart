import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../../shared/theme/app_theme.dart';
import '../../../shared/widgets/app_card.dart';
import '../../../shared/widgets/async_list.dart';
import '../../consult/consult_draft.dart';
import '../../lab_catalog/lab_catalog_logic.dart';
import 'catalog_admin_api.dart';
import 'lab_test_edit_page.dart';

const resultTypeLabels = {
  'numeric': 'Numeric',
  'text': 'Text',
  'positive_negative': 'Positive / Negative',
};

/// Search, category chips and an Active/Inactive switch over every test.
class LabTestsList extends ConsumerStatefulWidget {
  const LabTestsList({super.key});

  @override
  ConsumerState<LabTestsList> createState() => _LabTestsListState();
}

class _LabTestsListState extends ConsumerState<LabTestsList> {
  String _query = '';
  String? _category;
  bool _inactive = false;

  List<Json> _visible(List<Json> tests) {
    final rows = [
      for (final test in tests)
        if ((test['active'] != false) != _inactive &&
            (_category == null || categoryOf(test['category']) == _category) &&
            testMatches(test, _query))
          test,
    ];
    return rows..sort(
      (a, b) => (a['name'] as String).toLowerCase().compareTo(
        (b['name'] as String).toLowerCase(),
      ),
    );
  }

  Widget _filters() => Column(
    crossAxisAlignment: CrossAxisAlignment.stretch,
    spacing: AppSpace.sm,
    children: [
      TextField(
        decoration: const InputDecoration(
          prefixIcon: Icon(Icons.search),
          hintText: 'Search name, code or category',
        ),
        onChanged: (value) => setState(() => _query = value),
      ),
      SingleChildScrollView(
        scrollDirection: Axis.horizontal,
        child: Row(
          spacing: AppSpace.sm,
          children: [
            FilterChip(
              label: const Text('Inactive'),
              selected: _inactive,
              onSelected: (on) => setState(() => _inactive = on),
            ),
            for (final category in [null, ...labCategories, otherCategory])
              ChoiceChip(
                label: Text(category ?? 'All'),
                selected: _category == category,
                onSelected: (_) => setState(() => _category = category),
              ),
          ],
        ),
      ),
    ],
  );

  @override
  Widget build(BuildContext context) {
    return AsyncList<List<Json>>(
      value: ref.watch(allLabTestsProvider),
      onRefresh: () => ref.refresh(allLabTestsProvider.future),
      header: (_) => _filters(),
      emptyIcon: Icons.biotech_outlined,
      empty: (_) => _inactive ? 'No inactive tests.' : 'No tests match.',
      items: (tests) => [for (final test in _visible(tests)) _TestCard(test)],
    );
  }
}

class _TestCard extends StatelessWidget {
  const _TestCard(this.test);

  final Json test;

  @override
  Widget build(BuildContext context) {
    final muted = Theme.of(context).colorScheme.onSurfaceVariant;
    final ranges = (test['ranges'] as List?)?.length ?? 0;
    final details = [
      ?blankToNull(test['code']),
      categoryOf(test['category']),
      ?blankToNull(test['sampleType']),
      if (blankToNull(test['formula']) != null)
        'Calculated'
      else
        resultTypeLabels[test['resultType']] ?? 'Numeric',
      if (ranges > 0) '$ranges range${ranges == 1 ? '' : 's'}',
    ];
    return AppCard(
      padding: const EdgeInsets.all(AppSpace.lg),
      semanticLabel: test['name'] as String,
      onTap: () => Navigator.of(context).push(
        MaterialPageRoute<void>(builder: (_) => LabTestEditPage(test: test)),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        spacing: AppSpace.xs,
        children: [
          Text(test['name'] as String, style: AppText.rowTitle),
          Text(
            details.join(' · '),
            style: TextStyle(color: muted, fontSize: 13),
          ),
        ],
      ),
    );
  }
}
