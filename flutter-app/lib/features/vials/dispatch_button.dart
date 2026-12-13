import 'package:go_router/go_router.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/theme/app_theme.dart';
import '../../shared/widgets/app_card.dart';

/// Lab Pending header: opens the external lab dispatch screen.
class DispatchButton extends StatelessWidget {
  const DispatchButton({super.key});

  @override
  Widget build(BuildContext context) {
    final muted = Theme.of(context).colorScheme.onSurfaceVariant;
    return Padding(
      padding: const EdgeInsets.only(bottom: AppSpace.sm),
      child: AppCard(
        onTap: () => context.push('/lab/dispatch'),
        child: ListTile(
          leading: const Icon(Icons.inventory_2_outlined),
          title: const Text('External Lab Tubes', style: AppText.rowTitle),
          subtitle: Text(
            'Send referral tubes out and mark them received',
            style: AppText.caption.copyWith(color: muted),
          ),
          trailing: Icon(Icons.chevron_right, color: muted),
        ),
      ),
    );
  }
}
