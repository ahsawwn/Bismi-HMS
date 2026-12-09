import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../../shared/theme/app_theme.dart';
import '../../../shared/widgets/app_messages.dart';
import '../../consult/consult_draft.dart';
import 'lab_blood_api.dart';

/// Tick verified (when required), still cross-matched units and issue them.
/// The Blood Issue Slip prints from the desktop (phones never print).
Future<void> showIssueUnitsSheet(
  BuildContext context,
  Json request,
  List<Json> issuable,
) => showModalBottomSheet<void>(
  context: context,
  isScrollControlled: true,
  useSafeArea: true,
  builder: (_) => _IssueSheet(request: request, rows: issuable),
);

class _IssueSheet extends ConsumerStatefulWidget {
  const _IssueSheet({required this.request, required this.rows});

  final Json request;
  final List<Json> rows;

  @override
  ConsumerState<_IssueSheet> createState() => _IssueSheetState();
}

class _IssueSheetState extends ConsumerState<_IssueSheet> {
  late final _picked = {for (final r in widget.rows) r['bloodUnitId'] as int};
  bool _saving = false;

  Future<void> _issue() async {
    setState(() => _saving = true);
    final id = widget.request['id'] as int;
    try {
      await ref.read(labBloodApiProvider).issue(id, _picked.toList());
      refreshBlood(ref, id);
      showMessage(
        '${_picked.length} unit(s) issued. Print the issue slip at the desk.',
      );
      if (mounted) Navigator.of(context).pop();
    } catch (error) {
      showFailure(error);
      if (mounted) setState(() => _saving = false);
    }
  }

  @override
  Widget build(BuildContext context) {
    return Padding(
      padding: const EdgeInsets.fromLTRB(16, 0, 16, 16),
      child: Column(
        mainAxisSize: MainAxisSize.min,
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          const Text('Issue units', style: AppText.title),
          const Text(
            'Administer within 4 hours of issue. Do not refrigerate after issue.',
          ),
          for (final row in widget.rows)
            CheckboxListTile(
              contentPadding: EdgeInsets.zero,
              value: _picked.contains(row['bloodUnitId']),
              title: Text('Bag ${row['bagNumber']}'),
              subtitle: Text(
                '${row['unitBloodGroup']} ${componentLabel(row['component'])}'
                ' · exp ${row['expiryOn']}',
              ),
              onChanged: (on) => setState(
                () => on == true
                    ? _picked.add(row['bloodUnitId'] as int)
                    : _picked.remove(row['bloodUnitId']),
              ),
            ),
          const SizedBox(height: AppSpace.md),
          FilledButton(
            onPressed: _saving || _picked.isEmpty ? null : _issue,
            child: Text(_saving ? 'Issuing…' : 'Issue ${_picked.length}'),
          ),
        ],
      ),
    );
  }
}
