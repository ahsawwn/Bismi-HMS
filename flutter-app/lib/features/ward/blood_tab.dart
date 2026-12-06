import 'dart:async';

import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/time.dart';
import '../../shared/widgets/error_card.dart';
import '../../shared/widgets/skeleton.dart';
import '../../shared/widgets/status_badge.dart';
import '../consult/consult_draft.dart';
import 'blood_api.dart';
import 'transfusion_sheet.dart';

/// Issued units waiting at the bedside, running and finished transfusions.
class BloodTab extends ConsumerWidget {
  const BloodTab(this.admissionId, {super.key, required this.active});

  final int admissionId;
  final bool active;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final blood = ref.watch(admissionBloodProvider(admissionId));
    Future<void> open(
      String title, {
      int? crossMatchId,
      int? transfusionId,
    }) async {
      final saved = await showTransfusionSheet(
        context,
        title: title,
        crossMatchId: crossMatchId,
        transfusionId: transfusionId,
      );
      if (saved == true) ref.invalidate(admissionBloodProvider(admissionId));
    }

    return RefreshIndicator(
      onRefresh: () => ref.refresh(admissionBloodProvider(admissionId).future),
      child: switch (blood) {
        AsyncValue(:final value?) => ListView(
          padding: const EdgeInsets.fromLTRB(16, 16, 16, 96),
          children: [
            if (value['visitId'] == null)
              const ListTile(
                title: Text(
                  'This admission is not linked to a visit, so no blood can be issued to it.',
                ),
              ),
            Text(
              'Patient group: ${value['patientBloodGroup'] ?? 'not recorded'}',
              style: Theme.of(context).textTheme.titleSmall,
            ),
            const SizedBox(height: 8),
            for (final unit in (value['ready'] as List).cast<Json>())
              Card(
                child: ListTile(
                  leading: const Icon(Icons.bloodtype_outlined),
                  title: Text(
                    'Bag ${unit['bagNumber']} · ${unit['unitBloodGroup']} ${componentLabel(unit['component'])}',
                  ),
                  subtitle: Text(
                    'Issued · expires ${unit['expiryOn']}\nAdminister within 4 hours of issue.',
                  ),
                  isThreeLine: true,
                  trailing: active
                      ? FilledButton(
                          onPressed: () => open(
                            'Start bag ${unit['bagNumber']}',
                            crossMatchId: unit['id'] as int,
                          ),
                          child: const Text('Start'),
                        )
                      : null,
                ),
              ),
            if ((value['ready'] as List).isEmpty &&
                (value['transfusions'] as List).isEmpty)
              const ListTile(title: Text('No blood issued for this patient.')),
            for (final t in (value['transfusions'] as List).cast<Json>())
              _TransfusionCard(
                t,
                onEnd: active && t['endedAt'] == null
                    ? () => open(
                        'End bag ${t['bagNumber']}',
                        transfusionId: t['id'] as int,
                      )
                    : null,
              ),
          ],
        ),
        AsyncValue(:final error?) => ErrorView(
          error,
          onRetry: () => ref.invalidate(admissionBloodProvider(admissionId)),
        ),
        _ => const SkeletonList(count: 3),
      },
    );
  }
}

class _TransfusionCard extends StatefulWidget {
  const _TransfusionCard(this.t, {this.onEnd});

  final Json t;
  final VoidCallback? onEnd;

  @override
  State<_TransfusionCard> createState() => _TransfusionCardState();
}

class _TransfusionCardState extends State<_TransfusionCard> {
  Timer? _tick;

  @override
  void initState() {
    super.initState();
    // The running timer refreshes every 30 s.
    if (widget.t['endedAt'] == null) {
      _tick = Timer.periodic(
        const Duration(seconds: 30),
        (_) => setState(() {}),
      );
    }
  }

  @override
  void dispose() {
    _tick?.cancel();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final t = widget.t;
    final scheme = Theme.of(context).colorScheme;
    final running = t['endedAt'] == null;
    final reaction = t['reaction'] as String?;
    return Card(
      child: Padding(
        padding: const EdgeInsets.all(12),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          spacing: 6,
          children: [
            Row(
              children: [
                Expanded(
                  child: Text(
                    'Bag ${t['bagNumber']} · ${t['bloodGroup']} ${componentLabel(t['component'])}',
                    style: Theme.of(context).textTheme.titleSmall,
                  ),
                ),
                StatusBadge(
                  running
                      ? 'Running ${waitText(t['startedAt'] as String)}'
                      : reaction == null
                      ? 'Done'
                      : 'Reaction',
                  color: running
                      ? scheme.primary
                      : reaction == null
                      ? null
                      : scheme.error,
                ),
              ],
            ),
            Text(
              'Started ${dateClockText(t['startedAt'] as String)} · ${t['startedByName']}',
            ),
            if (!running)
              Text('Ended ${dateClockText(t['endedAt'] as String)}'),
            if (reaction != null)
              Text(
                '${reactionLabels[reaction] ?? reaction}: ${blankToNull(t['reactionDetails']) ?? ''}',
                style: TextStyle(color: scheme.error),
              ),
            if (widget.onEnd != null)
              OutlinedButton.icon(
                onPressed: widget.onEnd,
                icon: const Icon(Icons.stop_circle_outlined),
                label: const Text('End transfusion'),
              ),
          ],
        ),
      ),
    );
  }
}
