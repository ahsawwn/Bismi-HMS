import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/models/visit_token.dart';
import '../../shared/time.dart';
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
    final wait = inConsult
        ? 'In consultation'
        : 'Waiting ${waitText(token.createdAt).toLowerCase()}';
    void open() => context.push('/doctor/visit/${token.visitId}');
    return Card(
      color: inConsult ? scheme.secondaryContainer : null,
      child: Column(
        children: [
          ListTile(
            leading: TokenBadge(token.tokenLabel),
            title: Text(token.patientName),
            subtitle: Text([if (facts.isNotEmpty) facts, wait].join(' · ')),
            trailing: inConsult ? null : const Icon(Icons.chevron_right),
            onTap: open,
          ),
          if (inConsult)
            Padding(
              padding: const EdgeInsets.fromLTRB(12, 0, 12, 12),
              child: Row(
                spacing: 8,
                children: [
                  Expanded(
                    child: FilledButton(
                      onPressed: open,
                      child: Text('Resume · ${token.tokenLabel}'),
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
