import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import 'permissions.dart';

/// Shows an action disabled (never hidden) when the user lacks the permission,
/// with a tooltip saying why. `builder` gets `enabled` to pass to the button.
class PermissionGate extends ConsumerWidget {
  const PermissionGate({
    super.key,
    required this.permission,
    required this.action,
    required this.builder,
  });

  final String permission;

  /// Finishes "You don't have permission to …".
  final String action;
  final Widget Function(BuildContext context, bool enabled) builder;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final allowed = ref.watch(hasPermissionProvider(permission));
    final child = builder(context, allowed);
    if (allowed) return child;
    return Tooltip(
      message: "You don't have permission to $action",
      triggerMode: TooltipTriggerMode.tap,
      child: child,
    );
  }
}
