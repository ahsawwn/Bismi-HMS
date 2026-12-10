import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/time.dart';
import '../../shared/widgets/app_messages.dart';
import '../consult/consult_api.dart';
import '../consult/section_card.dart';
import 'opd_vitals_api.dart';
import 'opd_vitals_rules.dart';

/// The doctor's read-only view of the vitals a nurse took for this visit,
/// with a button that offers a "Vitals needed" task to every nurse.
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

  @override
  Widget build(BuildContext context) {
    final vitals = ref.watch(visitVitalsProvider(widget.visitId));
    final latest = vitals.value?.firstOrNull;
    final muted = Theme.of(context).colorScheme.onSurfaceVariant;
    return SectionCard(
      title: 'Vitals',
      children: [
        if (latest != null) ...[
          Text(
            vitalsSummary(latest),
            style: Theme.of(context).textTheme.bodyLarge,
          ),
          Text(
            'Recorded by ${latest['recordedByName']} at ${clockText(latest['recordedAt'] as String)}',
            style: TextStyle(color: muted),
          ),
        ] else if (vitals.hasError)
          Text('Could not load vitals.', style: TextStyle(color: muted))
        else if (vitals.hasValue)
          Text(
            'No vitals recorded yet — you can call the nurse.',
            style: TextStyle(color: muted),
          ),
        Align(
          alignment: Alignment.centerLeft,
          child: OutlinedButton.icon(
            onPressed: _calling ? null : _callNurse,
            icon: const Icon(Icons.notifications_active_outlined),
            label: const Text('Call Nurse for Vitals'),
          ),
        ),
      ],
    );
  }
}
