import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/api/api_exception.dart';
import '../call_staff/call_context.dart';
import '../call_staff/call_fab.dart';
import 'notes_tab.dart';
import 'orders_tab.dart';
import 'overview_tab.dart';
import 'vitals_form.dart';
import 'vitals_tab.dart';
import 'ward_api.dart';

/// One admitted patient, nurse view: Vitals (default), Orders, Notes, Overview.
class AdmissionScreen extends ConsumerWidget {
  const AdmissionScreen({super.key, required this.admissionId});

  final int admissionId;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final detail = ref.watch(admissionDetailProvider(admissionId));
    final data = detail.value;
    final active = data?['status'] == 'admitted';
    return DefaultTabController(
      length: 4,
      child: Scaffold(
        appBar: AppBar(
          title: Text(
            data == null ? 'Patient' : '${data['patientName']} · ${data['bedNumber']}',
          ),
          bottom: const TabBar(
            tabs: [
              Tab(text: 'Vitals'),
              Tab(text: 'Orders'),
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
              NotesTab(admissionId, active: active),
              OverviewTab(value),
            ],
          ),
          AsyncValue(:final error?) => Center(
            child: TextButton(
              onPressed: () => ref.invalidate(admissionDetailProvider(admissionId)),
              child: Text('${errorText(error)} Tap to retry.'),
            ),
          ),
          _ => const Center(child: CircularProgressIndicator()),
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
