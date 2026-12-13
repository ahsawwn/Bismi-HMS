import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/time.dart';
import '../../shared/widgets/app_messages.dart';
import '../../shared/widgets/error_card.dart';
import '../../shared/widgets/skeleton.dart';
import '../consult/consult_draft.dart';
import 'vitals_form.dart';
import 'vitals_rules.dart';
import 'ward_api.dart';

/// Full IV detail: ordered/started/paused/completed timeline, the doctor who
/// ordered it and the nurse running it, and every vital recorded during this
/// IV. Read-only for the doctor (no Add Note / Add Vitals / status actions).
class IvOrderDetailScreen extends ConsumerWidget {
  const IvOrderDetailScreen(this.order, {super.key, this.readOnly = false});

  final Json order;
  final bool readOnly;

  int get _id => order['id'] as int;
  int? get _admissionId => order['admissionId'] as int?;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final scheme = Theme.of(context).colorScheme;
    final notes = ref.watch(ivNotesProvider(_id));
    final vitals = ref.watch(ivVitalsProvider(_id));
    final additives = (order['additives'] as List).cast<Json>();

    return Scaffold(
      appBar: AppBar(title: Text(order['medicineName'] as String)),
      body: ListView(
        padding: const EdgeInsets.fromLTRB(16, 16, 16, 96),
        children: [
          Card(
            child: Padding(
              padding: const EdgeInsets.all(12),
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                spacing: 4,
                children: [
                  Text('${order['patientName']} · Bed ${order['bedLabel']}', style: Theme.of(context).textTheme.titleMedium),
                  if (order['volumeMl'] != null || order['rateMlHr'] != null)
                    Text('${order['volumeMl'] ?? '—'}ml · ${order['rateMlHr'] ?? '—'} ml/hr'),
                  if (additives.isNotEmpty)
                    Text(
                      'With: ${additives.map((a) => [a['name'], a['dose']].where((v) => v != null && '$v'.isNotEmpty).join(' ')).join(', ')}',
                    ),
                  Text('Ordered by Dr ${order['doctorName']}', style: TextStyle(color: scheme.onSurfaceVariant)),
                ],
              ),
            ),
          ),
          const SizedBox(height: 12),
          Text('Timeline', style: Theme.of(context).textTheme.titleSmall),
          _TimelineTile(label: 'Ordered', at: order['createdAt'] as String?),
          _TimelineTile(label: 'Started', at: order['startedAt'] as String?),
          if (order['pausedAt'] != null)
            _TimelineTile(label: 'Paused${blankToNull(order['pauseReason']) != null ? ' (${order['pauseReason']})' : ''}', at: order['pausedAt'] as String?),
          _TimelineTile(label: 'Completed', at: order['completedAt'] as String?),
          switch (notes) {
            AsyncValue(:final value?) => Column(
              children: [
                for (final note in value)
                  _TimelineTile(label: '${note['createdByName']}: ${note['note']}', at: note['createdAt'] as String?),
              ],
            ),
            _ => const SizedBox.shrink(),
          },
          const SizedBox(height: 16),
          Text('Vital log during this IV', style: Theme.of(context).textTheme.titleSmall),
          switch (vitals) {
            AsyncValue(:final value?) when value.isEmpty => const Padding(
              padding: EdgeInsets.symmetric(vertical: 8),
              child: Text('No vitals recorded yet during this IV.'),
            ),
            AsyncValue(:final value?) => Column(
              children: [for (final row in value) _VitalRow(row)],
            ),
            AsyncValue(:final error?) => ErrorView(error, onRetry: () => ref.invalidate(ivVitalsProvider(_id))),
            _ => const SkeletonList(count: 2),
          },
          if (!readOnly) ...[
            const SizedBox(height: 16),
            Wrap(
              spacing: 8,
              runSpacing: 8,
              children: [
                if (_admissionId != null)
                  OutlinedButton.icon(
                    onPressed: () => showVitalsForm(context, _admissionId!),
                    icon: const Icon(Icons.monitor_heart_outlined),
                    label: const Text('Add Vitals'),
                  ),
                OutlinedButton.icon(
                  onPressed: () => _addNote(context, ref),
                  icon: const Icon(Icons.note_add_outlined),
                  label: const Text('Add Note'),
                ),
              ],
            ),
          ],
        ],
      ),
    );
  }

  Future<void> _addNote(BuildContext context, WidgetRef ref) async {
    final controller = TextEditingController();
    final note = await showDialog<String>(
      context: context,
      builder: (dialogContext) => AlertDialog(
        title: const Text('Add note'),
        content: TextField(controller: controller, autofocus: true, maxLines: 3),
        actions: [
          TextButton(onPressed: () => Navigator.of(dialogContext).pop(), child: const Text('Cancel')),
          FilledButton(
            onPressed: () => Navigator.of(dialogContext).pop(controller.text.trim()),
            child: const Text('Save'),
          ),
        ],
      ),
    );
    if (note == null || note.isEmpty) return;
    try {
      await ref.read(wardApiProvider).addIvNote(_id, note);
      showMessage('Note added');
    } catch (error) {
      showFailure(error);
    } finally {
      refreshIv(ref, _id, _admissionId);
    }
  }
}

class _TimelineTile extends StatelessWidget {
  const _TimelineTile({required this.label, required this.at});

  final String label;
  final String? at;

  @override
  Widget build(BuildContext context) {
    if (at == null) return const SizedBox.shrink();
    return Padding(
      padding: const EdgeInsets.symmetric(vertical: 4),
      child: Row(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          SizedBox(width: 64, child: Text(dateClockText(at!), style: TextStyle(color: Theme.of(context).colorScheme.onSurfaceVariant))),
          Expanded(child: Text(label)),
        ],
      ),
    );
  }
}

class _VitalRow extends StatelessWidget {
  const _VitalRow(this.row);

  final Json row;

  @override
  Widget build(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
    final readings = readingsOf(row).map((r) => '${r.label} ${r.value}').join(' · ');
    return Padding(
      padding: const EdgeInsets.symmetric(vertical: 4),
      child: Row(
        children: [
          SizedBox(width: 64, child: Text(dateClockText(row['recordedAt'] as String), style: TextStyle(color: scheme.onSurfaceVariant))),
          Expanded(child: Text(readings.isEmpty ? '—' : readings)),
        ],
      ),
    );
  }
}
