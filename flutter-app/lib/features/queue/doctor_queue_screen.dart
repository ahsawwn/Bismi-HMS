import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/models/visit_token.dart';
import '../../shared/theme/app_theme.dart';
import '../../shared/time.dart';
import '../../shared/widgets/app_card.dart';
import '../../shared/widgets/async_list.dart';
import '../../shared/widgets/token_badge.dart';
import '../call_staff/call_fab.dart';
import 'call_next.dart';
import 'queue_api.dart';
import 'token_card.dart';
import '../documents/recent_documents_card.dart';
import '../earnings/earnings_card.dart';
import 'doctor_iv_orders_screen.dart';
import 'duty_status.dart';

class DoctorQueueScreen extends ConsumerWidget {
  const DoctorQueueScreen({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final queue = ref.watch(doctorQueueProvider);
    final group = queue.value;
    return Scaffold(
      floatingActionButton: const CallStaffFab(),
      bottomNavigationBar: group == null ? null : CallNextButton(group: group),
      body: AsyncList<QueueGroup?>(
        value: queue,
        onRefresh: () => ref.refresh(doctorQueueProvider.future),
        empty: (group) => group == null
            ? 'No doctor profile is linked to this login.'
            : 'No patients are waiting.',
        items: (group) => [
          if (group != null) ...[
            if (group.inConsult case final token?) ...[
              const SectionHeader('In consultation'),
              TokenCard(token, key: ValueKey(token.id)),
            ],
            if (group.waiting.isNotEmpty)
              SectionHeader('Waiting', count: group.waiting.length),
            for (final token in group.waiting)
              TokenCard(token, key: ValueKey(token.id)),
            if (group.recentlyDone.isNotEmpty)
              _RecentlyDone(group.recentlyDone),
            const RecentDocumentsCard(),
          ],
        ],
        header: (group) => group == null
            ? null
            : Column(
                crossAxisAlignment: CrossAxisAlignment.stretch,
                children: [
                  const EarningsCard(role: 'doctor'),
                  const DoctorIvCard(),
                  _QueueTitle(group),
                ],
              ),
      ),
    );
  }
}

class _QueueTitle extends StatelessWidget {
  const _QueueTitle(this.group);

  final QueueGroup group;

  @override
  Widget build(BuildContext context) {
    final count = group.waiting.length + (group.inConsult == null ? 0 : 1);
    return Padding(
      padding: const EdgeInsets.fromLTRB(4, 0, 4, 4),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        spacing: 2,
        children: [
          Row(
            spacing: AppSpace.sm,
            children: [
              Text(
                "Today's Queue",
                style: Theme.of(context).textTheme.titleLarge,
              ),
              CountPill(count),
              const Spacer(),
              const DutyStatusChip(),
            ],
          ),
          Text(group.doctorName, style: Theme.of(context).textTheme.bodySmall),
        ],
      ),
    );
  }
}

/// Today's finished patients, folded away at the bottom.
class _RecentlyDone extends StatelessWidget {
  const _RecentlyDone(this.tokens);

  final List<VisitToken> tokens;

  @override
  Widget build(BuildContext context) {
    final muted = Theme.of(context).colorScheme.onSurfaceVariant;
    return AppCard(
      child: ExpansionTile(
        shape: const Border(),
        minTileHeight: 52,
        leading: Icon(Icons.task_alt_outlined, size: 20, color: muted),
        title: Text('Recently done · ${tokens.length}', style: AppText.label),
        children: [
          for (final token in tokens)
            ListTile(
              minTileHeight: 48,
              leading: TokenBadge(token.tokenLabel),
              title: Text(token.patientName, style: AppText.body),
              trailing: token.calledAt == null
                  ? null
                  : Text(
                      clockText(token.calledAt!),
                      style: AppText.caption.copyWith(color: muted),
                    ),
            ),
        ],
      ),
    );
  }
}
