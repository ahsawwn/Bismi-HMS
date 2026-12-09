import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/api/api_exception.dart';
import '../consult/consult_api.dart';
import '../lab_catalog/lab_catalog_browser.dart';
import '../lab_catalog/lab_catalog_logic.dart';

/// The shared grouped test list, without prices (lab never sees money).
/// Adding a profile drops the single tests it already covers.
class LabWalkinTests extends ConsumerWidget {
  const LabWalkinTests({
    super.key,
    required this.tests,
    required this.profiles,
    required this.onChanged,
  });

  final Set<int> tests;
  final Set<int> profiles;
  final VoidCallback onChanged;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final catalog = ref.watch(labTestsProvider);
    final bundles = ref.watch(labProfilesProvider);
    final error = catalog.error ?? bundles.error;
    if (error != null) {
      return Center(
        child: TextButton(
          onPressed: () {
            ref.invalidate(labTestsProvider);
            ref.invalidate(labProfilesProvider);
          },
          child: Text('${errorText(error)} Tap to retry.'),
        ),
      );
    }
    final (allTests, allProfiles) = (catalog.value, bundles.value);
    if (allTests == null || allProfiles == null) {
      return const Center(child: CircularProgressIndicator());
    }
    return LabCatalogBrowser(
      tests: allTests,
      profiles: allProfiles,
      selectedTests: tests,
      selectedProfiles: profiles,
      showPrices: false,
      onTest: (id, add) {
        add ? tests.add(id) : tests.remove(id);
        onChanged();
      },
      onProfile: (id, add) {
        if (add) {
          profiles.add(id);
          tests.removeAll(coveredTests(allProfiles, {id}));
        } else {
          profiles.remove(id);
        }
        onChanged();
      },
    );
  }
}
