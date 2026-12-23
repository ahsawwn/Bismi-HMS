import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';
import 'package:material_ui/material_ui.dart';
import 'package:url_launcher/url_launcher.dart';

import '../../shared/widgets/app_messages.dart';
import '../../shared/widgets/error_card.dart';
import '../../shared/widgets/skeleton.dart';
import '../../shared/widgets/sticky_action_bar.dart';
import '../../shared/models/user.dart';
import '../auth/auth_controller.dart';
import '../auth/auth_state.dart';
import '../consult/consult_draft.dart';
import '../opd_vitals/opd_vitals_screen.dart';
import '../ward/nurse_duty_api.dart';
import 'home_visit_api.dart';

/// Shared by the doctor's and nurse's task tap (whichever of them is
/// assigned re-authorizes server-side, so both actors open the same
/// screen). Admin reads it too, read-only for the start/complete actions.
class HomeVisitScreen extends ConsumerWidget {
  const HomeVisitScreen(this.visitId, {super.key});

  final int visitId;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final visit = ref.watch(homeVisitProvider(visitId));
    return Scaffold(
      appBar: AppBar(title: const Text('Home visit')),
      body: switch (visit) {
        AsyncValue(:final error?) when visit.value == null =>
          ErrorView(error, onRetry: () => ref.invalidate(homeVisitProvider(visitId))),
        AsyncValue(:final value?) => _Body(visitId, value),
        _ => const SkeletonList(count: 3),
      },
    );
  }
}

class _Body extends ConsumerWidget {
  const _Body(this.visitId, this.visit);

  final int visitId;
  final Json visit;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final scheme = Theme.of(context).colorScheme;
    final startedAt = visit['startedAt'] as String?;
    final endedAt = visit['endedAt'] as String?;
    final address = visit['address'] as String?;
    final isDoctor = ref.watch(
      authProvider.select((auth) => auth is SignedIn && auth.user.role == UserRole.doctor),
    );
    final isNurse = ref.watch(
      authProvider.select((auth) => auth is SignedIn && auth.user.role == UserRole.nurse),
    );

    return Column(
      children: [
        Expanded(
          child: ListView(
            padding: const EdgeInsets.fromLTRB(16, 16, 16, 16),
            children: [
              Card(
                child: Padding(
                  padding: const EdgeInsets.all(16),
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    spacing: 6,
                    children: [
                      Text(visit['patientName'] as String, style: Theme.of(context).textTheme.titleMedium),
                      if (address != null)
                        InkWell(
                          onTap: () => _openMaps(address),
                          child: Row(
                            spacing: 6,
                            children: [
                              Icon(Icons.location_on_outlined, size: 18, color: scheme.primary),
                              Expanded(
                                child: Text(address, style: TextStyle(color: scheme.primary)),
                              ),
                            ],
                          ),
                        ),
                      if (visit['scheduledAt'] != null)
                        Text('Scheduled: ${visit['scheduledAt']}'),
                      if (visit['doctorName'] != null) Text('Doctor: Dr ${visit['doctorName']}'),
                      if (visit['nurseName'] != null) Text('Nurse: ${visit['nurseName']}'),
                      if ((visit['notes'] as String?)?.isNotEmpty ?? false)
                        Text(visit['notes'] as String, style: TextStyle(color: scheme.onSurfaceVariant)),
                    ],
                  ),
                ),
              ),
              const SizedBox(height: 12),
              _TimelineTile(label: 'Started', at: startedAt),
              _TimelineTile(label: 'Completed', at: endedAt),
              if (visit['durationMinutes'] != null)
                Text('Duration: ${visit['durationMinutes']} min', style: TextStyle(color: scheme.onSurfaceVariant)),
            ],
          ),
        ),
        StickyActionBar(
          child: Row(
            spacing: 8,
            children: [
              if (isDoctor && startedAt != null && endedAt == null)
                Expanded(
                  child: OutlinedButton(
                    onPressed: () => context.push('/doctor/visit/$visitId'),
                    child: const Text('Consult'),
                  ),
                ),
              if (isNurse && startedAt != null && endedAt == null)
                Expanded(
                  child: OutlinedButton(
                    onPressed: () => showOpdVitalsForm(context, {
                      'visitId': visitId,
                      'patientName': visit['patientName'],
                    }),
                    child: const Text('Record vitals'),
                  ),
                ),
              Expanded(
                child: endedAt != null
                    ? const FilledButton(onPressed: null, child: Text('Completed'))
                    : startedAt == null
                    ? FilledButton(
                        onPressed: () async {
                          try {
                            await ref.read(nurseDutyApiProvider).startHomeVisit(visitId);
                            ref.invalidate(homeVisitProvider(visitId));
                          } catch (error) {
                            showFailure(error);
                          }
                        },
                        child: const Text('Start home visit'),
                      )
                    : FilledButton(
                        onPressed: () async {
                          try {
                            await ref.read(nurseDutyApiProvider).completeHomeVisit(visitId);
                            ref.invalidate(homeVisitProvider(visitId));
                          } catch (error) {
                            showFailure(error);
                          }
                        },
                        child: const Text('Complete home visit'),
                      ),
              ),
            ],
          ),
        ),
      ],
    );
  }

  Future<void> _openMaps(String address) async {
    final uri = Uri.https('www.google.com', '/maps/search/', {'api': '1', 'query': address});
    await launchUrl(uri, mode: LaunchMode.externalApplication);
  }
}

class _TimelineTile extends StatelessWidget {
  const _TimelineTile({required this.label, required this.at});

  final String label;
  final String? at;

  @override
  Widget build(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
    return ListTile(
      contentPadding: EdgeInsets.zero,
      leading: Icon(
        at != null ? Icons.check_circle : Icons.radio_button_unchecked,
        color: at != null ? scheme.primary : scheme.outline,
      ),
      title: Text(label),
      trailing: at != null ? Text(at!, style: TextStyle(color: scheme.onSurfaceVariant)) : null,
    );
  }
}
