import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/theme/tokens.dart';
import '../../shared/widgets/app_card.dart';
import '../../shared/widgets/error_card.dart';
import '../../shared/widgets/skeleton.dart';
import '../consult/consult_draft.dart';
import '../registration/new_patient_fab.dart';
import 'appointments_list.dart';
import 'today_api.dart';
import 'today_cards.dart';
import 'today_sections.dart';
import 'today_tiles.dart';
import '../documents/recent_documents_card.dart';

/// The admin or reception phone board. Admin is read-only; reception also
/// gets Register Patient / New Visit shortcuts (no payments, no printing).
class TodayScreen extends ConsumerWidget {
  const TodayScreen({super.key, required this.role});

  /// `admin` or `reception`.
  final String role;

  bool get _reception => role == 'reception';

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final summary = ref.watch(todaySummaryProvider);
    final data = summary.value;
    if (data == null) {
      return summary.hasError
          ? ErrorView(
              summary.error!,
              onRetry: () => ref.invalidate(todaySummaryProvider),
            )
          : const SkeletonList(count: 5);
    }
    final appointments = _reception
        ? ref.watch(appointmentsTodayProvider).value
        : null;
    return RefreshIndicator(
      onRefresh: () {
        ref.invalidate(appointmentsTodayProvider);
        return ref.refresh(todaySummaryProvider.future);
      },
      child: ListView(
        padding: const EdgeInsets.fromLTRB(
          AppSpace.lg,
          AppSpace.md,
          AppSpace.lg,
          AppSpace.xxl,
        ),
        children: [
          if (_reception) ...[
            const ReceptionQuickActions(),
            const SizedBox(height: AppSpace.md),
          ],
          ShiftStatusCard((data['shifts'] as List).cast<Json>()),
          const SizedBox(height: AppSpace.sm),
          StatGrid(
            _reception
                ? receptionTiles(context, data)
                : adminTiles(context, data),
          ),
          if (_reception) ...[
            SectionHeader('Appointments today', count: appointments?.length),
            const SizedBox(height: AppSpace.sm),
            appointments == null
                ? const SkeletonList(count: 2)
                : AppointmentsList(appointments, role: role),
            const SizedBox(height: AppSpace.sm),
            Card(
              child: ListTile(
                leading: const Icon(Icons.biotech_outlined),
                title: const Text('Lab tests & prices'),
                subtitle: const Text(
                  'Browse only; orders are placed at the desk',
                ),
                trailing: const Icon(Icons.chevron_right),
                onTap: () => context.push('/reception/lab-tests'),
              ),
            ),
          ] else ...[
            const SectionHeader('Alerts'),
            const SizedBox(height: AppSpace.sm),
            AlertsSection(data['alerts'] as Json),
            const SectionHeader('Recent activity'),
            const SizedBox(height: AppSpace.sm),
            ActivityList((data['activity'] as List).cast<Json>(), role: role),
          ],
          const SizedBox(height: AppSpace.md),
          const RecentDocumentsCard(),
        ],
      ),
    );
  }
}
