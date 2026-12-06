import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/time.dart';
import '../../shared/widgets/async_list.dart';
import '../consult/consult_draft.dart';
import 'vitals_badge.dart';
import 'vitals_rules.dart';
import 'ward_api.dart';
import 'ward_picker.dart';

/// "Needs vitals first": never-recorded and oldest readings on top.
List<Json> sortByVitalsDue(List<Json> admissions) {
  int age(Json row) {
    final at = parseServerTime(row['lastVitalsAt'] as String? ?? '');
    return at == null ? 1 << 62 : DateTime.now().difference(at).inSeconds;
  }

  return [...admissions]..sort((a, b) => age(b).compareTo(age(a)));
}

class SortByDue extends Notifier<bool> {
  @override
  bool build() => true;

  void set(bool value) => state = value;
}

final sortByDueProvider = NotifierProvider<SortByDue, bool>(SortByDue.new);

/// Admitted patients in the nurse's ward.
class WardPatientsScreen extends ConsumerWidget {
  const WardPatientsScreen({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final wardId = ref.watch(currentWardIdProvider);
    if (wardId == null) {
      return WardGate(
        wards: ref.watch(nurseWardsProvider),
        onRetry: () => ref.invalidate(nurseWardsProvider),
      );
    }
    final byDue = ref.watch(sortByDueProvider);
    final admissions = ref.watch(wardAdmissionsProvider(wardId));
    return Column(
      children: [
        SwitchListTile(
          title: const Text('Needs vitals first'),
          value: byDue,
          onChanged: ref.read(sortByDueProvider.notifier).set,
        ),
        Expanded(
          child: AsyncList<List<Json>>(
            value: admissions,
            onRefresh: () => ref.refresh(wardAdmissionsProvider(wardId).future),
            empty: (_) => 'No patients admitted in this ward.',
            items: (rows) => [
              for (final row in byDue ? sortByVitalsDue(rows) : rows)
                _PatientTile(row),
            ],
          ),
        ),
      ],
    );
  }
}

class _PatientTile extends StatelessWidget {
  const _PatientTile(this.row);

  final Json row;

  @override
  Widget build(BuildContext context) {
    final age = row['ageYears'];
    final facts = [
      'Bed ${row['bedNumber']}',
      [?blankToNull(row['gender']), if (age is int) '$age y'].join(', '),
      'Admitted ${dateClockText(row['admittedOn'] as String)}',
    ].where((fact) => fact.isNotEmpty);
    return Card(
      child: ListTile(
        onTap: () => context.push('/nurse/admission/${row['admissionId']}'),
        title: Text(row['patientName'] as String),
        subtitle: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          spacing: 6,
          children: [
            Text(facts.join(' · ')),
            VitalsBadge(row['lastVitalsAt'] as String?),
          ],
        ),
        trailing: vitalsDue(row['lastVitalsAt'] as String?) == VitalsDue.ok
            ? const Icon(Icons.chevron_right)
            : const Icon(Icons.monitor_heart_outlined),
      ),
    );
  }
}
