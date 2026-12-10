import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/money.dart';
import '../../shared/theme/app_theme.dart';
import '../../shared/widgets/app_card.dart';
import 'earnings_api.dart';

/// "Today's Earnings" on the doctor queue and the lab bench. Hidden for staff
/// paid a base salary only (no share), and while loading or offline.
class EarningsCard extends ConsumerWidget {
  const EarningsCard({super.key, required this.role});

  /// Route prefix of the shell (`doctor` or `lab`).
  final String role;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final earnings = ref.watch(todayEarningsProvider).value;
    if (earnings == null || !earnings.show) return const SizedBox.shrink();
    final muted = Theme.of(context).colorScheme.onSurfaceVariant;
    return Padding(
      padding: const EdgeInsets.only(bottom: AppSpace.sm),
      child: AppCard(
        onTap: () => context.push('/$role/earnings'),
        semanticLabel: "Today's earnings",
        padding: const EdgeInsets.all(AppSpace.md),
        child: Row(
          children: [
            Expanded(
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                spacing: 2,
                children: [
                  Text(
                    "Today's Earnings: ${formatMoney(earnings.totalShare)}",
                    style: AppText.heading.copyWith(
                      fontFeatures: AppText.tabular,
                    ),
                  ),
                  Text(
                    breakdownLine(earnings),
                    style: AppText.caption.copyWith(
                      color: muted,
                      fontFeatures: AppText.tabular,
                    ),
                  ),
                ],
              ),
            ),
            Icon(Icons.chevron_right, color: muted),
          ],
        ),
      ),
    );
  }
}

/// "Consult Rs 1,500.00 · Lab Rs 300.00 · Home visits Rs 800.00 · Base Rs
/// 80,000.00/month"; staff only have a lab share.
String breakdownLine(MyEarnings earnings) => [
  if (earnings.isDoctor)
    'Consult ${formatMoney(earnings.sum('consultationSharePaise'))}',
  'Lab ${formatMoney(earnings.sum('labSharePaise'))}',
  if (earnings.isDoctor)
    'Home visits ${formatMoney(earnings.sum('homeVisitSharePaise'))}',
  if (earnings.baseMonthly > 0)
    'Base ${formatMoney(earnings.baseMonthly)}/month',
].join(' · ');
