import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/widgets/error_card.dart';
import '../../shared/widgets/skeleton.dart';
import '../consult/consult_draft.dart';
import '../documents/documents_tab.dart';
import 'desk_quick_actions.dart';
import 'desk_record_tabs.dart';
import 'history_tabs.dart';
import 'patient_header.dart';
import 'patients_api.dart';

/// One patient's full record for admin or reception. Reception may create a
/// visit + token from here; no edit, no payment, no printing.
class DeskPatientScreen extends ConsumerWidget {
  const DeskPatientScreen({
    super.key,
    required this.patientId,
    required this.role,
  });

  final int patientId;

  /// `admin` or `reception`.
  final String role;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final lookup = ref.watch(patientLookupProvider(patientId));
    final data = lookup.value;
    final patient = data?['patient'] as Json?;
    return DefaultTabController(
      length: 6,
      child: Scaffold(
        appBar: AppBar(
          title: Text(patient?['name'] as String? ?? 'Patient'),
          bottom: const TabBar(
            isScrollable: true,
            tabs: [
              Tab(text: 'Visits'),
              Tab(text: 'Prescriptions'),
              Tab(text: 'Labs'),
              Tab(text: 'Invoices'),
              Tab(text: 'Documents'),
              Tab(text: 'Obstetric'),
            ],
          ),
        ),
        body: switch (patient) {
          null when lookup.hasError => ErrorView(
            lookup.error!,
            onRetry: () => ref.invalidate(patientLookupProvider(patientId)),
          ),
          null => const SkeletonList(count: 4),
          final patient => Column(
            children: [
              PatientHeader(patient),
              if (role == 'reception')
                DeskQuickActions(
                  patientId: patientId,
                  patient: patient,
                  openVisit: data!['openVisit'] as Json?,
                ),
              DeskOnlyBanner(
                role == 'reception'
                    ? 'Payments and printing (token slips included) are done at the reception desk.'
                    : 'Read-only. Edits and payments are made on the desktop.',
              ),
              Expanded(
                child: TabBarView(
                  children: [
                    VisitsTab(patientId),
                    PrescriptionsTab(patientId),
                    LabsTab(patientId),
                    InvoicesTab(patientId),
                    DocumentsTab(patientId),
                    ObstetricTab(patientId),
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
