import 'package:material_ui/material_ui.dart';

/// Bottom bar of the walk-in screen: Next on the patient step; Back and
/// "Send to reception (N)" on the tests step.
class LabWalkinActions extends StatelessWidget {
  const LabWalkinActions({
    super.key,
    required this.onTests,
    required this.saving,
    required this.count,
    required this.onBack,
    required this.onNext,
    required this.onSend,
  });

  final bool onTests;
  final bool saving;
  final int count;
  final VoidCallback onBack;
  final VoidCallback onNext;
  final VoidCallback onSend;

  @override
  Widget build(BuildContext context) => Row(
    children: [
      if (onTests)
        TextButton(
          onPressed: saving ? null : onBack,
          child: const Text('Back'),
        ),
      const Spacer(),
      FilledButton(
        onPressed: saving ? null : (onTests ? onSend : onNext),
        child: Text(switch ((onTests, saving)) {
          (false, _) => 'Next: tests',
          (true, true) => 'Sending…',
          (true, false) => 'Send to reception ($count)',
        }),
      ),
    ],
  );
}
