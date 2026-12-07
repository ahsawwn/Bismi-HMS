import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/time.dart';
import '../../shared/widgets/app_messages.dart';
import '../../shared/widgets/confirm.dart';
import '../consult/consult_draft.dart';
import '../gynec/pregnancy_tile.dart';
import '../patients/patient_header.dart';
import 'vitals_badge.dart';
import 'ward_api.dart';

/// Demographics, allergies banner, stay facts and an urgent "Call Doctor".
class OverviewTab extends ConsumerWidget {
  const OverviewTab(this.detail, {super.key});

  final Json detail;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final doctorUserId = detail['doctorUserId'] as int?;
    final doctor = detail['doctorName'] as String?;
    return ListView(
      padding: const EdgeInsets.only(bottom: 96),
      children: [
        PatientHeader(detail),
        const Divider(),
        ListTile(
          leading: const Icon(Icons.bed_outlined),
          title: Text('${detail['wardName']} · bed ${detail['bedNumber']}'),
          subtitle: Text(
            'Admitted ${dateClockText(detail['admittedOn'] as String)}',
          ),
        ),
        ListTile(
          leading: const Icon(Icons.medical_services_outlined),
          title: Text(doctor == null ? 'No admitting doctor' : 'Dr $doctor'),
          subtitle: const Text('Admitting doctor'),
        ),
        PregnancyTile(detail['admissionId'] as int),
        ListTile(
          leading: const Icon(Icons.monitor_heart_outlined),
          title: const Text('Vitals'),
          subtitle: Align(
            alignment: Alignment.centerLeft,
            child: VitalsBadge(detail['lastVitalsAt'] as String?),
          ),
        ),
        Padding(
          padding: const EdgeInsets.all(16),
          child: FilledButton.icon(
            style: FilledButton.styleFrom(
              backgroundColor: Theme.of(context).colorScheme.error,
              foregroundColor: Theme.of(context).colorScheme.onError,
              minimumSize: const Size.fromHeight(52),
            ),
            onPressed: doctorUserId == null || detail['status'] != 'admitted'
                ? null
                : () => _callDoctor(
                    context,
                    ref,
                    doctorUserId,
                    doctor ?? 'doctor',
                  ),
            icon: const Icon(Icons.phone_in_talk),
            label: Text(
              doctorUserId == null
                  ? 'Doctor has no login'
                  : 'Call Doctor (urgent)',
            ),
          ),
        ),
      ],
    );
  }

  Future<void> _callDoctor(
    BuildContext context,
    WidgetRef ref,
    int userId,
    String doctor,
  ) async {
    final message =
        'Bed ${detail['bedNumber']} · ${detail['patientName']}: please come to the ward';
    final yes = await confirm(
      context,
      title: 'Call Dr $doctor?',
      message: 'Their phone rings full screen.\n\n$message',
      action: 'Call now',
    );
    if (!yes) return;
    try {
      await ref
          .read(wardApiProvider)
          .callDoctor(userId, message, detail['visitId'] as int?);
      showMessage('Calling Dr $doctor');
    } catch (error) {
      showFailure(error);
    }
  }
}
