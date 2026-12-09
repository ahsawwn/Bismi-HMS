import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../../shared/theme/app_theme.dart';
import '../../../shared/widgets/app_card.dart';
import '../../../shared/widgets/async_list.dart';
import '../../consult/consult_draft.dart';
import 'blood_request_page.dart';
import 'lab_blood_api.dart';

/// Lab bench "Blood": available stock by group, then the open requests.
/// Tap a request to match, verify and issue.
class BloodBankPage extends ConsumerWidget {
  const BloodBankPage({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final dashboard = ref.watch(bloodDashboardProvider);
    if (dashboard.value?['settings']?['enabled'] == false) {
      return const Center(
        child: Padding(
          padding: EdgeInsets.all(24),
          child: Text('The blood bank is turned off in Settings.'),
        ),
      );
    }
    return AsyncList<List<Json>>(
      value: ref.watch(openBloodRequestsProvider),
      onRefresh: () async {
        ref.invalidate(bloodDashboardProvider);
        return ref.refresh(openBloodRequestsProvider.future);
      },
      emptyIcon: Icons.bloodtype_outlined,
      header: (_) => _StockCard(dashboard.value),
      empty: (_) => 'No open blood requests.',
      items: (requests) => [
        SectionHeader('Open requests', count: requests.length),
        for (final r in requests) _RequestCard(r),
      ],
    );
  }
}

class _StockCard extends StatelessWidget {
  const _StockCard(this.dashboard);

  final Json? dashboard;

  @override
  Widget build(BuildContext context) {
    final muted = Theme.of(context).colorScheme.onSurfaceVariant;
    final byGroup = <String, Map<String, int>>{};
    for (final cell in (dashboard?['inventory'] as List? ?? []).cast<Json>()) {
      if (cell['status'] != 'available') continue;
      final group = byGroup.putIfAbsent(cell['bloodGroup'] as String, () => {});
      group[cell['component'] as String] = cell['count'] as int;
    }
    return AppCard(
      padding: const EdgeInsets.all(AppSpace.lg),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        spacing: AppSpace.sm,
        children: [
          const Text('Available stock', style: AppText.heading),
          if (dashboard == null) const LinearProgressIndicator(),
          for (final group in bloodGroups)
            Row(
              children: [
                SizedBox(
                  width: 48,
                  child: Text(group, style: AppText.rowTitle),
                ),
                Expanded(
                  child: Text(
                    byGroup[group] == null
                        ? 'None'
                        : [
                            for (final e in byGroup[group]!.entries)
                              '${componentLabel(e.key)} ${e.value}',
                          ].join(' · '),
                    style: TextStyle(
                      color: byGroup[group] == null ? muted : null,
                      fontFeatures: AppText.tabular,
                    ),
                  ),
                ),
              ],
            ),
          Text(
            'Receive, discard and return units on the desktop.',
            style: TextStyle(color: muted, fontSize: 12),
          ),
        ],
      ),
    );
  }
}

class _RequestCard extends StatelessWidget {
  const _RequestCard(this.request);

  final Json request;

  @override
  Widget build(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
    final urgent = request['urgency'] != 'routine';
    final need = request['unitsRequested'] as int;
    return AppCard(
      padding: const EdgeInsets.all(AppSpace.lg),
      borderColor: urgent ? scheme.error : null,
      semanticLabel: request['patientName'] as String,
      onTap: () => Navigator.of(context).push(
        MaterialPageRoute<void>(
          builder: (_) => BloodRequestPage(request: request),
        ),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        spacing: AppSpace.xs,
        children: [
          Text(request['patientName'] as String, style: AppText.rowTitle),
          Text(
            '$need × ${componentLabel(request['component'])} · '
            '${request['patientBloodGroup'] ?? 'group unknown'} · '
            '${(request['urgency'] as String).toUpperCase()}',
          ),
          Text(
            'Matched ${request['matchedCount']} · verified '
            '${request['verifiedCount']} · issued ${request['issuedCount']}',
            style: TextStyle(color: scheme.onSurfaceVariant, fontSize: 13),
          ),
        ],
      ),
    );
  }
}
