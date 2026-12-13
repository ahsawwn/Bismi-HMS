import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/theme/app_theme.dart';
import 'nurse_duty_api.dart';

/// No GPS, no auto-pause on leaving WiFi — a nurse flips this by hand when
/// actually leaving the premises (prayer, meal, errand...). Home visit
/// start/complete never touch it: an active one just shows "On home visit".
const _pauseReasons = [
  'Prayer break',
  'Meal break',
  'Personal',
  'Leaving premises',
  'Other',
];

/// Top-bar chip, same shape as the doctor's `DutyStatusChip`:
/// green "On duty" · amber "Paused · reason" · grey "Off duty" (check in first).
class NurseDutyChip extends ConsumerWidget {
  const NurseDutyChip({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final status = ref.watch(nurseDutyProvider).value;
    if (status == null) return const SizedBox.shrink();
    final label = switch (status.status) {
      'on' when status.onHomeVisit => 'On home visit',
      'on' => 'On duty',
      'paused' => 'Paused${status.reason != null ? ' · ${status.reason}' : ''}',
      _ => 'Off duty',
    };
    final color = switch (status.status) {
      'on' => StatusTone.success,
      'paused' => StatusTone.warning,
      _ => Theme.of(context).colorScheme.onSurfaceVariant,
    };
    return ActionChip(
      avatar: Icon(Icons.circle, size: 10, color: color),
      label: Text(label),
      onPressed: status.onHomeVisit
          ? null // the home-visit banner's Start/Complete buttons drive this.
          : () => _openSheet(context, ref, status.status),
    );
  }

  Future<void> _openSheet(BuildContext context, WidgetRef ref, String current) async {
    final api = ref.read(nurseDutyApiProvider);
    Future<void> apply(String next, [String? reason]) async {
      Navigator.of(context).pop();
      try {
        await api.setStatus(next, reason);
        ref.invalidate(nurseDutyProvider);
      } catch (error) {
        if (context.mounted) {
          ScaffoldMessenger.of(
            context,
          ).showSnackBar(SnackBar(content: Text('$error')));
        }
      }
    }

    if (current == 'off') {
      await showModalBottomSheet<void>(
        context: context,
        builder: (sheetContext) => SafeArea(
          child: Column(
            mainAxisSize: MainAxisSize.min,
            children: const [
              ListTile(
                leading: Icon(Icons.qr_code_scanner),
                title: Text('Check in to go on duty'),
                subtitle: Text('Scan the QR code at the attendance station.'),
              ),
            ],
          ),
        ),
      );
      return;
    }
    await showModalBottomSheet<void>(
      context: context,
      builder: (sheetContext) => SafeArea(
        child: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            if (current == 'on') ...[
              const ListTile(title: Text('Pause duty')),
              for (final reason in _pauseReasons)
                ListTile(
                  title: Text(reason),
                  onTap: () => apply('paused', reason),
                ),
              const Divider(height: 1),
            ] else
              ListTile(
                leading: const Icon(Icons.play_arrow),
                title: const Text('Resume duty'),
                onTap: () => apply('on'),
              ),
            ListTile(
              leading: const Icon(Icons.logout),
              title: const Text('Check out (end of day)'),
              subtitle: const Text('Scan the QR code at the attendance station.'),
              onTap: () => Navigator.of(sheetContext).pop(),
            ),
          ],
        ),
      ),
    );
  }
}
