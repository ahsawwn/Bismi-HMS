import 'package:material_ui/material_ui.dart';

import '../api/api_exception.dart';
import '../theme/app_theme.dart';

/// An inline failure with a Retry button. Never a blank screen.
class ErrorCard extends StatelessWidget {
  const ErrorCard(this.error, {super.key, required this.onRetry});

  final Object error;
  final VoidCallback onRetry;

  @override
  Widget build(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
    return Container(
      padding: const EdgeInsets.fromLTRB(16, 8, 8, 8),
      decoration: BoxDecoration(
        color: scheme.error.withValues(alpha: 0.08),
        border: Border.all(color: scheme.error.withValues(alpha: 0.4)),
        borderRadius: BorderRadius.circular(radiusCard),
      ),
      child: Row(
        spacing: 12,
        children: [
          Icon(Icons.error_outline, color: scheme.error),
          Expanded(
            child: Text(
              errorText(error),
              style: TextStyle(color: scheme.error, fontSize: 13),
            ),
          ),
          TextButton(onPressed: onRetry, child: const Text('Retry')),
        ],
      ),
    );
  }
}

/// [ErrorCard] centred in a scrollable area, so pull-to-refresh still works.
class ErrorView extends StatelessWidget {
  const ErrorView(this.error, {super.key, required this.onRetry});

  final Object error;
  final VoidCallback onRetry;

  @override
  Widget build(BuildContext context) => ListView(
    physics: const AlwaysScrollableScrollPhysics(),
    padding: const EdgeInsets.all(16),
    children: [ErrorCard(error, onRetry: onRetry)],
  );
}
