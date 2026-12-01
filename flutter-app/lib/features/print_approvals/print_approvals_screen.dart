import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/models/print_request.dart';
import '../../shared/time.dart';
import '../../shared/widgets/app_messages.dart';
import '../../shared/widgets/async_list.dart';
import '../../shared/widgets/reason_dialog.dart';
import '../../shared/widgets/status_badge.dart';
import '../lab/lab_groups.dart' show visitLine;
import 'print_approvals_api.dart';

class PrintApprovalsScreen extends ConsumerWidget {
  const PrintApprovalsScreen({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    return AsyncList<List<PrintRequest>>(
      value: ref.watch(pendingPrintsProvider),
      onRefresh: () => ref.refresh(pendingPrintsProvider.future),
      empty: (_) => 'No print requests are waiting.',
      items: (requests) => [
        for (final request in requests)
          _RequestCard(request, key: ValueKey(request.id)),
      ],
    );
  }
}

String printKindLabel(PrintKind kind) => switch (kind) {
  PrintKind.labReport => 'Lab Report',
  PrintKind.packet => 'Full Packet',
  PrintKind.prescription => 'Prescription',
  PrintKind.invoice => 'Invoice',
  PrintKind.billingHandoff => 'Billing handoff',
};

class _RequestCard extends ConsumerStatefulWidget {
  const _RequestCard(this.request, {super.key});

  final PrintRequest request;

  @override
  ConsumerState<_RequestCard> createState() => _RequestCardState();
}

class _RequestCardState extends ConsumerState<_RequestCard> {
  bool _busy = false;

  Future<void> _run(Future<void> Function() action, String done) async {
    setState(() => _busy = true);
    try {
      await action();
      showMessage(done);
    } catch (error) {
      showFailure(error);
    }
    // Also after a failure: someone else may have answered it already.
    if (!mounted) return;
    ref.invalidate(pendingPrintsProvider);
    setState(() => _busy = false);
  }

  Future<void> _reject() async {
    final reason = await askReason(
      context,
      title: 'Reject this print request?',
      hint: 'e.g. Results need a recheck',
      action: 'Reject',
    );
    if (reason == null || !mounted) return;
    final api = ref.read(printApprovalsApiProvider);
    await _run(
      () => api.reject(widget.request.id, reason),
      'Print request rejected',
    );
  }

  @override
  Widget build(BuildContext context) {
    final request = widget.request;
    final api = ref.read(printApprovalsApiProvider);
    return Card(
      child: Column(
        children: [
          ListTile(
            title: Text(request.patientName),
            subtitle: Text(
              '${visitLine(request.visitId, request.tokenLabel, request.doctorName)}\n'
              'Asked by ${request.requestedBy} · waiting ${waitText(request.createdAt).toLowerCase()}',
            ),
            trailing: StatusBadge(printKindLabel(request.kind)),
          ),
          Padding(
            padding: const EdgeInsets.fromLTRB(12, 0, 12, 12),
            child: Row(
              spacing: 8,
              children: [
                Expanded(
                  child: FilledButton(
                    onPressed: _busy
                        ? null
                        : () => _run(
                            () => api.approve(request.id),
                            'Print request approved',
                          ),
                    child: const Text('Approve'),
                  ),
                ),
                Expanded(
                  child: OutlinedButton(
                    onPressed: _busy ? null : _reject,
                    child: const Text('Reject'),
                  ),
                ),
              ],
            ),
          ),
        ],
      ),
    );
  }
}
