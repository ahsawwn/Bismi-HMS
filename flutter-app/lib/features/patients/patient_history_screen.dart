import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/api/api_exception.dart';
import '../call_staff/call_context.dart';
import '../call_staff/call_fab.dart';
import '../consult/consult_draft.dart';
import 'history_tabs.dart';
import 'patient_header.dart';
import 'patients_api.dart';

/// One patient's record for a doctor. Read-only: nothing here edits.
class PatientHistoryScreen extends ConsumerWidget {
  const PatientHistoryScreen({super.key, required this.patientId});

  final int patientId;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final lookup = ref.watch(patientLookupProvider(patientId));
    final data = lookup.value;
    final patient = data?['patient'] as Json?;
    final name = patient?['name'] as String?;
    return DefaultTabController(
      length: 4,
      child: Scaffold(
        appBar: AppBar(
          title: Text(name ?? 'Patient'),
          bottom: const TabBar(
            isScrollable: true,
            tabs: [
              Tab(text: 'Visits'),
              Tab(text: 'Prescriptions'),
              Tab(text: 'Labs'),
              Tab(text: 'IVs'),
            ],
          ),
        ),
        floatingActionButton: patient == null
            ? null
            : _Actions(
                patientName: name!,
                otherDoctor: data!['otherDoctorVisit'] as Json?,
              ),
        body: switch (patient) {
          null when lookup.hasError => Center(
            child: TextButton(
              onPressed: () => ref.invalidate(patientLookupProvider(patientId)),
              child: Text('${errorText(lookup.error!)} Tap to retry.'),
            ),
          ),
          null => const Center(child: CircularProgressIndicator()),
          final patient => Column(
            children: [
              PatientHeader(patient),
              Expanded(
                child: TabBarView(
                  children: [
                    VisitsTab(patientId),
                    PrescriptionsTab(patientId),
                    LabsTab(patientId),
                    IvsTab(patientId),
                  ],
                ),
              ),
            ],
          ),
        },
      ),
    );
  }
}

class _Actions extends StatelessWidget {
  const _Actions({required this.patientName, required this.otherDoctor});

  final String patientName;
  final Json? otherDoctor;

  @override
  Widget build(BuildContext context) {
    final about = CallContext.patient(patientName);
    final other = otherDoctor;
    return Column(
      mainAxisSize: MainAxisSize.min,
      crossAxisAlignment: CrossAxisAlignment.end,
      spacing: 12,
      children: [
        if (other != null)
          FloatingActionButton.extended(
            heroTag: null,
            icon: const Icon(Icons.medical_services_outlined),
            label: Text('Call ${other['doctorName'] ?? 'current doctor'}'),
            onPressed: () => showCallSheet(
              context,
              about.withVisit(
                other['visitId'] as int,
                userId: other['doctorUserId'] as int,
              ),
            ),
          ),
        CallStaffFab(callContext: about),
      ],
    );
  }
}
