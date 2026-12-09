import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../../shared/theme/app_theme.dart';
import '../../../shared/widgets/app_messages.dart';
import '../../../shared/widgets/confirm.dart';
import '../../../shared/widgets/sticky_action_bar.dart';
import '../../consult/consult_draft.dart';
import '../../lab_catalog/lab_catalog_logic.dart';
import 'catalog_admin_api.dart';
import 'formula_field.dart';
import 'ranges_section.dart';
import 'test_form_fields.dart';
import 'test_form_state.dart';

/// Full-screen create/edit of one lab test: details, formula (calculated
/// tests only) and reference ranges. Editing adds Deactivate/Reactivate.
class LabTestEditPage extends ConsumerStatefulWidget {
  const LabTestEditPage({super.key, this.test});

  final Json? test;

  @override
  ConsumerState<LabTestEditPage> createState() => _LabTestEditPageState();
}

class _LabTestEditPageState extends ConsumerState<LabTestEditPage> {
  final _form = TestFormState();
  List<Json> _ranges = [];
  bool _saving = false;
  String? _error;

  Json? get _test => widget.test;
  bool get _locked => ((_test?['resultCount'] as int?) ?? 0) > 0;

  @override
  void initState() {
    super.initState();
    final t = _test;
    if (t == null) return;
    _form.name.text = t['name'] as String? ?? '';
    _form.code.text = t['code'] as String? ?? '';
    _form.sampleType.text = t['sampleType'] as String? ?? '';
    _form.unit.text = t['unit'] as String? ?? '';
    _form.formula.text = t['formula'] as String? ?? '';
    _form.category = categoryOf(t['category']);
    _form.resultType = t['resultType'] as String? ?? 'numeric';
    _form.calculated = blankToNull(t['formula']) != null;
    _form.active = t['active'] != false;
    _ranges = [for (final r in (t['ranges'] as List? ?? [])) Json.of(r)];
  }

  @override
  void dispose() {
    _form.dispose();
    super.dispose();
  }

  Future<void> _save({bool? active}) async {
    final name = _form.name.text.trim();
    if (name.isEmpty) return setState(() => _error = 'Enter a name');
    final formula = _form.calculated ? blankToNull(_form.formula.text) : null;
    if (_form.calculated && formula == null) {
      return setState(
        () => _error = 'Enter the formula or turn off Calculated',
      );
    }
    final input = _form.toInput(_test, _ranges, active: active);
    setState(() {
      _saving = true;
      _error = null;
    });
    try {
      final id = _test?['id'] as int?;
      await ref.read(labCatalogAdminApiProvider).saveTest(id, input);
      ref.invalidate(allLabTestsProvider);
      showMessage(id == null ? 'Test created' : 'Test saved');
      if (mounted) Navigator.of(context).pop();
    } catch (error) {
      showFailure(error);
      if (mounted) setState(() => _saving = false);
    }
  }

  Future<void> _toggleActive() async {
    final deactivate = _form.active;
    final yes = await confirm(
      context,
      title: deactivate ? 'Deactivate test?' : 'Reactivate test?',
      message: deactivate
          ? 'It can no longer be ordered. Past results are kept.'
          : 'It can be ordered again.',
      action: deactivate ? 'Deactivate' : 'Reactivate',
      destructive: deactivate,
    );
    if (yes) await _save(active: !deactivate);
  }

  @override
  Widget build(BuildContext context) {
    final tests = ref.watch(allLabTestsProvider).value ?? const <Json>[];
    final error = _error;
    return Scaffold(
      appBar: AppBar(
        title: Text(_test == null ? 'New test' : 'Edit test'),
        actions: [
          if (_test != null)
            TextButton(
              onPressed: _saving ? null : _toggleActive,
              child: Text(_form.active ? 'Deactivate' : 'Reactivate'),
            ),
        ],
      ),
      body: ListView(
        padding: const EdgeInsets.fromLTRB(16, 8, 16, 80),
        children: [
          TestFormFields(
            form: _form,
            locked: _locked,
            isNew: _test == null,
            onChanged: () => setState(() {}),
          ),
          if (_form.calculated && _form.resultType == 'numeric')
            FormulaField(
              controller: _form.formula,
              tests: tests,
              ownCode: _form.code.text,
            ),
          const SizedBox(height: AppSpace.md),
          RangesSection(
            ranges: _ranges,
            onChanged: (next) => setState(() => _ranges = next),
          ),
          if (error != null)
            Text(
              error,
              style: TextStyle(color: Theme.of(context).colorScheme.error),
            ),
        ],
      ),
      bottomNavigationBar: StickyActionBar(
        child: FilledButton.icon(
          onPressed: _saving ? null : _save,
          icon: const Icon(Icons.save_outlined),
          label: Text(_saving ? 'Saving…' : 'Save test'),
        ),
      ),
    );
  }
}
