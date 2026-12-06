import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/time.dart';
import '../../shared/widgets/async_list.dart';
import '../consult/consult_draft.dart';
import 'vitals_rules.dart';
import 'ward_api.dart';

/// The last 20 readings, newest first. Out-of-range values are red.
class VitalsTab extends ConsumerWidget {
  const VitalsTab(this.admissionId, {super.key});

  final int admissionId;

  @override
  Widget build(BuildContext context, WidgetRef ref) => AsyncList<List<Json>>(
    value: ref.watch(admissionVitalsProvider(admissionId)),
    onRefresh: () => ref.refresh(admissionVitalsProvider(admissionId).future),
    empty: (_) => 'No vitals recorded yet. Tap Record Vitals.',
    items: (rows) => [for (final row in rows) _VitalsCard(row)],
  );
}

class _VitalsCard extends StatelessWidget {
  const _VitalsCard(this.row);

  final Json row;

  @override
  Widget build(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
    final notes = blankToNull(row['notes']);
    return Card(
      child: Padding(
        padding: const EdgeInsets.all(12),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          spacing: 8,
          children: [
            Row(
              children: [
                Text(
                  dateClockText(row['recordedAt'] as String),
                  style: Theme.of(context).textTheme.titleSmall,
                ),
                const Spacer(),
                Text(
                  row['recordedByName'] as String? ?? '',
                  style: TextStyle(color: scheme.onSurfaceVariant),
                ),
              ],
            ),
            Wrap(
              spacing: 6,
              runSpacing: 6,
              children: [
                for (final reading in readingsOf(row))
                  Chip(
                    visualDensity: VisualDensity.compact,
                    side: BorderSide(
                      color: reading.abnormal
                          ? scheme.error
                          : scheme.outlineVariant,
                    ),
                    label: Text(
                      '${reading.label} ${reading.value}',
                      style: TextStyle(
                        color: reading.abnormal ? scheme.error : null,
                        fontWeight: reading.abnormal ? FontWeight.w700 : null,
                      ),
                    ),
                  ),
              ],
            ),
            if (notes != null)
              Text(notes, style: TextStyle(color: scheme.onSurfaceVariant)),
          ],
        ),
      ),
    );
  }
}
