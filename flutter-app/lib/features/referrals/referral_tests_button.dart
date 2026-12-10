import 'package:go_router/go_router.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/theme/app_theme.dart';
import '../../shared/widgets/app_card.dart';

/// Lab Pending header: opens the referral (send-out to IDC) flow.
class ReferralTestsButton extends StatelessWidget {
  const ReferralTestsButton({super.key});

  @override
  Widget build(BuildContext context) {
    final muted = Theme.of(context).colorScheme.onSurfaceVariant;
    return Padding(
      padding: const EdgeInsets.only(bottom: AppSpace.sm),
      child: AppCard(
        onTap: () => context.push('/lab/referral'),
        child: ListTile(
          leading: const Icon(Icons.local_shipping_outlined),
          title: const Text('Referral Tests', style: AppText.rowTitle),
          subtitle: Text(
            'Send-out tests for IDC, shared on WhatsApp',
            style: AppText.caption.copyWith(color: muted),
          ),
          trailing: Icon(Icons.chevron_right, color: muted),
        ),
      ),
    );
  }
}
