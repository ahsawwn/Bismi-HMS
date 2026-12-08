import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/money.dart';
import '../../shared/theme/tokens.dart';
import '../../shared/widgets/error_card.dart';
import '../../shared/widgets/skeleton.dart';
import '../consult/consult_api.dart';
import '../patients/desk_quick_actions.dart';
import 'lab_catalog_browser.dart';
import 'lab_catalog_logic.dart';

/// Reception's view-only price list. Tests can be picked to quote a total,
/// but nothing is ordered from the phone: orders are placed at the desk.
class LabTestsScreen extends ConsumerStatefulWidget {
  const LabTestsScreen({super.key});

  @override
  ConsumerState<LabTestsScreen> createState() => _LabTestsScreenState();
}

class _LabTestsScreenState extends ConsumerState<LabTestsScreen> {
  final _tests = <int>{};
  final _profiles = <int>{};

  @override
  Widget build(BuildContext context) {
    final tests = ref.watch(labTestsProvider);
    final profiles = ref.watch(labProfilesProvider);
    final error = tests.error ?? profiles.error;
    return Scaffold(
      appBar: AppBar(title: const Text('Lab tests & prices')),
      body: Column(
        children: [
          const DeskOnlyBanner(
            'View only — lab orders are placed at the reception desk.',
          ),
          Expanded(
            child: switch ((tests.value, profiles.value)) {
              (final t?, final p?) => LabCatalogBrowser(
                tests: t,
                profiles: p,
                selectedTests: _tests,
                selectedProfiles: _profiles,
                showPrices: true,
                onTest: (id, add) =>
                    setState(() => add ? _tests.add(id) : _tests.remove(id)),
                onProfile: (id, add) => setState(() {
                  if (add) {
                    _profiles.add(id);
                    _tests.removeAll(coveredTests(p, {id}));
                  } else {
                    _profiles.remove(id);
                  }
                }),
              ),
              _ when error != null => ErrorView(
                error,
                onRetry: () {
                  ref.invalidate(labTestsProvider);
                  ref.invalidate(labProfilesProvider);
                },
              ),
              _ => const SkeletonList(count: 6),
            },
          ),
        ],
      ),
      bottomNavigationBar: _tests.isEmpty && _profiles.isEmpty
          ? null
          : _Estimate(
              totals: orderTotals(
                tests.value ?? const [],
                profiles.value ?? const [],
                _tests,
                _profiles,
              ),
              count: _tests.length + _profiles.length,
              onClear: () => setState(() {
                _tests.clear();
                _profiles.clear();
              }),
            ),
    );
  }
}

class _Estimate extends StatelessWidget {
  const _Estimate({
    required this.totals,
    required this.count,
    required this.onClear,
  });

  final (int, int) totals;
  final int count;
  final VoidCallback onClear;

  @override
  Widget build(BuildContext context) {
    final (tests, profiles) = totals;
    return SafeArea(
      child: Material(
        elevation: 3,
        child: Padding(
          padding: const EdgeInsets.fromLTRB(
            AppSpace.lg,
            AppSpace.md,
            AppSpace.sm,
            AppSpace.md,
          ),
          child: Row(
            children: [
              Expanded(
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  mainAxisSize: MainAxisSize.min,
                  children: [
                    Text(
                      'Estimate · $count item${count == 1 ? '' : 's'}',
                      style: AppText.label,
                    ),
                    Text(
                      'Tests ${formatMoney(tests)} · Profiles ${formatMoney(profiles)}',
                      style: AppText.caption,
                    ),
                    Text(
                      'Total ${formatMoney(tests + profiles)}',
                      style: AppText.money,
                    ),
                    Text('Submit at the desk', style: AppText.caption),
                  ],
                ),
              ),
              TextButton(onPressed: onClear, child: const Text('Clear')),
            ],
          ),
        ),
      ),
    );
  }
}
