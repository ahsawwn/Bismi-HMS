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
    final network = error is NetworkException;
    return Container(
      padding: const EdgeInsets.fromLTRB(16, 12, 8, 12),
      decoration: BoxDecoration(
        color: scheme.error.withValues(alpha: 0.06),
        border: Border.all(color: scheme.error.withValues(alpha: 0.35)),
        borderRadius: BorderRadius.circular(radiusCard),
      ),
      child: Row(
        spacing: 12,
        children: [
          Icon(
            network ? Icons.wifi_off_outlined : Icons.error_outline,
            color: scheme.error,
            size: 20,
          ),
          Expanded(
            child: Column(
              mainAxisSize: MainAxisSize.min,
              crossAxisAlignment: CrossAxisAlignment.start,
              spacing: 2,
              children: [
                Text(
                  network ? 'Connection problem' : 'Could not load',
                  style: AppText.label.copyWith(
                    color: scheme.error,
                    fontWeight: FontWeight.w600,
                  ),
                ),
                Text(
                  errorText(error),
                  style: AppText.rowSubtitle.copyWith(color: scheme.error),
                ),
              ],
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
