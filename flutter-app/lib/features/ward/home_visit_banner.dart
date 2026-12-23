import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/theme/app_theme.dart';
import '../../shared/widgets/app_card.dart';
import '../consult/consult_draft.dart';
import 'nurse_duty_api.dart';

/// "You have a home visit scheduled..." above the beds, when this nurse is
/// assigned one that has not completed. Starting/completing it never flips
/// duty pause/resume — it only changes what the duty chip shows while active.
class HomeVisitBanner extends ConsumerWidget {
  const HomeVisitBanner({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final visits = ref.watch(nurseHomeVisitsProvider).value ?? const <Json>[];
    if (visits.isEmpty) return const SizedBox.shrink();
    final scheme = Theme.of(context).colorScheme;
    return Padding(
      padding: const EdgeInsets.fromLTRB(16, 8, 16, 0),
      child: AppCard(
        borderColor: scheme.primary,
        padding: const EdgeInsets.all(AppSpace.md),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          spacing: AppSpace.sm,
          children: [
            for (final visit in visits) _HomeVisitRow(visit),
          ],
        ),
      ),
    );
  }
}

class _HomeVisitRow extends ConsumerWidget {
  const _HomeVisitRow(this.visit);

  final Json visit;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final scheme = Theme.of(context).colorScheme;
    final started = visit['startedAt'] != null;
    final visitId = visit['visitId'] as int;
    final patient = visit['patientName'] as String? ?? 'Patient';
    final when = visit['scheduledAt'] as String?;
    final address = visit['address'] as String?;
    return InkWell(
      onTap: () => context.push('/home-visit/$visitId'),
      child: Row(
        spacing: AppSpace.sm,
        children: [
          Icon(Icons.home_outlined, color: scheme.primary),
          Expanded(
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Text(
                  started
                      ? 'Home visit in progress — $patient'
                      : 'Home visit scheduled${when != null ? ' at $when' : ''} — $patient',
                  style: AppText.rowTitle,
                ),
                if (address != null)
                  Text(address, style: AppText.rowSubtitle.copyWith(color: scheme.onSurfaceVariant)),
                if (!started)
                  Text(
                    'Starting a home visit will not affect your duty status.',
                    style: AppText.rowSubtitle.copyWith(color: scheme.onSurfaceVariant),
                  ),
              ],
            ),
          ),
          FilledButton(
            onPressed: () => _act(context, ref, visitId, started),
            child: Text(started ? 'Complete' : 'Start'),
          ),
        ],
      ),
    );
  }

  Future<void> _act(BuildContext context, WidgetRef ref, int visitId, bool started) async {
    final api = ref.read(nurseDutyApiProvider);
    try {
      if (started) {
        await api.completeHomeVisit(visitId);
      } else {
        await api.startHomeVisit(visitId);
      }
      ref
        ..invalidate(nurseHomeVisitsProvider)
        ..invalidate(nurseDutyProvider);
    } catch (error) {
      if (context.mounted) {
        ScaffoldMessenger.of(context).showSnackBar(SnackBar(content: Text('$error')));
      }
    }
  }
}
