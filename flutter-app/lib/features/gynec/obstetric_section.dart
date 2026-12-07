import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../consult/consult_draft.dart';
import '../consult/section_card.dart';
import 'anc_form.dart';
import 'gynec_api.dart';
import 'ultrasound_screen.dart';

const _scanLabels = {
  'obstetric_early': 'Early pregnancy scan',
  'obstetric_dating': 'Dating scan',
  'obstetric_anomaly': 'Anomaly scan',
  'obstetric_growth': 'Growth scan',
  'obstetric_doppler': 'Doppler scan',
  'pelvic': 'Pelvic ultrasound',
  'transvaginal': 'Transvaginal ultrasound',
  'follicular_study': 'Follicular study',
  'other': 'Other',
};
String scanLabel(String? type) => _scanLabels[type] ?? 'Ultrasound';

/// "Obstetric / Gynec" in the phone consult. Shown only when the server turns
/// the workflow on for this doctor. New pregnancy records start on the desktop.
class ObstetricSection extends ConsumerWidget {
  const ObstetricSection({
    super.key,
    required this.visitId,
    required this.locked,
  });

  final int visitId;
  final bool locked;

  Future<void> _openScan(
    BuildContext context,
    WidgetRef ref,
    Json gynec, [
    Json? report,
  ]) async {
    closeKeyboard();
    await Navigator.of(context).push(
      MaterialPageRoute<void>(
        fullscreenDialog: true,
        builder: (_) => UltrasoundScreen(
          patientId: gynec['patientId'] as int,
          visitId: visitId,
          pregnancy: gynec['activePregnancy'] as Json?,
          report: report,
        ),
      ),
    );
    ref.invalidate(gynecContextProvider(visitId));
  }

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final data = ref.watch(gynecContextProvider(visitId)).value;
    if (data == null ||
        data['enabled'] != true ||
        data['patientGender'] == 'male' ||
        data['patientId'] == null) {
      return const SizedBox.shrink();
    }
    final pregnancy = data['activePregnancy'] as Json?;
    final scans = (data['ultrasounds'] as List).cast<Json>();
    final scheme = Theme.of(context).colorScheme;
    return SectionCard(
      title: 'Obstetric / Gynec',
      summary: pregnancy == null
          ? 'No active pregnancy'
          : pregnancyLine(pregnancy),
      children: [
        if (pregnancy == null)
          const Text(
            'No active pregnancy record. Start one on the desktop if needed.',
          )
        else ...[
          Text(
            pregnancyLine(pregnancy),
            style: Theme.of(context).textTheme.titleSmall,
          ),
          if (pregnancy['highRisk'] == true)
            Text(
              'High risk: ${(pregnancy['highRiskReasons'] as List).join(' · ')}',
              style: TextStyle(color: scheme.error),
            ),
          const SizedBox(height: 8),
          AncForm(
            pregnancyId: pregnancy['id'] as int,
            visitId: visitId,
            anc: data['anc'] as Json?,
            locked: locked,
          ),
        ],
        for (final scan in scans)
          ListTile(
            contentPadding: EdgeInsets.zero,
            title: Text(scanLabel(scan['scanType'] as String?)),
            subtitle: Text(scan['signedAt'] == null ? 'Draft' : 'Signed'),
            trailing: const Icon(Icons.chevron_right),
            onTap: () => _openScan(context, ref, data, scan),
          ),
        if (!locked)
          OutlinedButton.icon(
            onPressed: () => _openScan(context, ref, data),
            icon: const Icon(Icons.monitor_heart_outlined),
            label: Text(
              pregnancy == null
                  ? 'Pelvic ultrasound report'
                  : 'Ultrasound report',
            ),
          ),
      ],
    );
  }
}
