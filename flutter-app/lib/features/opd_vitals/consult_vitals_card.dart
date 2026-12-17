import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/theme/app_theme.dart';
import '../../shared/time.dart';
import '../../shared/widgets/app_messages.dart';
import '../consult/consult_api.dart';
import '../consult/section_card.dart';
import '../ward/vitals_form.dart';
import 'opd_vitals_api.dart';
import 'opd_vitals_rules.dart';
import 'vitals_badges_row.dart';
import 'vitals_history_sheet.dart';

/// The doctor's read-only view of the vitals a nurse took for this visit,
/// with a button that offers a "Vitals needed" task to every nurse. Only
/// this visit's readings — the patient's history lives on their record page.
class ConsultVitalsCard extends ConsumerStatefulWidget {
  const ConsultVitalsCard({super.key, required this.visitId, this.tokenLabel});

  final int visitId;
  final String? tokenLabel;

  @override
  ConsumerState<ConsultVitalsCard> createState() => _ConsultVitalsCardState();
}

class _ConsultVitalsCardState extends ConsumerState<ConsultVitalsCard> {
  bool _calling = false;

  Future<void> _callNurse() async {
    final name = ref.read(visitProvider(widget.visitId)).value?['patientName'];
    setState(() => _calling = true);
    try {
      await ref
          .read(opdVitalsApiProvider)
          .callNurse(
            visitId: widget.visitId,
            patientName: name as String? ?? 'Patient',
            tokenLabel: widget.tokenLabel,
          );
      showMessage('Nurses asked for vitals');
    } catch (error) {
      showFailure(error);
    } finally {
      if (mounted) setState(() => _calling = false);
    }
  }

  /// The doctor recording a vital directly, without asking the nurse. Same
  /// endpoint and the same [VitalsForm] widget the nurse's OPD queue uses.
  Future<void> _recordVitals() async {
    final name = ref.read(visitProvider(widget.visitId)).value?['patientName'] as String?;
    await showVitalsSheet(
      context,
      VitalsForm(
        title: 'Vitals · ${name ?? 'Patient'}',
        fields: opdVitalFields,
        onSubmit: (ref, values) async {
          await ref
              .read(opdVitalsApiProvider)
              .record(widget.visitId, toServerVitals(values));
          ref.invalidate(visitVitalsProvider(widget.visitId));
        },
      ),
    );
  }

  @override
  Widget build(BuildContext context) {
    final vitals = ref.watch(visitVitalsProvider(widget.visitId));
    final readings = vitals.value;
    final latest = readings?.firstOrNull;
    final thresholds = ref.watch(vitalsThresholdsProvider).value;
    final muted = Theme.of(context).colorScheme.onSurfaceVariant;
    return SectionCard(
      title: latest == null ? 'Vitals' : 'Vitals — Today, ${clockText(latest['recordedAt'] as String)}',
      children: [
        if (latest != null) ...[
          Text(
            vitalsSummary(latest),
            style: Theme.of(context).textTheme.bodyLarge,
          ),
          if (thresholds != null)
            VitalsBadgesRow(badges: vitalsBadges(latest, thresholds)),
          Text(
            'Recorded by ${latest['recordedByName']} at ${clockText(latest['recordedAt'] as String)}',
            style: TextStyle(color: muted),
          ),
          if (readings case final rows? when rows.length > 1)
            Align(
              alignment: Alignment.centerLeft,
              child: TextButton(
                onPressed: () => showVitalsHistorySheet(context, rows, thresholds),
                child: Text('Show all (${rows.length})'),
              ),
            ),
        ] else if (vitals.hasError)
          Text('Could not load vitals.', style: TextStyle(color: muted))
        else if (vitals.hasValue)
          Container(
            padding: const EdgeInsets.all(12),
            decoration: BoxDecoration(
              color: StatusTone.warning.withValues(alpha: 0.12),
              borderRadius: BorderRadius.circular(radiusCard),
            ),
            child: const Text('No vitals recorded yet. Request vitals from nurse.'),
          ),
        Wrap(
          spacing: 8,
          runSpacing: 4,
          children: [
            OutlinedButton.icon(
              onPressed: _calling ? null : _callNurse,
              icon: const Icon(Icons.notifications_active_outlined),
              label: const Text('Request vitals from nurse'),
            ),
            OutlinedButton.icon(
              onPressed: _recordVitals,
              icon: const Icon(Icons.monitor_heart_outlined),
              label: Text(latest == null ? 'Record vitals' : 'Edit'),
            ),
          ],
        ),
      ],
    );
  }
}
