import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../call_staff/call_context.dart';
import '../call_staff/call_fab.dart';
import 'blood_tab.dart';
import 'notes_tab.dart';
import 'orders_tab.dart';
import 'overview_tab.dart';
import 'vitals_form.dart';
import 'vitals_tab.dart';
import 'ward_api.dart';
import '../../shared/widgets/error_card.dart';
import '../../shared/widgets/skeleton.dart';

/// One admitted patient, nurse view: Vitals (default), Orders, Blood, Notes, Overview.
class AdmissionScreen extends ConsumerWidget {
  const AdmissionScreen({super.key, required this.admissionId});

  final int admissionId;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final detail = ref.watch(admissionDetailProvider(admissionId));
    final data = detail.value;
    final active = data?['status'] == 'admitted';
    return DefaultTabController(
      length: 5,
      child: Scaffold(
        appBar: AppBar(
          title: Text(
            data == null
                ? 'Patient'
                : '${data['patientName']} · ${data['bedNumber']}',
          ),
          bottom: const TabBar(
            isScrollable: true,
            tabAlignment: TabAlignment.start,
            tabs: [
              Tab(text: 'Vitals'),
              Tab(text: 'Orders'),
              Tab(text: 'Blood'),
              Tab(text: 'Notes'),
              Tab(text: 'Overview'),
            ],
          ),
        ),
        floatingActionButton: data == null || !active
            ? null
            : _Fab(admissionId: admissionId, patient: '${data['patientName']}'),
        body: switch (detail) {
          AsyncValue(:final value?) => TabBarView(
            children: [
              VitalsTab(admissionId),
              OrdersTab(admissionId, active: active),
              BloodTab(admissionId, active: active),
              NotesTab(admissionId, active: active),
              OverviewTab(value),
            ],
          ),
          AsyncValue(:final error?) => ErrorView(
            error,
            onRetry: () => ref.invalidate(admissionDetailProvider(admissionId)),
          ),
          _ => const SkeletonList(count: 4),
        },
      ),
    );
  }
}

/// "Record Vitals" on the Vitals tab; "Call staff" on the others.
class _Fab extends StatelessWidget {
  const _Fab({required this.admissionId, required this.patient});

  final int admissionId;
  final String patient;

  @override
  Widget build(BuildContext context) {
    final tabs = DefaultTabController.of(context);
    return ListenableBuilder(
      listenable: tabs,
      builder: (context, _) => tabs.index == 0
          ? FloatingActionButton.extended(
              heroTag: null,
              icon: const Icon(Icons.monitor_heart_outlined),
              label: const Text('Record Vitals'),
              onPressed: () => showVitalsForm(context, admissionId),
            )
          : CallStaffFab(callContext: CallContext.patient(patient)),
    );
  }
}
