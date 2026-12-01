import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import 'consult_api.dart';
import 'consult_draft.dart';

String ageGender(Json visit) {
  final gender = blankToNull(visit['patientGender']);
  return [
    if (visit['patientAge'] case final int age) '$age y',
    if (gender != null) gender[0].toUpperCase() + gender.substring(1),
  ].join(' · ');
}

/// What reception recorded. The doctor never re-enters it.
class PatientBlock extends ConsumerWidget {
  const PatientBlock({super.key, required this.visitId});

  final int visitId;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final visit = ref.watch(visitProvider(visitId));
    final data = visit.value;
    if (data == null) {
      return visit.hasError
          ? _Problem(
              'Could not load the patient.',
              onRetry: () => ref.invalidate(visitProvider(visitId)),
            )
          : const LinearProgressIndicator();
    }
    final patientId = data['patientId'] as int?;
    final patient = patientId == null
        ? null
        : ref.watch(patientProvider(patientId)).value;
    final facts = ageGender(data);
    final lines = [
      if (facts.isNotEmpty) facts,
      if (blankToNull(patient?['cnic']) case final cnic?) 'CNIC $cnic',
      ?blankToNull(data['patientPhone']),
      if (blankToNull(data['notes']) case final notes?)
        'Reception notes: $notes',
    ];
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      spacing: 4,
      children: [
        Text(
          data['patientName'] as String,
          style: Theme.of(context).textTheme.titleMedium,
        ),
        for (final line in lines) Text(line),
        if (patientId == null)
          const Text('No patient record — allergies not recorded')
        else
          _Allergies(patientId),
      ],
    );
  }
}

class _Allergies extends ConsumerWidget {
  const _Allergies(this.patientId);

  final int patientId;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final patient = ref.watch(patientProvider(patientId));
    final data = patient.value;
    if (data == null) {
      // A failed read must never look like "no allergies".
      return patient.hasError
          ? _Problem(
              'Could not load allergies.',
              onRetry: () => ref.invalidate(patientProvider(patientId)),
            )
          : const Text('Loading allergies…');
    }
    final allergies = blankToNull(data['allergies']);
    if (allergies == null) return const Text('No allergies recorded');
    return Text(
      'Allergies: $allergies',
      style: TextStyle(
        color: Theme.of(context).colorScheme.error,
        fontWeight: FontWeight.w600,
      ),
    );
  }
}

class _Problem extends StatelessWidget {
  const _Problem(this.text, {required this.onRetry});

  final String text;
  final VoidCallback onRetry;

  @override
  Widget build(BuildContext context) => Row(
    children: [
      Expanded(
        child: Text(
          text,
          style: TextStyle(color: Theme.of(context).colorScheme.error),
        ),
      ),
      TextButton(onPressed: onRetry, child: const Text('Retry')),
    ],
  );
}
