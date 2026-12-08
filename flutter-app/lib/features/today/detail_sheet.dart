import 'package:material_ui/material_ui.dart';

import '../../shared/theme/tokens.dart';

/// A read-only breakdown: label/value rows and an optional note. No actions.
Future<void> showDetailSheet(
  BuildContext context, {
  required String title,
  required List<(String, String)> rows,
  String? note,
}) => showModalBottomSheet<void>(
  context: context,
  useSafeArea: true,
  showDragHandle: true,
  builder: (context) => SafeArea(
    child: Padding(
      padding: const EdgeInsets.fromLTRB(
        AppSpace.lg,
        0,
        AppSpace.lg,
        AppSpace.lg,
      ),
      child: Column(
        mainAxisSize: MainAxisSize.min,
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          Text(title, style: AppText.title),
          const SizedBox(height: AppSpace.md),
          for (final (label, value) in rows)
            Padding(
              padding: const EdgeInsets.symmetric(vertical: 6),
              child: Row(
                children: [
                  Expanded(child: Text(label)),
                  Text(value, style: AppText.money),
                ],
              ),
            ),
          if (note != null) ...[
            const SizedBox(height: AppSpace.md),
            Text(
              note,
              style: AppText.caption.copyWith(
                color: Theme.of(context).colorScheme.onSurfaceVariant,
              ),
            ),
          ],
        ],
      ),
    ),
  ),
);
