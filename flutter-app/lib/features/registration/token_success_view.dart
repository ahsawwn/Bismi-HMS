import 'package:flutter/services.dart';
import 'package:go_router/go_router.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/money.dart';
import '../../shared/theme/tokens.dart';
import '../../shared/widgets/app_messages.dart';
import '../consult/consult_draft.dart';

/// After `create_reception_visit`: the token is already live in the doctor's
/// queue. The slip is only paper, printed later at the desk.
class TokenSuccessView extends StatelessWidget {
  const TokenSuccessView({
    super.key,
    required this.result,
    required this.feePaise,
  });

  final Json result;
  final int feePaise;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final token = result['token'] as Json;
    final visit = result['visit'] as Json;
    final label = token['tokenLabel'] as String;
    return SingleChildScrollView(
      padding: const EdgeInsets.all(AppSpace.xl),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          Icon(Icons.check_circle, size: 48, color: theme.colorScheme.primary),
          const SizedBox(height: AppSpace.md),
          Text(
            label,
            key: const Key('token-label'),
            textAlign: TextAlign.center,
            style: theme.textTheme.displayLarge?.copyWith(
              color: theme.colorScheme.primary,
              fontWeight: FontWeight.w700,
              fontFeatures: const [FontFeature.tabularFigures()],
            ),
          ),
          const SizedBox(height: AppSpace.sm),
          Text(
            token['patientName'] as String,
            textAlign: TextAlign.center,
            style: theme.textTheme.titleLarge,
          ),
          Text(
            '${token['doctorName']} · ${formatMoney(feePaise)}',
            textAlign: TextAlign.center,
            style: theme.textTheme.bodyLarge,
          ),
          const SizedBox(height: AppSpace.xl),
          Card(
            color: theme.colorScheme.secondaryContainer,
            child: const Padding(
              padding: EdgeInsets.all(AppSpace.lg),
              child: Text(
                'Show this number to the patient. '
                'Print the slip at the reception desk.',
                textAlign: TextAlign.center,
                style: TextStyle(fontSize: 16, fontWeight: FontWeight.w600),
              ),
            ),
          ),
          const SizedBox(height: AppSpace.xl),
          OutlinedButton.icon(
            icon: const Icon(Icons.copy),
            label: const Text('Copy token number'),
            onPressed: () async {
              await Clipboard.setData(ClipboardData(text: label));
              showMessage('$label copied');
            },
          ),
          const SizedBox(height: AppSpace.sm),
          OutlinedButton.icon(
            icon: const Icon(Icons.assignment_outlined),
            label: const Text('View visit'),
            onPressed: () => context.pushReplacement(
              '/reception/patient/${visit['patientId']}',
            ),
          ),
          const SizedBox(height: AppSpace.sm),
          SizedBox(
            height: 48,
            child: FilledButton.icon(
              icon: const Icon(Icons.person_add_alt_1),
              label: const Text('Register another'),
              onPressed: () => context.go('/reception/patients'),
            ),
          ),
        ],
      ),
    );
  }
}
