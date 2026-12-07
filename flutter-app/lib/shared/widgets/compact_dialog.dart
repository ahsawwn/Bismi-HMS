import 'package:material_ui/material_ui.dart';

import '../theme/app_theme.dart';

/// A centred dialog at most 320dp wide with its actions stacked: the primary
/// action on top, full width, Cancel below it.
class CompactDialog extends StatelessWidget {
  const CompactDialog({
    super.key,
    required this.title,
    required this.content,
    required this.primary,
    this.cancelLabel = 'Cancel',
  });

  final String title;
  final Widget content;
  final Widget primary;
  final String cancelLabel;

  @override
  Widget build(BuildContext context) => Dialog(
    insetPadding: const EdgeInsets.symmetric(horizontal: 24, vertical: 24),
    child: ConstrainedBox(
      constraints: const BoxConstraints(maxWidth: 320),
      child: SingleChildScrollView(
        padding: const EdgeInsets.fromLTRB(20, 20, 20, 8),
        child: Column(
          mainAxisSize: MainAxisSize.min,
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            Text(
              title,
              style: AppText.heading.copyWith(
                fontSize: 17,
                color: Theme.of(context).colorScheme.onSurface,
              ),
            ),
            const SizedBox(height: 8),
            DefaultTextStyle.merge(
              style: TextStyle(
                fontSize: 14,
                color: Theme.of(context).colorScheme.onSurfaceVariant,
              ),
              child: content,
            ),
            const SizedBox(height: 20),
            primary,
            const SizedBox(height: 4),
            TextButton(
              onPressed: () => Navigator.pop(context),
              child: Text(cancelLabel),
            ),
          ],
        ),
      ),
    ),
  );
}
