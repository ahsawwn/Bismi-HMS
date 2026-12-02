import 'package:material_ui/material_ui.dart';

import '../consult/consult_draft.dart';

/// Name, identifiers, age and gender, with allergies in red when recorded.
class PatientHeader extends StatelessWidget {
  const PatientHeader(this.patient, {super.key});

  final Json patient;

  @override
  Widget build(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
    final age = patient['ageYears'];
    final facts = [
      ?blankToNull(patient['cnic']),
      ?blankToNull(patient['phone']),
      [?blankToNull(patient['gender']), if (age is int) '$age y'].join(', '),
      if (blankToNull(patient['bloodGroup']) case final group?) 'Blood $group',
    ].where((fact) => fact.isNotEmpty);
    final allergies = blankToNull(patient['allergies']);
    final chronic = blankToNull(patient['chronicConditions']);
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        if (allergies != null)
          Container(
            color: scheme.errorContainer,
            padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 10),
            child: Row(
              spacing: 8,
              children: [
                Icon(Icons.warning_amber, color: scheme.onErrorContainer),
                Expanded(
                  child: Text(
                    'Allergies: $allergies',
                    style: TextStyle(
                      color: scheme.onErrorContainer,
                      fontWeight: FontWeight.w600,
                    ),
                  ),
                ),
              ],
            ),
          ),
        Padding(
          padding: const EdgeInsets.fromLTRB(16, 10, 16, 4),
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            spacing: 4,
            children: [
              Text(facts.join(' · ')),
              if (chronic != null)
                Text(
                  'Chronic: $chronic',
                  style: Theme.of(context).textTheme.bodySmall,
                ),
            ],
          ),
        ),
      ],
    );
  }
}
