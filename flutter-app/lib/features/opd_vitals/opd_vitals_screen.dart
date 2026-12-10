import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/time.dart';
import '../../shared/widgets/app_card.dart';
import '../../shared/widgets/async_list.dart';
import '../consult/consult_draft.dart';
import '../ward/vitals_form.dart';
import 'opd_vitals_api.dart';
import 'opd_vitals_rules.dart';

/// Rows whose patient name or token contains [query] (case ignored).
List<Json> filterOpdQueue(List<Json> rows, String query) {
  final needle = query.trim().toLowerCase();
  if (needle.isEmpty) return rows;
  return rows.where((row) {
    final text = '${row['patientName']} ${row['tokenLabel'] ?? ''}'
        .toLowerCase();
    return text.contains(needle);
  }).toList();
}

Future<void> showOpdVitalsForm(BuildContext context, Json row) =>
    showVitalsSheet(
      context,
      VitalsForm(
        title: 'Vitals · ${row['patientName']}',
        fields: opdVitalFields,
        onSubmit: (ref, values) async {
          await ref
              .read(opdVitalsApiProvider)
              .record(row['visitId'] as int, toServerVitals(values));
          ref.invalidate(opdVitalsQueueProvider);
        },
      ),
    );

/// The nurse's OPD tab: today's out-patient visits, those still needing vitals
/// first. Walk-in model: no scheduling, the nurse picks the next patient.
class OpdVitalsQueueScreen extends ConsumerStatefulWidget {
  const OpdVitalsQueueScreen({super.key});

  @override
  ConsumerState<OpdVitalsQueueScreen> createState() => _OpdVitalsQueueState();
}

class _OpdVitalsQueueState extends ConsumerState<OpdVitalsQueueScreen> {
  final _search = TextEditingController();

  @override
  void dispose() {
    _search.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final queue = ref.watch(opdVitalsQueueProvider);
    return Column(
      children: [
        Padding(
          padding: const EdgeInsets.fromLTRB(16, 8, 16, 0),
          child: TextField(
            controller: _search,
            onChanged: (_) => setState(() {}),
            decoration: const InputDecoration(
              prefixIcon: Icon(Icons.search),
              hintText: 'Search name or token',
            ),
          ),
        ),
        Expanded(
          child: AsyncList<List<Json>>(
            value: queue,
            onRefresh: () => ref.refresh(opdVitalsQueueProvider.future),
            empty: (_) => 'No OPD patients today.',
            emptyIcon: Icons.monitor_heart_outlined,
            items: (rows) {
              final shown = filterOpdQueue(rows, _search.text);
              final waiting = [
                for (final r in shown)
                  if (r['lastVitalsAt'] == null) r,
              ];
              final done = [
                for (final r in shown)
                  if (r['lastVitalsAt'] != null) r,
              ];
              return [
                SectionHeader('Needs vitals', count: waiting.length),
                for (final row in waiting) _OpdTile(row),
                SectionHeader('Done today', count: done.length),
                for (final row in done.reversed) _OpdTile(row),
                if (shown.isEmpty)
                  const ListTile(title: Text('No patient matches.')),
              ];
            },
          ),
        ),
      ],
    );
  }
}

class _OpdTile extends StatelessWidget {
  const _OpdTile(this.row);

  final Json row;

  @override
  Widget build(BuildContext context) {
    final last = row['lastVitalsAt'] as String?;
    final age = row['patientAge'];
    final facts = [
      ?row['tokenLabel'] as String?,
      if (row['visitType'] == 'walkin_lab') 'Walk-in lab',
      [?blankToNull(row['patientGender']), if (age is int) '$age y'].join(', '),
      ?row['doctorName'] as String?,
    ].where((fact) => fact.isNotEmpty);
    void open() => showOpdVitalsForm(context, row);
    return AppCard(
      onTap: open,
      padding: const EdgeInsets.all(12),
      child: Row(
        children: [
          Expanded(
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              spacing: 4,
              children: [
                Text(
                  row['patientName'] as String,
                  style: Theme.of(context).textTheme.titleMedium,
                ),
                Text(facts.join(' · ')),
              ],
            ),
          ),
          if (last == null)
            FilledButton.tonal(
              onPressed: open,
              child: const Text('Record Vitals'),
            )
          else
            TextButton(
              onPressed: open,
              child: Text('Vitals at ${clockText(last)}'),
            ),
        ],
      ),
    );
  }
}
