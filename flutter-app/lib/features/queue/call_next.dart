import 'dart:async';

import 'package:flutter/services.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/models/visit_token.dart';
import '../../shared/widgets/app_messages.dart';
import 'queue_api.dart';

/// Calls the next patient and opens that patient's consult. The server picks
/// the patient; while one is in consultation it announces them again.
class CallNextButton extends ConsumerStatefulWidget {
  const CallNextButton({super.key, required this.group, this.replace = false});

  final QueueGroup group;

  /// Replaces the open preview instead of pushing on top of it.
  final bool replace;

  @override
  ConsumerState<CallNextButton> createState() => _CallNextButtonState();
}

class _CallNextButtonState extends ConsumerState<CallNextButton> {
  bool _calling = false;

  Future<void> _call() async {
    unawaited(HapticFeedback.lightImpact());
    setState(() => _calling = true);
    try {
      final token = await ref
          .read(queueApiProvider)
          .callNext(widget.group.doctorId);
      if (token == null) {
        showMessage('No patients are waiting.');
        return;
      }
      showMessage('Calling ${token.tokenLabel} — ${token.patientName}');
      if (!mounted) return;
      final path = '/doctor/visit/${token.visitId}';
      widget.replace ? context.pushReplacement(path) : context.push(path);
    } catch (error) {
      showFailure(error);
    } finally {
      if (mounted) {
        ref.invalidate(doctorQueueProvider);
        setState(() => _calling = false);
      }
    }
  }

  @override
  Widget build(BuildContext context) {
    final current = widget.group.inConsult;
    final next = widget.group.waiting.firstOrNull;
    final scheme = Theme.of(context).colorScheme;
    return DecoratedBox(
      decoration: BoxDecoration(
        color: scheme.surface,
        border: Border(top: BorderSide(color: scheme.outline)),
      ),
      child: SafeArea(
        top: false,
        minimum: const EdgeInsets.fromLTRB(16, 12, 16, 12),
        child: FilledButton.icon(
          onPressed: _calling || (current ?? next) == null ? null : _call,
          icon: const Icon(Icons.campaign_outlined, size: 20),
          label: Text(switch ((_calling, current, next)) {
            (true, _, _) => 'Calling…',
            (_, final token?, _) => 'Call again · ${token.tokenLabel}',
            (_, _, final token?) => 'Call Next · ${token.tokenLabel}',
            _ => 'Call Next',
          }),
        ),
      ),
    );
  }
}
