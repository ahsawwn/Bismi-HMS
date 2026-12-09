import 'package:go_router/go_router.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/theme/tokens.dart';
import '../consult/consult_draft.dart';

/// After the walk-in is saved: reporting time to tell the patient, and where
/// to send them. The receipt (it carries prices) prints at the reception desk.
class LabWalkinSuccess extends StatelessWidget {
  const LabWalkinSuccess({
    super.key,
    required this.result,
    required this.onAnother,
  });

  final Json result;
  final VoidCallback onAnother;

  @override
  Widget build(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
    return ListView(
      padding: const EdgeInsets.all(AppSpace.lg),
      children: [
        Icon(Icons.check_circle_outline, size: 56, color: scheme.primary),
        const SizedBox(height: AppSpace.md),
        Text(
          'Visit #${result['visitId']} · order #${result['labOrderId']}',
          textAlign: TextAlign.center,
          style: Theme.of(context).textTheme.bodySmall,
        ),
        const SizedBox(height: AppSpace.lg),
        Card(
          child: Padding(
            padding: const EdgeInsets.all(AppSpace.lg),
            child: Column(
              children: [
                Text(
                  'RESULTS READY',
                  style: Theme.of(context).textTheme.labelMedium,
                ),
                const SizedBox(height: 4),
                Text(
                  '${result['reportingTime']}',
                  style: Theme.of(context).textTheme.headlineSmall,
                ),
              ],
            ),
          ),
        ),
        const SizedBox(height: AppSpace.lg),
        const Text(
          'Send the patient to reception to pay. Reception prints the receipt with '
          'the reporting time; results are released once it is paid.',
          textAlign: TextAlign.center,
        ),
        const SizedBox(height: AppSpace.xl),
        FilledButton.icon(
          onPressed: onAnother,
          icon: const Icon(Icons.person_add_alt),
          label: const Text('Register another'),
        ),
        const SizedBox(height: AppSpace.sm),
        OutlinedButton(
          onPressed: () => context.pop(),
          child: const Text('Done'),
        ),
      ],
    );
  }
}
