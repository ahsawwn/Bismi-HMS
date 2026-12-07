import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import 'gynec_api.dart';

/// Nurse overview: "Obstetric: active pregnancy" with G/P, gestation and EDD.
/// Read-only; nothing shows when there is no active pregnancy.
class PregnancyTile extends ConsumerWidget {
  const PregnancyTile(this.admissionId, {super.key});

  final int admissionId;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final pregnancy = ref.watch(admissionPregnancyProvider(admissionId)).value;
    if (pregnancy == null) return const SizedBox.shrink();
    final highRisk = pregnancy['highRisk'] == true;
    final reasons = (pregnancy['highRiskReasons'] as List).cast<String>();
    final scheme = Theme.of(context).colorScheme;
    return ListTile(
      leading: Icon(
        highRisk ? Icons.warning_amber : Icons.pregnant_woman,
        color: highRisk ? scheme.error : null,
      ),
      title: Text(
        highRisk
            ? 'Obstetric: high-risk pregnancy'
            : 'Obstetric: active pregnancy',
      ),
      subtitle: Text(
        [
          pregnancyLine(pregnancy),
          if (pregnancy['bloodGroup'] case final String group)
            'Blood group $group',
          if (highRisk && reasons.isNotEmpty) reasons.join(' · '),
        ].join('\n'),
      ),
      isThreeLine: highRisk || pregnancy['bloodGroup'] != null,
    );
  }
}
