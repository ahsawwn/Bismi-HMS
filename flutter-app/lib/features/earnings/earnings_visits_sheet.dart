import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/money.dart';
import '../../shared/theme/app_theme.dart';
import 'earnings_api.dart';

/// The visits behind one day's share, in a bottom sheet.
Future<void> showEarningsVisits(BuildContext context, String date) =>
    showModalBottomSheet<void>(
      context: context,
      isScrollControlled: true,
      showDragHandle: true,
      builder: (_) => _VisitsSheet(date),
    );

class _VisitsSheet extends ConsumerWidget {
  const _VisitsSheet(this.date);

  final String date;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final visits = ref.watch(myEarningsVisitsProvider(date));
    final muted = Theme.of(context).colorScheme.onSurfaceVariant;
    return DraggableScrollableSheet(
      expand: false,
      initialChildSize: 0.6,
      builder: (context, controller) => visits.when(
        loading: () => const Center(child: CircularProgressIndicator()),
        error: (error, _) => Center(child: Text('$error')),
        data: (rows) {
          final shared = [
            for (final row in rows)
              if (((row['sharePaise'] as num?) ?? 0) != 0) row,
          ];
          return ListView(
            controller: controller,
            padding: const EdgeInsets.all(AppSpace.lg),
            children: [
              Text(date, style: AppText.heading),
              const SizedBox(height: AppSpace.sm),
              if (shared.isEmpty) const Text('No visits with a share.'),
              for (final row in shared)
                ListTile(
                  contentPadding: EdgeInsets.zero,
                  title: Text('${row['patientName']}', style: AppText.body),
                  subtitle: Text(
                    [
                      'Visit #${row['visitId']}',
                      if (row['visitType'] == 'home_visit') 'Home visit',
                      ?row['doctorName'] as String?,
                    ].join(' · '),
                    style: AppText.caption.copyWith(color: muted),
                  ),
                  trailing: Text(
                    formatMoney((row['sharePaise'] as num).toInt()),
                    style: AppText.label.copyWith(
                      fontFeatures: AppText.tabular,
                    ),
                  ),
                ),
            ],
          );
        },
      ),
    );
  }
}
