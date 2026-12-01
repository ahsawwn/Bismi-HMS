import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/api/api_exception.dart';
import '../../shared/models/visit_token.dart';
import '../queue/call_next.dart';
import '../queue/queue_api.dart';
import 'consult_api.dart';
import 'consult_editor.dart';
import 'history_sheet.dart';
import 'patient_block.dart';
import 'section_card.dart';

/// A waiting patient is previewed; once called in, the consult opens.
class ConsultScreen extends ConsumerStatefulWidget {
  const ConsultScreen({super.key, required this.visitId});

  final int visitId;

  @override
  ConsumerState<ConsultScreen> createState() => _ConsultScreenState();
}

class _ConsultScreenState extends ConsumerState<ConsultScreen> {
  /// Kept after the token leaves the queue, so closing it on the desktop
  /// doesn't close the form while the doctor is typing.
  VisitToken? _token;

  @override
  Widget build(BuildContext context) {
    final queue = ref.watch(doctorQueueProvider);
    final group = queue.value;
    final visit = ref.watch(visitProvider(widget.visitId)).value;
    final patientId = visit?['patientId'] as int?;
    final current = group?.inConsult;
    if (current?.visitId == widget.visitId) _token ??= current;
    final waiting = group?.waiting
        .where((token) => token.visitId == widget.visitId)
        .firstOrNull;
    final label = (_token ?? waiting)?.tokenLabel;
    return Scaffold(
      appBar: AppBar(
        title: Text(label ?? 'Visit #${widget.visitId}'),
        actions: [
          if (patientId != null)
            IconButton(
              tooltip: 'Patient history',
              icon: const Icon(Icons.history),
              onPressed: () {
                closeKeyboard();
                showHistory(context, patientId, widget.visitId);
              },
            ),
        ],
      ),
      body: switch (_token) {
        final token? => ConsultEditor(
          visitId: widget.visitId,
          tokenLabel: token.tokenLabel,
        ),
        null when group == null && queue.hasError => Center(
          child: TextButton(
            onPressed: () => ref.invalidate(doctorQueueProvider),
            child: Text('${errorText(queue.error!)} Tap to retry.'),
          ),
        ),
        null when group == null && queue.isLoading => const Center(
          child: CircularProgressIndicator(),
        ),
        null => _preview(group, waiting),
      },
    );
  }

  Widget _preview(QueueGroup? group, VisitToken? waiting) => Column(
    children: [
      Expanded(
        child: ListView(
          padding: const EdgeInsets.all(16),
          children: [
            PatientBlock(visitId: widget.visitId),
            const SizedBox(height: 16),
            Text(_hint(group, waiting)),
          ],
        ),
      ),
      if (group != null && waiting != null && group.inConsult == null)
        CallNextButton(group: group, replace: true),
    ],
  );

  String _hint(QueueGroup? group, VisitToken? waiting) {
    if (group == null || waiting == null) {
      return 'This patient is not waiting or in consultation with you.';
    }
    if (group.inConsult case final current?) {
      return 'Finish ${current.tokenLabel} before calling the next patient.';
    }
    final next = group.waiting.first;
    return next.id == waiting.id
        ? 'This patient is next.'
        : 'Patients are called in order; ${next.tokenLabel} is next.';
  }
}
