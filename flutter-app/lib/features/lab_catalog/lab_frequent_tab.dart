import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../consult/consult_draft.dart';
import 'lab_catalog_api.dart';
import 'lab_catalog_logic.dart';

/// This month's most-ordered tests, one tap to add.
class LabFrequentTab extends ConsumerWidget {
  const LabFrequentTab({
    super.key,
    required this.tests,
    required this.query,
    required this.tile,
  });

  final List<Json> tests;
  final String query;
  final Widget Function(Json test, {String? hint}) tile;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final frequent = ref.watch(frequentLabTestsProvider);
    final byId = {
      for (final t in tests)
        if (t['visibility'] != 'lab_only') t['id'] as int: t,
    };
    final rows = [
      for (final row in frequent.value ?? const <Json>[])
        if (byId[row['labTestId']] case final test?)
          if (test['active'] != false && testMatches(test, query))
            (test, row['orderCount']),
    ];
    if (rows.isEmpty) {
      return Center(
        child: Text(
          frequent.isLoading
              ? 'Loading…'
              : (frequent.value?.isNotEmpty ?? false)
              ? 'No frequently ordered test matches.'
              : 'No tests ordered this month yet.',
        ),
      );
    }
    return ListView(
      children: [
        for (final (test, n) in rows) tile(test, hint: '$n× this month'),
      ],
    );
  }
}
