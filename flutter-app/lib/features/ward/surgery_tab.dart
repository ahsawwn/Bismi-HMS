import 'dart:async';

import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/time.dart';
import '../../shared/widgets/error_card.dart';
import '../../shared/widgets/skeleton.dart';
import '../../shared/widgets/status_badge.dart';
import '../consult/consult_draft.dart';
import 'post_op_round_sheet.dart';
import 'surgery_api.dart';

/// This stay's surgeries: a running one shows its elapsed time; a completed
/// one lists its post-op rounds and takes a new round.
class SurgeryTab extends ConsumerWidget {
  const SurgeryTab(this.admissionId, {super.key});

  final int admissionId;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final surgeries = ref.watch(admissionSurgeriesProvider(admissionId));
    return RefreshIndicator(
      onRefresh: () =>
          ref.refresh(admissionSurgeriesProvider(admissionId).future),
      child: switch (surgeries) {
        AsyncValue(:final value?) => ListView(
          padding: const EdgeInsets.fromLTRB(16, 16, 16, 96),
          children: [
            if (value.isEmpty)
              const ListTile(title: Text('No surgery on this stay.')),
            for (final surgery in value) _SurgeryCard(surgery),
          ],
        ),
        AsyncValue(:final error?) => ErrorView(
          error,
          onRetry: () =>
              ref.invalidate(admissionSurgeriesProvider(admissionId)),
        ),
        _ => const SkeletonList(count: 2),
      },
    );
  }
}

class _SurgeryCard extends ConsumerWidget {
  const _SurgeryCard(this.surgery);

  final Json surgery;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final id = surgery['id'] as int;
    final status = '${surgery['status']}';
    final text = Theme.of(context).textTheme;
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
                    '${surgery['procedureName']}',
                    style: text.titleMedium,
                  ),
                ),
                StatusBadge(surgeryStatusLabels[status] ?? status),
              ],
            ),
            Text(
              '${drName(surgery['primarySurgeonName'])} · ${surgery['otRoomName']} · '
              '${surgery['scheduledDate']} ${surgery['scheduledStart'] ?? ''}',
            ),
            if (status == 'in_progress' && surgery['startedAt'] is String)
              _Elapsed('${surgery['startedAt']}'),
            if (status == 'completed') ...[
              if (surgery['endedAt'] is String)
                Text('Completed ${dateClockText('${surgery['endedAt']}')}'),
              _Rounds(id),
              Align(
                alignment: Alignment.centerRight,
                child: FilledButton.icon(
                  icon: const Icon(Icons.add),
                  label: const Text('Post-op round'),
                  onPressed: () async {
                    final saved = await showPostOpRoundSheet(context, id);
                    if (saved == true) {
                      ref.invalidate(surgeryDetailProvider(id));
                    }
                  },
                ),
              ),
            ],
          ],
        ),
      ),
    );
  }
}

/// Started time and a live elapsed timer.
class _Elapsed extends StatefulWidget {
  const _Elapsed(this.startedAt);

  final String startedAt;

  @override
  State<_Elapsed> createState() => _ElapsedState();
}

class _ElapsedState extends State<_Elapsed> {
  late final Timer _timer;

  @override
  void initState() {
    super.initState();
    _timer = Timer.periodic(
      const Duration(seconds: 30),
      (_) => setState(() {}),
    );
  }

  @override
  void dispose() {
    _timer.cancel();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) => Text(
    'Started ${clockText(widget.startedAt)} · ${waitText(widget.startedAt)} elapsed',
    style: TextStyle(color: Theme.of(context).colorScheme.primary),
  );
}

class _Rounds extends ConsumerWidget {
  const _Rounds(this.surgeryId);

  final int surgeryId;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final detail = ref.watch(surgeryDetailProvider(surgeryId)).value;
    final rounds = ((detail?['rounds'] as List?) ?? const []).cast<Json>();
    if (detail == null) return const LinearProgressIndicator();
    if (rounds.isEmpty) {
      return const Text('No post-op rounds yet — rounds are due.');
    }
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [for (final round in rounds) Text(roundLine(round))],
    );
  }
}

/// "09:14 · T 37.2 · BP 120/80 · wound clean · Sana".
String roundLine(Json round) {
  final v = (round['vitals'] as Json?) ?? const {};
  return [
    dateClockText('${round['recordedAt']}'),
    if (v['temp'] != null) 'T ${v['temp']}',
    if (v['bp'] != null) 'BP ${v['bp']}',
    if (v['pulse'] != null) 'P ${v['pulse']}',
    if (v['spo2'] != null) 'SpO₂ ${v['spo2']}%',
    if (v['painScore'] != null) 'pain ${v['painScore']}/10',
    if (round['woundStatus'] != null)
      'wound ${woundStatuses[round['woundStatus']] ?? round['woundStatus']}',
    if (round['drainOutputMl'] != null) 'drain ${round['drainOutputMl']} ml',
    if (round['urineOutputMl'] != null) 'urine ${round['urineOutputMl']} ml',
    '${round['recordedByName']}',
  ].join(' · ');
}
