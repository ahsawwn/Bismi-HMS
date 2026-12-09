import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/theme/tokens.dart';
import '../../shared/widgets/app_card.dart';
import '../../shared/widgets/empty_state.dart';
import '../../shared/widgets/error_card.dart';
import '../consult/consult_draft.dart';
import 'doctor_cards.dart';
import 'registration_api.dart';
import 'registration_logic.dart';

/// Body of the visit form: patient chip, shift, doctor cards, relation, notes.
class NewVisitForm extends ConsumerWidget {
  const NewVisitForm({
    super.key,
    required this.patient,
    required this.doctor,
    required this.onDoctor,
    required this.relation,
    required this.onRelation,
    required this.notes,
  });

  final Json? patient;
  final Json? doctor;
  final ValueChanged<Json> onDoctor;
  final String relation;
  final ValueChanged<String> onRelation;
  final TextEditingController notes;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final doctors = ref.watch(onDutyDoctorsProvider);
    final shift = ref.watch(myShiftProvider).value;
    final pad = const EdgeInsets.symmetric(horizontal: AppSpace.lg);
    return ListView(
      padding: const EdgeInsets.only(top: AppSpace.lg, bottom: 80),
      children: [
        Padding(
          padding: pad,
          child: Align(
            alignment: Alignment.centerLeft,
            child: Chip(
              avatar: const Icon(Icons.person_outline),
              label: Text(_patientLine(patient)),
            ),
          ),
        ),
        if (shift != null)
          Padding(
            padding: pad,
            child: Text(
              'Shift: ${shift['shiftType']} · ${shift['businessDate']}',
              style: AppText.caption,
            ),
          ),
        const SizedBox(height: AppSpace.md),
        Padding(padding: pad, child: const SectionHeader('Doctor')),
        const SizedBox(height: AppSpace.sm),
        switch (doctors) {
          AsyncValue(:final value?) when value.isEmpty => const EmptyState(
            icon: Icons.medical_services_outlined,
            message: 'No doctor is on duty. Put one on duty at the desk.',
          ),
          AsyncValue(:final value?) => DoctorCards(
            doctors: value,
            selectedId: doctor?['id'] as int?,
            onSelect: onDoctor,
          ),
          AsyncValue(:final error?) => Padding(
            padding: pad,
            child: ErrorCard(
              error,
              onRetry: () => ref.invalidate(onDutyDoctorsProvider),
            ),
          ),
          _ => const SizedBox(
            height: 184,
            child: Center(child: CircularProgressIndicator()),
          ),
        },
        const SizedBox(height: AppSpace.lg),
        Padding(padding: pad, child: const SectionHeader('Visit is for')),
        Padding(
          padding: pad,
          child: Wrap(
            spacing: AppSpace.sm,
            children: [
              for (final entry in patientRelations.entries)
                ChoiceChip(
                  label: Text(entry.value),
                  selected: relation == entry.key,
                  onSelected: (_) => onRelation(entry.key),
                ),
            ],
          ),
        ),
        const SizedBox(height: AppSpace.md),
        Padding(
          padding: pad,
          child: TextField(
            controller: notes,
            decoration: const InputDecoration(labelText: 'Notes'),
            minLines: 1,
            maxLines: 3,
          ),
        ),
      ],
    );
  }

  String _patientLine(Json? patient) {
    if (patient == null) return 'Loading patient…';
    final id = patient['cnic'] ?? patient['phone'];
    return id == null ? patient['name'] as String : '${patient['name']} · $id';
  }
}
