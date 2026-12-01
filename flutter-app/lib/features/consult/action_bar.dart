import 'dart:async';

import 'package:material_ui/material_ui.dart';

import 'consult_controller.dart';

/// Part of the body, so the Scaffold lifts it above the keyboard.
class ConsultActionBar extends StatefulWidget {
  const ConsultActionBar(
    this.consult, {
    super.key,
    required this.onSaveDraft,
    required this.onComplete,
  });

  final ConsultController consult;
  final VoidCallback onSaveDraft;
  final VoidCallback onComplete;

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
        ? 'Last saved ${age.inMinutes}m ago'
        : 'Last saved ${age.inSeconds}s ago';
  }

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final busy = widget.consult.busy;
    return Material(
      color: theme.colorScheme.surface,
      elevation: 8,
      child: SafeArea(
        top: false,
        minimum: const EdgeInsets.fromLTRB(12, 8, 12, 8),
        child: Column(
          mainAxisSize: MainAxisSize.min,
          spacing: 6,
          children: [
            if (_saved case final saved?)
              Text(saved, style: theme.textTheme.bodySmall),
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
                  child: FilledButton(
                    onPressed: busy ? null : widget.onComplete,
                    child: Text(busy ? 'Saving…' : 'Complete Consult'),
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
