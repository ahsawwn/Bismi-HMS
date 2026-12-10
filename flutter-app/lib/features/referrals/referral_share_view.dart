import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/theme/app_theme.dart';
import '../consult/consult_draft.dart';
import 'referral_api.dart';

/// After the referral is saved: the message that will go to IDC and the
/// "Share with IDC" button (off, with the reason, until Settings has a number).
class ReferralShareView extends ConsumerStatefulWidget {
  const ReferralShareView({super.key, required this.result});

  final Json result;

  @override
  ConsumerState<ReferralShareView> createState() => _ShareViewState();
}

class _ShareViewState extends ConsumerState<ReferralShareView> {
  bool _busy = false;

  Json get _share => (widget.result['share'] as Json?) ?? const {};

  Future<void> _send() async {
    setState(() => _busy = true);
    await shareWithIdc(
      ref.read(referralApiProvider),
      widget.result['labOrderId'] as int,
      _share,
    );
    if (mounted) setState(() => _busy = false);
  }

  @override
  Widget build(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
    final enabled = _share['enabled'] == true;
    final reason = _share['reason'] as String?;
    return ListView(
      padding: const EdgeInsets.all(AppSpace.lg),
      children: [
        Icon(Icons.check_circle_outline, size: 56, color: scheme.primary),
        const SizedBox(height: AppSpace.sm),
        Text(
          'Referral saved for ${widget.result['patientName']}',
          textAlign: TextAlign.center,
          style: AppText.heading,
        ),
        Text(
          'Order #${widget.result['labOrderId']} · reception collects the payment',
          textAlign: TextAlign.center,
          style: AppText.caption.copyWith(color: scheme.onSurfaceVariant),
        ),
        const SizedBox(height: AppSpace.lg),
        Card(
          child: Padding(
            padding: const EdgeInsets.all(AppSpace.md),
            child: SelectableText('${_share['message'] ?? ''}'),
          ),
        ),
        const SizedBox(height: AppSpace.lg),
        Tooltip(
          message: reason ?? '',
          triggerMode: enabled
              ? TooltipTriggerMode.manual
              : TooltipTriggerMode.tap,
          child: FilledButton.icon(
            onPressed: enabled && !_busy ? _send : null,
            icon: const Icon(Icons.share_outlined),
            label: Text('Share with ${_share['idcName'] ?? 'IDC'}'),
          ),
        ),
        if (!enabled && reason != null)
          Padding(
            padding: const EdgeInsets.only(top: AppSpace.sm),
            child: Text(
              reason,
              textAlign: TextAlign.center,
              style: AppText.caption.copyWith(color: scheme.error),
            ),
          ),
        const SizedBox(height: AppSpace.sm),
        OutlinedButton(
          onPressed: () => context.pop(),
          child: const Text('Done'),
        ),
      ],
    );
  }
}
