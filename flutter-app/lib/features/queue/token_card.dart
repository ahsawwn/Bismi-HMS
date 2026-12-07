import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/models/visit_token.dart';
import '../../shared/theme/app_theme.dart';
import '../../shared/time.dart';
import '../../shared/widgets/app_card.dart';
import '../../shared/widgets/app_messages.dart';
import '../../shared/widgets/confirm.dart';
import '../../shared/widgets/token_badge.dart';
import '../consult/consult_api.dart';
import '../consult/patient_block.dart';
import 'queue_api.dart';

/// A token of this doctor. The server sends no other doctor's tokens, so there
/// is never one here that can't be opened.
class TokenCard extends ConsumerWidget {
  const TokenCard(this.token, {super.key});

  final VisitToken token;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final inConsult = token.status == TokenStatus.inConsult;
    final scheme = Theme.of(context).colorScheme;
    final visit = ref.watch(visitProvider(token.visitId)).value;
    final facts = visit == null ? '' : ageGender(visit);
    final wait = switch ((inConsult, token.calledAt)) {
      (true, final called?) => 'Called ${_ago(called)}',
      (true, null) => 'In consultation',
      _ => 'Waiting ${waitText(token.createdAt).toLowerCase()}',
    };
    void open() => context.push('/doctor/visit/${token.visitId}');
    return AppCard(
      // The patient with the doctor stands out: tinted, with a primary edge.
      color: inConsult ? scheme.secondaryContainer : null,
      borderColor: inConsult ? scheme.primary.withValues(alpha: 0.5) : null,
      onTap: inConsult ? null : open,
      semanticLabel: '${token.tokenLabel}, ${token.patientName}',
      child: Column(
        children: [
          SizedBox(
            height: 72,
            child: Padding(
              padding: const EdgeInsets.symmetric(horizontal: AppSpace.lg),
              child: Row(
                spacing: AppSpace.md,
                children: [
                  TokenBadge(token.tokenLabel, large: true),
                  Expanded(
                    child: Column(
                      mainAxisAlignment: MainAxisAlignment.center,
                      crossAxisAlignment: CrossAxisAlignment.start,
                      spacing: 2,
                      children: [
                        Text(
                          token.patientName,
                          maxLines: 1,
                          overflow: TextOverflow.ellipsis,
                          style: AppText.rowTitle,
                        ),
                        Text(
                          [if (facts.isNotEmpty) facts, wait].join(' · '),
                          maxLines: 1,
                          overflow: TextOverflow.ellipsis,
                          style: AppText.rowSubtitle.copyWith(
                            color: scheme.onSurfaceVariant,
                          ),
                        ),
                      ],
                    ),
                  ),
                  if (!inConsult)
                    Icon(Icons.chevron_right, color: scheme.onSurfaceVariant),
                ],
              ),
            ),
          ),
          if (inConsult)
            Padding(
              padding: const EdgeInsets.fromLTRB(
                AppSpace.lg,
                0,
                AppSpace.lg,
                AppSpace.md,
              ),
              child: Row(
                spacing: AppSpace.sm,
                children: [
                  Expanded(
                    child: FilledButton(
                      onPressed: open,
                      child: const Text('Resume'),
                    ),
                  ),
                  Expanded(child: _DoneButton(token)),
                ],
              ),
            ),
        ],
      ),
    );
  }

  static String _ago(String stamp) {
    final text = waitText(stamp);
    return text == 'Just now' ? 'just now' : '$text ago';
  }
}

class _DoneButton extends ConsumerStatefulWidget {
  const _DoneButton(this.token);

  final VisitToken token;

  @override
  ConsumerState<_DoneButton> createState() => _DoneButtonState();
}

class _DoneButtonState extends ConsumerState<_DoneButton> {
  bool _busy = false;

  Future<void> _done() async {
    final label = widget.token.tokenLabel;
    final yes = await confirm(
      context,
      title: 'Mark $label done?',
      message:
          'The patient leaves your queue. Medicines, lab tests and IV orders '
          'not yet sent with "Complete Consult" stay on this phone only.',
      action: 'Mark done',
    );
    if (!yes || !mounted) return;
    setState(() => _busy = true);
    try {
      await ref.read(queueApiProvider).markDone(widget.token.id);
      showMessage('$label marked done');
      if (mounted) ref.invalidate(doctorQueueProvider);
    } catch (error) {
      showFailure(error);
    } finally {
      if (mounted) setState(() => _busy = false);
    }
  }

  @override
  Widget build(BuildContext context) => OutlinedButton(
    onPressed: _busy ? null : _done,
    child: const Text('Done'),
  );
}
