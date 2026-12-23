import 'dart:async';

import 'package:flutter/services.dart';
import 'package:material_ui/material_ui.dart';

import 'consult_controller.dart';

/// Part of the body, so the Scaffold lifts it above the keyboard.
class ConsultActionBar extends StatefulWidget {
  const ConsultActionBar(
    this.consult, {
    super.key,
    required this.onSaveDraft,
    required this.onComplete,
    this.completeDisabledReason,
  });

  final ConsultController consult;
  final VoidCallback onSaveDraft;
  final VoidCallback onComplete;

  /// Set to disable "Complete Consult" with a tooltip (e.g. vitals missing);
  /// never hidden.
  final String? completeDisabledReason;

  @override
  State<ConsultActionBar> createState() => _ConsultActionBarState();
}

class _ConsultActionBarState extends State<ConsultActionBar> {
  late final Timer _clock;

  @override
  void initState() {
    super.initState();
    _clock = Timer.periodic(const Duration(seconds: 1), (_) => setState(() {}));
  }

  @override
  void dispose() {
    _clock.cancel();
    super.dispose();
  }

  String? get _saved {
    final at = widget.consult.lastSavedAt;
    if (at == null) return null;
    final age = DateTime.now().difference(at);
    return age.inMinutes > 0
        ? 'Saved ${age.inMinutes}m ago'
        : 'Saved ${age.inSeconds}s ago';
  }

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final busy = widget.consult.busy;
    final muted = theme.colorScheme.onSurfaceVariant;
    return DecoratedBox(
      decoration: BoxDecoration(
        color: theme.colorScheme.surface,
        border: Border(top: BorderSide(color: theme.colorScheme.outline)),
      ),
      child: SafeArea(
        top: false,
        minimum: const EdgeInsets.fromLTRB(16, 8, 16, 12),
        child: Column(
          mainAxisSize: MainAxisSize.min,
          spacing: 8,
          children: [
            if (_saved case final saved?)
              Row(
                mainAxisAlignment: MainAxisAlignment.center,
                spacing: 4,
                children: [
                  Icon(Icons.cloud_done_outlined, size: 14, color: muted),
                  Text(saved, style: theme.textTheme.bodySmall),
                ],
              ),
            Row(
              spacing: 8,
              children: [
                Expanded(
                  child: OutlinedButton(
                    onPressed: busy ? null : widget.onSaveDraft,
                    child: const Text('Save Draft'),
                  ),
                ),
                Expanded(
                  child: Tooltip(
                    message: widget.completeDisabledReason ?? '',
                    child: FilledButton(
                      onPressed: busy || widget.completeDisabledReason != null
                          ? null
                          : () {
                              HapticFeedback.lightImpact();
                              widget.onComplete();
                            },
                      child: Text(busy ? 'Saving…' : 'Complete Consult'),
                    ),
                  ),
                ),
              ],
            ),
          ],
        ),
      ),
    );
  }
}
