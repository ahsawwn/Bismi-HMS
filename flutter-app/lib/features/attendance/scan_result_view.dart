import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/theme/tokens.dart';
import 'attendance_api.dart';
import 'attendance_state.dart';

/// After a scan: "Checked in at 09:14" with today's worked time, or the
/// refusal (expired, already used, off the hospital network…) with Retry.
class ScanResultView extends ConsumerWidget {
  const ScanResultView({
    super.key,
    required this.ok,
    required this.message,
    required this.onRetry,
    required this.onAskAdmin,
  });

  final bool ok;
  final String message;
  final VoidCallback onRetry;
  final void Function(AttendanceAction action) onAskAdmin;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final scheme = Theme.of(context).colorScheme;
    final state = ref.watch(myAttendanceStateProvider).value;
    return SafeArea(
      child: Padding(
        padding: const EdgeInsets.all(AppSpace.lg),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            const Spacer(),
            Icon(
              ok ? Icons.check_circle : Icons.error_outline,
              size: 72,
              color: ok ? scheme.primary : scheme.error,
            ),
            const SizedBox(height: AppSpace.md),
            Text(
              message,
              textAlign: TextAlign.center,
              style: Theme.of(context).textTheme.titleLarge,
            ),
            if (ok && state != null) ...[
              const SizedBox(height: AppSpace.sm),
              Text(
                'Worked today: ${workedText(state.workedMinutes)}',
                textAlign: TextAlign.center,
                style: Theme.of(context).textTheme.bodyLarge,
              ),
            ],
            const Spacer(),
            if (ok)
              FilledButton(
                onPressed: () => Navigator.maybePop(context),
                child: const Text('Done'),
              )
            else ...[
              FilledButton(onPressed: onRetry, child: const Text('Scan again')),
              if (state != null &&
                  state.choices.isNotEmpty &&
                  state.pendingOverride == null)
                TextButton(
                  onPressed: () => onAskAdmin(state.choices.first),
                  child: Text(
                    'Ask an admin to ${state.choices.first.label.toLowerCase()}',
                  ),
                ),
              TextButton(
                onPressed: () => Navigator.maybePop(context),
                child: const Text('Cancel'),
              ),
            ],
          ],
        ),
      ),
    );
  }
}
