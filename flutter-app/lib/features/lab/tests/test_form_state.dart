import 'package:material_ui/material_ui.dart';

import '../../consult/consult_draft.dart';
import '../../lab_catalog/lab_catalog_logic.dart';
import 'catalog_admin_api.dart';

/// Controllers and choices of the test form, kept by the page.
class TestFormState {
  final name = TextEditingController();
  final code = TextEditingController();
  final sampleType = TextEditingController();
  final unit = TextEditingController();
  final formula = TextEditingController();
  String category = labCategories.first;
  String resultType = 'numeric';
  bool calculated = false;
  bool active = true;

  /// The create/update input; [test] is the stored row when editing.
  Json toInput(Json? test, List<Json> ranges, {bool? active}) {
    final original = test?['category'];
    return {
      ...?(test == null ? null : testInput(test)),
      'name': name.text.trim(),
      'code': blankToNull(code.text)?.toUpperCase(),
      // Keep the stored spelling when the category did not change.
      'category': original != null && categoryOf(original) == category
          ? original
          : category,
      'sampleType': blankToNull(sampleType.text),
      'unit': blankToNull(unit.text),
      'formula': calculated ? blankToNull(formula.text) : null,
      'resultType': resultType,
      'ranges': ranges,
      'active': active ?? this.active,
    };
  }

  void dispose() {
    for (final c in [name, code, sampleType, unit, formula]) {
      c.dispose();
    }
  }
}
