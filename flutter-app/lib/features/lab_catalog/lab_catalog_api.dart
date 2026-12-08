import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../app/providers.dart';
import '../consult/consult_draft.dart';

/// The month's 20 most-ordered single tests: `{labTestId, orderCount}`.
final frequentLabTestsProvider = FutureProvider.autoDispose<List<Json>>((
  ref,
) async {
  final rows = await ref
      .watch(apiClientProvider)
      .get<List<dynamic>>('/list_frequent_lab_tests');
  return rows.cast<Json>();
});
