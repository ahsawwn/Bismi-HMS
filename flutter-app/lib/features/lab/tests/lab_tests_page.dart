import 'package:material_ui/material_ui.dart';

import 'lab_profile_edit_page.dart';
import 'lab_profiles_list.dart';
import 'lab_test_edit_page.dart';
import 'lab_tests_list.dart';

/// Lab shell "Tests" tab: the test catalog and the profiles, each with a
/// New button. Edits open full-screen forms.
class LabTestsPage extends StatefulWidget {
  const LabTestsPage({super.key});

  @override
  State<LabTestsPage> createState() => _LabTestsPageState();
}

class _LabTestsPageState extends State<LabTestsPage>
    with SingleTickerProviderStateMixin {
  late final _tabs = TabController(length: 2, vsync: this)
    ..addListener(() => setState(() {}));

  @override
  void dispose() {
    _tabs.dispose();
    super.dispose();
  }

  void _create() {
    final page = _tabs.index == 0
        ? const LabTestEditPage()
        : const LabProfileEditPage();
    Navigator.of(context).push(MaterialPageRoute<void>(builder: (_) => page));
  }

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      body: Column(
        children: [
          TabBar(
            controller: _tabs,
            tabs: const [
              Tab(text: 'Tests'),
              Tab(text: 'Profiles'),
            ],
          ),
          Expanded(
            child: TabBarView(
              controller: _tabs,
              children: const [LabTestsList(), LabProfilesList()],
            ),
          ),
        ],
      ),
      floatingActionButton: FloatingActionButton.extended(
        heroTag: null,
        onPressed: _create,
        icon: const Icon(Icons.add),
        label: Text(_tabs.index == 0 ? 'New test' : 'New profile'),
      ),
    );
  }
}
