import 'package:material_ui/material_ui.dart';

import 'consult_controller.dart';
import '../gynec/obstetric_section.dart';
import '../opd_vitals/consult_vitals_card.dart';
import 'follow_up_section.dart';
import 'iv_section.dart';
import 'lab_section.dart';
import 'patient_block.dart';
import 'prescription_section.dart';
import 'section_card.dart';
import 'text_section.dart';

class ConsultForm extends StatelessWidget {
  const ConsultForm(this.consult, {super.key, this.tokenLabel});

  final ConsultController consult;
  final String? tokenLabel;

  @override
  Widget build(BuildContext context) {
    final completed = consult.completedAt != null;
    final locked = completed || consult.busy;
    return SingleChildScrollView(
      padding: const EdgeInsets.all(12),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        spacing: 8,
        children: [
          if (completed)
            const Card(
              child: Padding(
                padding: EdgeInsets.all(12),
                child: Text('This consultation is completed and read-only.'),
              ),
            ),
          SectionCard(
            title: 'Patient',
            children: [PatientBlock(visitId: consult.visitId)],
          ),
          ConsultVitalsCard(visitId: consult.visitId, tokenLabel: tokenLabel),
          for (final field in const ['chiefComplaints', 'examinationNotes'])
            TextSection(consult, field, locked: locked),
          ObstetricSection(visitId: consult.visitId, locked: completed),
          TextSection(consult, 'diagnosis', locked: locked),
          PrescriptionSection(consult, locked: locked),
          LabSection(consult, locked: locked),
          IvSection(consult, locked: locked),
          TextSection(consult, 'advice', locked: locked),
          FollowUpSection(consult, locked: locked),
        ],
      ),
    );
  }
}
