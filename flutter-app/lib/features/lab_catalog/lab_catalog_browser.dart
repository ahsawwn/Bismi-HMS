import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../consult/consult_draft.dart';
import 'lab_frequent_tab.dart';
import 'lab_catalog_logic.dart';
import 'lab_catalog_rows.dart';

/// Searchable test list: Tests grouped by category (collapsible), Profiles as
/// cards, and this month's Frequently Ordered. One search filters all tabs.
/// Without callbacks the list only browses.
class LabCatalogBrowser extends ConsumerStatefulWidget {
  const LabCatalogBrowser({
    super.key,
    required this.tests,
    required this.profiles,
    required this.selectedTests,
    required this.selectedProfiles,
    required this.showPrices,
    this.onTest,
    this.onProfile,
  });

  final List<Json> tests;
  final List<Json> profiles;
  final Set<int> selectedTests;
  final Set<int> selectedProfiles;
  final bool showPrices;
  final void Function(int id, bool add)? onTest;
  final void Function(int id, bool add)? onProfile;

  @override
  ConsumerState<LabCatalogBrowser> createState() => _LabCatalogBrowserState();
}

class _LabCatalogBrowserState extends ConsumerState<LabCatalogBrowser> {
  String _query = '';

  @override
  Widget build(BuildContext context) {
    final groups = groupTests(widget.tests, _query);
    final profiles = filterProfiles(widget.profiles, _query);
    final count = groups.fold<int>(0, (sum, group) => sum + group.$2.length);
    return DefaultTabController(
      length: 3,
      child: Column(
        children: [
          Padding(
            padding: const EdgeInsets.fromLTRB(12, 12, 12, 4),
            child: TextField(
              decoration: const InputDecoration(
                hintText: 'Search tests or profiles',
                prefixIcon: Icon(Icons.search),
              ),
              onChanged: (text) => setState(() => _query = text),
            ),
          ),
          TabBar(
            isScrollable: true,
            tabs: [
              Tab(text: 'Tests ($count)'),
              Tab(text: 'Profiles (${profiles.length})'),
              const Tab(text: 'Frequent'),
            ],
          ),
          Expanded(
            child: TabBarView(
              children: [
                _groupedTests(groups),
                _profiles(profiles),
                LabFrequentTab(tests: widget.tests, query: _query, tile: _tile),
              ],
            ),
          ),
        ],
      ),
    );
  }

  Set<int> get _covered =>
      coveredTests(widget.profiles, widget.selectedProfiles);

  Widget _tile(Json test, {String? hint}) {
    final id = test['id'] as int;
    final onTest = widget.onTest;
    return LabTestTile(
      test: test,
      selected: widget.selectedTests.contains(id),
      covered: _covered.contains(id),
      showPrices: widget.showPrices,
      hint: hint,
      onToggle: onTest == null ? null : (add) => onTest(id, add),
    );
  }

  Widget _groupedTests(List<(String, List<Json>)> groups) {
    if (groups.isEmpty) return const Center(child: Text('No tests match.'));
    final searching = _query.trim().isNotEmpty;
    return ListView(
      children: [
        for (final (category, tests) in groups)
          ExpansionTile(
            key: ValueKey('$category-$searching'),
            initiallyExpanded: true,
            title: Text(category),
            trailing: Text('${tests.length}'),
            children: [for (final test in tests) _tile(test)],
          ),
      ],
    );
  }

  Widget _profiles(List<Json> profiles) {
    if (profiles.isEmpty) {
      return const Center(child: Text('No profiles match.'));
    }
    final byId = {for (final t in widget.tests) t['id'] as int: t};
    final onProfile = widget.onProfile;
    return ListView(
      padding: const EdgeInsets.all(12),
      children: [
        for (final profile in profiles)
          LabProfileCard(
            profile: profile,
            testsById: byId,
            selected: widget.selectedProfiles.contains(profile['id']),
            showPrices: widget.showPrices,
            onToggle: onProfile == null
                ? null
                : (add) => onProfile(profile['id'] as int, add),
          ),
      ],
    );
  }
}
