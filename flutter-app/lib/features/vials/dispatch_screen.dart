import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/api/api_exception.dart';
import '../../shared/theme/app_theme.dart';
import '../../shared/widgets/app_card.dart';
import '../../shared/widgets/app_messages.dart';
import '../../shared/widgets/confirm.dart';
import '../../shared/widgets/sticky_action_bar.dart';
import '../consult/consult_draft.dart';
import 'vial_api.dart';

/// Lab: send collected referral tubes to the external lab and mark them
/// received. The bill is recorded at the reception desk; no money here.
class DispatchScreen extends ConsumerStatefulWidget {
  const DispatchScreen({super.key});

  @override
  ConsumerState<DispatchScreen> createState() => _DispatchScreenState();
}

class _DispatchScreenState extends ConsumerState<DispatchScreen> {
  final _picked = <int>{};
  bool _busy = false;

  Future<void> _run(Future<Object?> Function() action, String done) async {
    setState(() => _busy = true);
    try {
      await action();
      _picked.clear();
      ref.invalidate(awaitingVialsProvider);
      ref.invalidate(dispatchesProvider);
      showMessage(done);
    } catch (error) {
      showFailure(error);
    } finally {
      if (mounted) setState(() => _busy = false);
    }
  }

  Future<void> _refresh() async {
    ref.invalidate(awaitingVialsProvider);
    ref.invalidate(dispatchesProvider);
    await ref.read(dispatchesProvider.future);
  }

  @override
  Widget build(BuildContext context) {
    final api = ref.read(vialApiProvider);
    final awaiting = ref.watch(awaitingVialsProvider);
    final dispatches = ref.watch(dispatchesProvider);
    final muted = Theme.of(context).colorScheme.onSurfaceVariant;
    return Scaffold(
      appBar: AppBar(title: const Text('External lab')),
      body: Column(
        children: [
          Expanded(
            child: RefreshIndicator(
              onRefresh: _refresh,
              child: ListView(
                padding: const EdgeInsets.all(AppSpace.md),
                children: [
                  const SectionHeader('Waiting to go'),
                  ...awaiting.when(
                    data: (tubes) => tubes.isEmpty
                        ? [Text('Nothing waiting.', style: AppText.caption.copyWith(color: muted))]
                        : [for (final tube in tubes) _tube(tube)],
                    error: (error, _) => [Text(errorText(error))],
                    loading: () => [const LinearProgressIndicator()],
                  ),
                  const SizedBox(height: AppSpace.lg),
                  const SectionHeader('Dispatches'),
                  ...dispatches.when(
                    data: (rows) => rows.isEmpty
                        ? [Text('No dispatches yet.', style: AppText.caption.copyWith(color: muted))]
                        : [for (final row in rows) _dispatch(row, api)],
                    error: (error, _) => [Text(errorText(error))],
                    loading: () => [const LinearProgressIndicator()],
                  ),
                ],
              ),
            ),
          ),
          if (_picked.isNotEmpty)
            StickyActionBar(
              child: FilledButton.icon(
                onPressed: _busy
                    ? null
                    : () => _run(
                        () => api.send(_picked.toList(), null),
                        'Dispatch recorded',
                      ),
                icon: const Icon(Icons.local_shipping_outlined),
                label: Text('Send ${_picked.length} tube${_picked.length == 1 ? '' : 's'}'),
              ),
            ),
        ],
      ),
    );
  }

  Widget _tube(Json tube) {
    final id = tube['id'] as int;
    final tests = (tube['testNames'] as List).join(', ');
    return CheckboxListTile(
      value: _picked.contains(id),
      onChanged: (on) => setState(() => on == true ? _picked.add(id) : _picked.remove(id)),
      title: Text('${tube['barcode']} · ${tube['vialTypeName']}', style: AppText.rowTitle),
      subtitle: Text('$tests\nVisit #${tube['visitId']} · drawn ${vialStamp(tube['collectedAt'])}'),
      isThreeLine: true,
      contentPadding: EdgeInsets.zero,
    );
  }

  Widget _dispatch(Json row, VialApi api) {
    final id = row['id'] as int;
    final open = row['status'] == 'dispatched';
    final vials = (row['vials'] as List).cast<Json>();
    return Padding(
      padding: const EdgeInsets.only(bottom: AppSpace.sm),
      child: AppCard(
        child: Padding(
          padding: const EdgeInsets.all(AppSpace.md),
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            spacing: AppSpace.xs,
            children: [
              Text('#$id · ${row['labName']} · ${_status(row['status'])}', style: AppText.rowTitle),
              Text(vialStamp(row['dispatchedAt']), style: AppText.caption),
              for (final vial in vials)
                Text('${vial['barcode']} · ${vial['patientName'] ?? 'Visit #${vial['visitId']}'} · '
                    '${(vial['testNames'] as List).join(', ')}', style: AppText.caption),
              if (open)
                Row(
                  spacing: AppSpace.sm,
                  children: [
                    OutlinedButton(
                      onPressed: _busy ? null : () => _run(() => api.received(id), 'Marked received'),
                      child: const Text('Mark received'),
                    ),
                    if (row['paid'] != true)
                      TextButton(
                        onPressed: _busy ? null : () => _cancel(api, id),
                        child: const Text('Cancel'),
                      ),
                  ],
                ),
            ],
          ),
        ),
      ),
    );
  }

  Future<void> _cancel(VialApi api, int id) async {
    final yes = await confirm(context, title: 'Cancel dispatch #$id?',
        message: 'Its tubes go back to "Waiting to go".', action: 'Cancel dispatch', destructive: true);
    if (yes) await _run(() => api.cancel(id), 'Dispatch cancelled');
  }

  String _status(Object? status) => switch (status) {
    'received' => 'Received',
    'cancelled' => 'Cancelled',
    _ => 'On the way',
  };
}
