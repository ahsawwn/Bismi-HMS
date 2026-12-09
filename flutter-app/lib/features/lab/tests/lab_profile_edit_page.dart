import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../../shared/theme/app_theme.dart';
import '../../../shared/widgets/app_card.dart';
import '../../../shared/widgets/app_messages.dart';
import '../../../shared/widgets/sticky_action_bar.dart';
import '../../consult/consult_draft.dart';
import 'catalog_admin_api.dart';
import 'test_picker_sheet.dart';

/// Create/edit a profile (≥ 2 tests). The bundle price is the admin's, on
/// the desktop: a profile saved here keeps its stored price, and a new one
/// starts at 0, which bills each test at its own price until it is priced.
class LabProfileEditPage extends ConsumerStatefulWidget {
  const LabProfileEditPage({super.key, this.profile});

  final Json? profile;

  @override
  ConsumerState<LabProfileEditPage> createState() => _State();
}

class _State extends ConsumerState<LabProfileEditPage> {
  late final Json _p = widget.profile ?? const {};
  late final _name = TextEditingController(text: _p['name'] as String?);
  late final _code = TextEditingController(text: _p['code'] as String?);
  late final _description = TextEditingController(
    text: _p['description'] as String?,
  );
  late final _sample = TextEditingController(text: _p['sampleType'] as String?);
  late List<int> _testIds = [...(_p['testIds'] as List? ?? []).cast<int>()];
  late bool _active = _p['active'] != false;
  bool _saving = false;

  @override
  void dispose() {
    for (final c in [_name, _code, _description, _sample]) {
      c.dispose();
    }
    super.dispose();
  }

  Future<void> _pick(List<Json> tests) async {
    final chosen = await pickTests(
      context,
      tests: tests,
      selected: _testIds.toSet(),
    );
    if (chosen != null) setState(() => _testIds = chosen.toList());
  }

  Future<void> _save() async {
    if (_name.text.trim().isEmpty) return showMessage('Enter a name');
    if (_testIds.length < 2) return showMessage('Choose at least 2 tests');
    setState(() => _saving = true);
    try {
      final id = widget.profile?['id'] as int?;
      await ref.read(labCatalogAdminApiProvider).saveProfile(id, {
        'name': _name.text.trim(),
        'code': blankToNull(_code.text)?.toUpperCase(),
        'description': blankToNull(_description.text),
        'category': _p['category'],
        'sampleType': blankToNull(_sample.text),
        'testIds': _testIds,
        'active': _active,
      });
      ref.invalidate(allLabProfilesProvider);
      showMessage(id == null ? 'Profile created' : 'Profile saved');
      if (mounted) Navigator.of(context).pop();
    } catch (error) {
      showFailure(error);
      if (mounted) setState(() => _saving = false);
    }
  }

  @override
  Widget build(BuildContext context) {
    final tests = ref.watch(allLabTestsProvider).value ?? const <Json>[];
    return Scaffold(
      appBar: AppBar(
        title: Text(widget.profile == null ? 'New profile' : 'Edit profile'),
      ),
      body: ListView(
        padding: const EdgeInsets.fromLTRB(16, 8, 16, 80),
        children: [
          TextField(
            controller: _name,
            maxLength: 100,
            decoration: const InputDecoration(labelText: 'Name *'),
          ),
          TextField(
            controller: _code,
            maxLength: 20,
            textCapitalization: TextCapitalization.characters,
            decoration: const InputDecoration(labelText: 'Code'),
          ),
          TextField(
            controller: _sample,
            decoration: const InputDecoration(labelText: 'Sample type'),
          ),
          const SizedBox(height: AppSpace.md),
          TextField(
            controller: _description,
            minLines: 2,
            maxLines: 4,
            decoration: const InputDecoration(labelText: 'Description'),
          ),
          if (widget.profile != null)
            SwitchListTile(
              contentPadding: EdgeInsets.zero,
              title: const Text('Active'),
              value: _active,
              onChanged: (on) => setState(() => _active = on),
            ),
          SectionHeader(
            'Tests',
            count: _testIds.length,
            trailing: TextButton.icon(
              onPressed: tests.isEmpty ? null : () => _pick(tests),
              icon: const Icon(Icons.playlist_add),
              label: const Text('Choose'),
            ),
          ),
          SelectedTests(
            ids: _testIds,
            tests: tests,
            onRemove: (id) => setState(() => _testIds.remove(id)),
          ),
        ],
      ),
      bottomNavigationBar: StickyActionBar(
        child: FilledButton.icon(
          onPressed: _saving ? null : _save,
          icon: const Icon(Icons.save_outlined),
          label: Text(_saving ? 'Saving…' : 'Save profile'),
        ),
      ),
    );
  }
}
