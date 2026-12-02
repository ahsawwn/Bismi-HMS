import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/widgets/app_messages.dart';
import 'call_context.dart';
import 'call_staff_api.dart';
import 'recent_calls_list.dart';

const _maxMessage = 200;
const _groups = [
  RoleTarget.reception(),
  RoleTarget.lab(),
  RoleTarget.emergency(),
];

Future<void> showCallSheet(BuildContext context, CallContext callContext) =>
    showModalBottomSheet<void>(
      context: context,
      isScrollControlled: true,
      useSafeArea: true,
      showDragHandle: true,
      builder: (_) => _CallSheet(callContext),
    );

class _CallSheet extends ConsumerStatefulWidget {
  const _CallSheet(this.callContext);

  final CallContext callContext;

  @override
  ConsumerState<_CallSheet> createState() => _CallSheetState();
}

class _CallSheetState extends ConsumerState<_CallSheet> {
  late final _message = TextEditingController(text: widget.callContext.message);
  late CallTarget? _target = switch (widget.callContext.userId) {
    final id? => PersonTarget(id, ''),
    null => const RoleTarget.reception(),
  };
  bool _sending = false;

  @override
  void dispose() {
    _message.dispose();
    super.dispose();
  }

  Future<void> _send() async {
    final target = _target;
    final message = _message.text.trim();
    if (target == null || message.isEmpty) {
      return showMessage(
        target == null ? 'Choose who to call.' : 'Type a message.',
      );
    }
    setState(() => _sending = true);
    final sent = await sendCall(ref, (
      target: target,
      message: message,
      visitId: widget.callContext.visitId,
    ));
    if (!mounted) return;
    sent ? Navigator.pop(context) : setState(() => _sending = false);
  }

  @override
  Widget build(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
    final people = ref.watch(callPeopleProvider).value ?? const [];
    final target = _target;
    final person = target is PersonTarget && people.contains(target)
        ? target
        : null;
    final urgent = target?.urgent ?? false;
    return Padding(
      padding: EdgeInsets.fromLTRB(
        16,
        0,
        16,
        16 + MediaQuery.viewInsetsOf(context).bottom,
      ),
      child: SingleChildScrollView(
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          spacing: 12,
          children: [
            Text('Call staff', style: Theme.of(context).textTheme.titleMedium),
            Text(
              widget.callContext.label,
              style: TextStyle(color: scheme.onSurfaceVariant),
            ),
            Wrap(
              spacing: 8,
              children: [
                for (final group in _groups)
                  ChoiceChip(
                    label: Text(group.label),
                    avatar: group.urgent
                        ? const Icon(Icons.emergency_outlined)
                        : null,
                    selected: target == group,
                    onSelected: (_) => setState(() => _target = group),
                  ),
              ],
            ),
            DropdownButtonFormField<PersonTarget>(
              initialValue: person,
              isExpanded: true,
              decoration: const InputDecoration(
                labelText: 'Or a specific person',
              ),
              items: [
                for (final option in people)
                  DropdownMenuItem(value: option, child: Text(option.label)),
              ],
              onChanged: (value) => setState(() => _target = value),
            ),
            if (urgent)
              Text(
                'Rings every staff phone full screen. Use for emergencies only.',
                style: TextStyle(color: scheme.error),
              ),
            TextField(
              controller: _message,
              maxLength: _maxMessage,
              minLines: 1,
              maxLines: 3,
              decoration: const InputDecoration(labelText: 'Message'),
            ),
            FilledButton.icon(
              style: urgent
                  ? FilledButton.styleFrom(backgroundColor: scheme.error)
                  : null,
              onPressed: _sending ? null : _send,
              icon: const Icon(Icons.campaign_outlined),
              label: Text(urgent ? 'Send emergency call' : 'Send'),
            ),
            const RecentCallsList(),
          ],
        ),
      ),
    );
  }
}
