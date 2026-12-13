import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/models/lab_order.dart';
import '../../shared/theme/app_theme.dart';
import '../../shared/time.dart';
import '../../shared/widgets/app_card.dart';
import '../../shared/widgets/async_list.dart';
import '../../shared/widgets/status_badge.dart';
import 'lab_api.dart';
import 'lab_groups.dart';
import '../documents/recent_documents_card.dart';
import '../earnings/earnings_card.dart';
import '../referrals/referral_tests_button.dart';
import '../vials/dispatch_button.dart';

class LabQueueScreen extends ConsumerWidget {
  const LabQueueScreen({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    return AsyncList<List<LabOrderSummary>>(
      value: ref.watch(labOrdersProvider),
      onRefresh: () => ref.refresh(labOrdersProvider.future),
      empty: (_) => 'No pending lab orders.',
      emptyIcon: Icons.science_outlined,
      header: (_) => const Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          EarningsCard(role: 'lab'),
          ReferralTestsButton(),
          DispatchButton(),
          RecentDocumentsCard(),
        ],
      ),
      items: (orders) {
        final groups = pendingByVisit(orders);
        final started = [
          for (final g in groups)
            if (g.started) g,
        ];
        final waiting = [
          for (final g in groups)
            if (!g.started) g,
        ];
        return [
          if (started.isNotEmpty) ...[
            SectionHeader('In progress', count: started.length),
            for (final group in started) _VisitCard(group),
          ],
          if (waiting.isNotEmpty) ...[
            SectionHeader('Pending', count: waiting.length),
            for (final group in waiting) _VisitCard(group),
          ],
        ];
      },
    );
  }
}

class _VisitCard extends StatelessWidget {
  const _VisitCard(this.group);

  final LabVisitGroup group;

  @override
  Widget build(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
    final muted = scheme.onSurfaceVariant;
    void open(LabOrderSummary order) => context.push('/lab/order/${order.id}');
    final single = group.orders.length == 1;
    return AppCard(
      onTap: () => open(group.orders.first),
      semanticLabel: group.patientName,
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          Padding(
            padding: const EdgeInsets.all(AppSpace.lg),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              spacing: AppSpace.xs,
              children: [
                Row(
                  spacing: AppSpace.sm,
                  children: [
                    Expanded(
                      child: Text(
                        group.patientName,
                        maxLines: 1,
                        overflow: TextOverflow.ellipsis,
                        style: AppText.rowTitle,
                      ),
                    ),
                    Icon(Icons.schedule, size: 16, color: muted),
                    Text(
                      waitText(group.oldestAt),
                      style: AppText.rowSubtitle.copyWith(
                        color: muted,
                        fontFeatures: AppText.tabular,
                      ),
                    ),
                  ],
                ),
                Text(
                  group.visitText,
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                  style: AppText.rowSubtitle.copyWith(color: muted),
                ),
                const SizedBox(height: AppSpace.xs),
                Wrap(
                  spacing: AppSpace.sm,
                  runSpacing: AppSpace.xs,
                  children: [
                    StatusBadge(testsText(group.testCount)),
                    if (group.started)
                      StatusBadge('In progress', color: scheme.primary),
                  ],
                ),
              ],
            ),
          ),
          if (!single)
            for (final order in group.orders) ...[
              const Divider(indent: AppSpace.lg),
              ListTile(
                minTileHeight: 52,
                leading: const Icon(Icons.science_outlined, size: 20),
                title: Text(
                  'Order #${order.id} · ${testsText(order.testCount)}',
                  style: AppText.body,
                ),
                subtitle: Text(waitText(order.orderedAt)),
                trailing: const Icon(Icons.chevron_right),
                onTap: () => open(order),
              ),
            ],
        ],
      ),
    );
  }
}
