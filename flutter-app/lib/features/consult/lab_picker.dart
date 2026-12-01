import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/api/api_exception.dart';
import 'consult_api.dart';
import 'consult_controller.dart';
import 'consult_draft.dart';

/// The tests that the [selected] profiles already include.
Set<int> profileTests(List<Json> profiles, Set<int> selected) => {
  for (final profile in profiles)
    if (selected.contains(profile['id']))
      ...(profile['testIds'] as List).cast<int>(),
};

Future<void> showLabPicker(BuildContext context, ConsultController consult) =>
    showModalBottomSheet<void>(
      context: context,
      isScrollControlled: true,
      useSafeArea: true,
      builder: (context) => FractionallySizedBox(
        heightFactor: 0.9,
        child: Padding(
          padding: MediaQuery.viewInsetsOf(context),
          child: _LabPicker(consult),
        ),
      ),
    );

class _LabPicker extends StatefulWidget {
  const _LabPicker(this.consult);

  final ConsultController consult;

  @override
  State<_LabPicker> createState() => _LabPickerState();
}

class _LabPickerState extends State<_LabPicker> {
  String _filter = '';

  @override
  Widget build(BuildContext context) => DefaultTabController(
    length: 2,
    child: Column(
      children: [
        const TabBar(
          tabs: [
            Tab(text: 'Tests'),
            Tab(text: 'Profiles'),
          ],
        ),
        Padding(
          padding: const EdgeInsets.all(12),
          child: TextField(
            decoration: const InputDecoration(
              hintText: 'Search',
              prefixIcon: Icon(Icons.search),
            ),
            onChanged: (text) => setState(() => _filter = text.toLowerCase()),
          ),
        ),
        Expanded(
          child: ListenableBuilder(
            listenable: widget.consult,
            builder: (_, _) => TabBarView(
              children: [
                _Choices(widget.consult, _filter, tests: true),
                _Choices(widget.consult, _filter, tests: false),
              ],
            ),
          ),
        ),
        SafeArea(
          top: false,
          minimum: const EdgeInsets.all(12),
          child: SizedBox(
            width: double.infinity,
            child: FilledButton(
              onPressed: () => Navigator.pop(context),
              child: const Text('Use selection'),
            ),
          ),
        ),
      ],
    ),
  );
}

class _Choices extends ConsumerWidget {
  const _Choices(this.consult, this.filter, {required this.tests});

  final ConsultController consult;
  final String filter;
  final bool tests;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final provider = tests ? labTestsProvider : labProfilesProvider;
    final value = ref.watch(provider);
    final rows = value.value;
    if (rows == null) {
      return Center(
        child: value.hasError
            ? TextButton(
                onPressed: () => ref.invalidate(provider),
                child: Text('${errorText(value.error!)} Tap to retry.'),
              )
            : const CircularProgressIndicator(),
      );
    }
    final draft = consult.draft;
    final selection = tests ? draft.tests : draft.profiles;
    final covered = tests
        ? profileTests(
            ref.watch(labProfilesProvider).value ?? const [],
            draft.profiles,
          )
        : const <int>{};
    final shown = [
      for (final row in rows)
        if ((row['name'] as String).toLowerCase().contains(filter)) row,
    ];
    return ListView.builder(
      itemCount: shown.length,
      itemBuilder: (context, index) {
        final row = shown[index];
        final id = row['id'] as int;
        final inProfile = covered.contains(id);
        return CheckboxListTile(
          title: Text(row['name'] as String),
          subtitle: switch ((tests, inProfile)) {
            (_, true) => const Text('In a selected profile'),
            (false, _) => Text('${row['testCount']} tests'),
            _ => null,
          },
          value: inProfile || selection.contains(id),
          onChanged: inProfile
              ? null
              : (checked) => consult.change(
                  (_) => checked! ? selection.add(id) : selection.remove(id),
                ),
        );
      },
    );
  }
}
