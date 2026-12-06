import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/api/api_exception.dart';
import '../consult/consult_draft.dart';
import 'vitals_rules.dart';
import 'ward_api.dart';

/// Profile: assigned ward, my patients, vitals pending (over 2 h or never).
class NurseProfileCard extends ConsumerWidget {
  const NurseProfileCard({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final wards = ref.watch(nurseWardsProvider);
    final wardId = ref.watch(currentWardIdProvider);
    final ward = (wards.value ?? const <Json>[])
        .where((w) => w['id'] == wardId)
        .firstOrNull;
    final admissions = wardId == null
        ? null
        : ref.watch(wardAdmissionsProvider(wardId)).value;
    final pending = admissions
        ?.where(
          (row) => vitalsDue(row['lastVitalsAt'] as String?) != VitalsDue.ok,
        )
        .length;
    return Card(
      child: Column(
        children: [
          ListTile(
            leading: const Icon(Icons.local_hospital_outlined),
            title: const Text('Assigned ward'),
            subtitle: Text(switch (wards) {
              AsyncValue(:final error?) => errorText(error),
              _ => ward?['name'] as String? ?? '…',
            }),
          ),
          ListTile(
            leading: const Icon(Icons.groups_outlined),
            title: const Text('My patients'),
            trailing: Text(
              '${admissions?.length ?? '–'}',
              style: Theme.of(context).textTheme.titleMedium,
            ),
          ),
          ListTile(
            leading: const Icon(Icons.monitor_heart_outlined),
            title: const Text('Vitals pending'),
            subtitle: const Text('Not recorded in the last 2 hours'),
            trailing: Text(
              '${pending ?? '–'}',
              style: Theme.of(context).textTheme.titleMedium?.copyWith(
                color: (pending ?? 0) > 0
                    ? Theme.of(context).colorScheme.error
                    : null,
              ),
            ),
          ),
        ],
      ),
    );
  }
}
