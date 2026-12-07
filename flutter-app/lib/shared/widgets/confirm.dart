import 'package:flutter/services.dart';
import 'package:material_ui/material_ui.dart';

import 'compact_dialog.dart';

Future<bool> confirm(
  BuildContext context, {
  required String title,
  required String message,
  required String action,

  /// Red action and a medium haptic: for log out, cancel, discard.
  bool destructive = false,
}) async {
  final yes = await showDialog<bool>(
    context: context,
    builder: (context) => CompactDialog(
      title: title,
      content: Text(message),
      primary: FilledButton(
        style: destructive
            ? FilledButton.styleFrom(
                backgroundColor: Theme.of(context).colorScheme.error,
                foregroundColor: Theme.of(context).colorScheme.onError,
              )
            : null,
        onPressed: () {
          destructive
              ? HapticFeedback.mediumImpact()
              : HapticFeedback.lightImpact();
          Navigator.pop(context, true);
        },
        child: Text(action),
      ),
    ),
  );
  return yes ?? false;
}
