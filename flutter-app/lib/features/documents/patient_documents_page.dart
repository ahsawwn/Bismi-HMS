import 'package:material_ui/material_ui.dart';

import 'documents_tab.dart';

/// A patient's document library as its own page, for roles with no patient
/// record on the phone (lab opens it from an order).
class PatientDocumentsPage extends StatelessWidget {
  const PatientDocumentsPage({
    super.key,
    required this.patientId,
    this.patientName,
  });

  final int patientId;
  final String? patientName;

  @override
  Widget build(BuildContext context) => Scaffold(
    appBar: AppBar(title: Text(patientName ?? 'Documents')),
    body: DocumentsTab(patientId),
  );
}

/// App-bar icon that opens [PatientDocumentsPage].
class PatientDocumentsButton extends StatelessWidget {
  const PatientDocumentsButton(this.patientId, this.patientName, {super.key});

  final int patientId;
  final String? patientName;

  @override
  Widget build(BuildContext context) => IconButton(
    tooltip: 'Patient documents',
    icon: const Icon(Icons.description_outlined),
    onPressed: () => Navigator.of(context).push(
      MaterialPageRoute<void>(
        builder: (_) => PatientDocumentsPage(
          patientId: patientId,
          patientName: patientName,
        ),
      ),
    ),
  );
}
