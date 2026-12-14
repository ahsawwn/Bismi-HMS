import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/time.dart';
import '../../shared/widgets/async_list.dart';
import '../consult/consult_draft.dart';
import '../opd_vitals/opd_vitals_api.dart';
import '../opd_vitals/opd_vitals_rules.dart';
import '../opd_vitals/vitals_badges_row.dart';
import 'patients_api.dart';
import 'vitals_sparkline.dart';

enum _VitalsFilter { thisVisit, last30, all }

/// Historical vitals across every visit of this patient — doctor read-only.
/// "This visit" means the visit of the newest reading (the encounter the
/// doctor most likely opened this page from).
class VitalsTab extends ConsumerStatefulWidget {
  const VitalsTab(this.patientId, {super.key});

  final int patientId;

  @override
  ConsumerState<VitalsTab> createState() => _VitalsTabState();
}

class _VitalsTabState extends ConsumerState<VitalsTab> {
  var _filter = _VitalsFilter.last30;

  @override
  Widget build(BuildContext context) {
    final vitals = ref.watch(patientVitalsProvider(widget.patientId));
    final thresholds = ref.watch(vitalsThresholdsProvider).value;
    return AsyncList<List<Json>>(
      value: vitals,
      onRefresh: () => ref.refresh(patientVitalsProvider(widget.patientId).future),
      empty: (all) => all.isEmpty
          ? 'No vitals recorded yet.'
          : 'No vitals in this range.',
      header: (all) => all.isEmpty
          ? null
          : Column(
              crossAxisAlignment: CrossAxisAlignment.stretch,
              children: [
                VitalsSparkline(readings: all),
                const SizedBox(height: 8),
                _FilterChips(
                  value: _filter,
                  onChanged: (value) => setState(() => _filter = value),
                ),
                const SizedBox(height: 4),
              ],
            ),
      items: (all) => [
        for (final reading in _filtered(all))
          _VitalsCard(reading: reading, thresholds: thresholds),
      ],
    );
  }

  List<Json> _filtered(List<Json> all) {
    switch (_filter) {
      case _VitalsFilter.all:
        return all;
      case _VitalsFilter.thisVisit:
        final visitId = all.first['visitId'];
        return all.where((r) => r['visitId'] == visitId).toList();
      case _VitalsFilter.last30:
        final cutoff = DateTime.now().subtract(const Duration(days: 30));
        return all.where((r) {
          final at = parseServerTime(r['recordedAt'] as String);
          return at != null && at.isAfter(cutoff);
        }).toList();
    }
  }
}

class _FilterChips extends StatelessWidget {
  const _FilterChips({required this.value, required this.onChanged});

  final _VitalsFilter value;
  final ValueChanged<_VitalsFilter> onChanged;

  @override
  Widget build(BuildContext context) => Wrap(
    spacing: 8,
    children: [
      for (final option in _VitalsFilter.values)
        ChoiceChip(
          label: Text(_label(option)),
          selected: value == option,
          onSelected: (_) => onChanged(option),
        ),
    ],
  );

  String _label(_VitalsFilter option) => switch (option) {
    _VitalsFilter.thisVisit => 'This visit',
    _VitalsFilter.last30 => 'Last 30 days',
    _VitalsFilter.all => 'All',
  };
}

class _VitalsCard extends StatelessWidget {
  const _VitalsCard({required this.reading, required this.thresholds});

  final Json reading;
  final Json? thresholds;

  @override
  Widget build(BuildContext context) => Card(
    child: Padding(
      padding: const EdgeInsets.all(12),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        spacing: 6,
        children: [
          Text(
            dateClockText(reading['recordedAt'] as String),
            style: Theme.of(context).textTheme.titleSmall,
          ),
          Text(vitalsSummary(reading)),
          if (thresholds != null)
            VitalsBadgesRow(badges: vitalsBadges(reading, thresholds!)),
          Text(
            'Recorded by ${reading['recordedByName']}',
            style: TextStyle(
              color: Theme.of(context).colorScheme.onSurfaceVariant,
            ),
          ),
        ],
      ),
    ),
  );
}
