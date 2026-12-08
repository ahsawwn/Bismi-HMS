import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/api/api_exception.dart';
import '../lab_catalog/lab_catalog_browser.dart';
import '../lab_catalog/lab_catalog_logic.dart';
import 'consult_api.dart';
import 'consult_controller.dart';
import 'consult_draft.dart';

/// The tests that the [selected] profiles already include.
Set<int> profileTests(List<Json> profiles, Set<int> selected) =>
    coveredTests(profiles, selected);

/// The consult's lab picker: the same grouped, searchable list as the
/// desktop. Doctors never see prices.
Future<void> showLabPicker(BuildContext context, ConsultController consult) =>
    showModalBottomSheet<void>(
      context: context,
      isScrollControlled: true,
      useSafeArea: true,
      builder: (context) => FractionallySizedBox(
        heightFactor: 0.92,
        child: Padding(
          padding: MediaQuery.viewInsetsOf(context),
          child: _LabPicker(consult),
        ),
      ),
    );

class _LabPicker extends ConsumerWidget {
  const _LabPicker(this.consult);

  final ConsultController consult;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final tests = ref.watch(labTestsProvider);
    final profiles = ref.watch(labProfilesProvider);
    final error = tests.error ?? profiles.error;
    final ready = tests.value != null && profiles.value != null;
    return Column(
      children: [
        Expanded(
          child: switch ((ready, error)) {
            (true, _) => ListenableBuilder(
              listenable: consult,
              builder: (_, _) => _browser(tests.value!, profiles.value!),
            ),
            (false, final Object error) => Center(
              child: TextButton(
                onPressed: () {
                  ref.invalidate(labTestsProvider);
                  ref.invalidate(labProfilesProvider);
                },
                child: Text('${errorText(error)} Tap to retry.'),
              ),
            ),
            _ => const Center(child: CircularProgressIndicator()),
          },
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
    );
  }

  Widget _browser(List<Json> tests, List<Json> profiles) {
    final draft = consult.draft;
    return LabCatalogBrowser(
      tests: tests,
      profiles: profiles,
      selectedTests: draft.tests,
      selectedProfiles: draft.profiles,
      showPrices: false,
      onTest: (id, add) => consult.change(
        (_) => add ? draft.tests.add(id) : draft.tests.remove(id),
      ),
      onProfile: (id, add) => consult.change((_) {
        if (add) {
          draft.profiles.add(id);
          draft.tests.removeAll(coveredTests(profiles, {id}));
        } else {
          draft.profiles.remove(id);
        }
      }),
    );
  }
}
