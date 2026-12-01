import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/models/lab_order.dart';
import '../../shared/widgets/app_messages.dart';
import '../print_approvals/print_approvals_api.dart';
import 'lab_api.dart';

class CompleteOrderBar extends StatelessWidget {
  const CompleteOrderBar({
    super.key,
    required this.ready,
    required this.onComplete,
  });

  final bool ready;
  final Future<void> Function() onComplete;

  @override
  Widget build(BuildContext context) => _ActionBar(
    label: 'Complete Order',
    icon: Icons.task_alt,
    onPressed: ready ? onComplete : null,
  );
}

/// A completed order's report goes to reception, who print it once the request
/// is approved.
class ReportBar extends ConsumerWidget {
  const ReportBar(this.order, {super.key});

  final LabOrder order;

  Future<void> _send(WidgetRef ref) async {
    try {
      await ref.read(labApiProvider).sendReport(order);
      ref.invalidate(pendingPrintsProvider);
      showMessage('Report sent to Print Approvals');
    } catch (error) {
      showFailure(error);
    }
  }

  @override
  Widget build(BuildContext context, WidgetRef ref) => _ActionBar(
    label: 'Send to reception',
    icon: Icons.send_outlined,
    onPressed: () => _send(ref),
  );
}

class _ActionBar extends StatefulWidget {
  const _ActionBar({
    required this.label,
    required this.icon,
    required this.onPressed,
  });

  final String label;
  final IconData icon;
  final Future<void> Function()? onPressed;

  @override
  State<_ActionBar> createState() => _ActionBarState();
}

class _ActionBarState extends State<_ActionBar> {
  bool _busy = false;

  Future<void> _run(Future<void> Function() action) async {
    setState(() => _busy = true);
    try {
      await action();
    } finally {
      if (mounted) setState(() => _busy = false);
    }
  }

  @override
  Widget build(BuildContext context) => SafeArea(
    child: Padding(
      padding: EdgeInsets.fromLTRB(
        16,
        8,
        16,
        8 + MediaQuery.viewInsetsOf(context).bottom,
      ),
      child: Column(
        mainAxisSize: MainAxisSize.min,
        children: [
          FilledButton.icon(
            onPressed: _press(widget.onPressed),
            icon: Icon(widget.icon),
            label: Text(_busy ? 'Please wait…' : widget.label),
          ),
        ],
      ),
    ),
  );

  VoidCallback? _press(Future<void> Function()? action) =>
      _busy || action == null ? null : () => _run(action);
}
