import 'package:material_ui/material_ui.dart';

import 'compact_dialog.dart';

Future<bool> confirm(
  BuildContext context, {
  required String title,
  required String message,
  required String action,
}) async {
  final yes = await showDialog<bool>(
    context: context,
    builder: (context) => CompactDialog(
      title: title,
      content: Text(message),
      primary: FilledButton(
        onPressed: () => Navigator.pop(context, true),
        child: Text(action),
      ),
    ),
  );
  return yes ?? false;
}
