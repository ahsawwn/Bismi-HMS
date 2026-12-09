import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../../shared/theme/app_theme.dart';
import '../../../shared/widgets/app_messages.dart';
import '../../consult/consult_draft.dart';
import 'lab_blood_api.dart';
import 'match_candidates.dart';

/// Pick available units for a request; the server checks every unit again
/// on save. Without a recorded patient group the tested group goes first.
Future<void> showMatchUnitsSheet(
  BuildContext context,
  Json request,
  int remaining,
) => showModalBottomSheet<void>(
  context: context,
  isScrollControlled: true,
  useSafeArea: true,
  builder: (_) => FractionallySizedBox(
    heightFactor: 0.9,
    child: _MatchSheet(request: request, remaining: remaining),
  ),
);

class _MatchSheet extends ConsumerStatefulWidget {
  const _MatchSheet({required this.request, required this.remaining});

  final Json request;
  final int remaining;

  @override
  ConsumerState<_MatchSheet> createState() => _MatchSheetState();
}

class _MatchSheetState extends ConsumerState<_MatchSheet> {
  late final String? _recorded = blankToNull(
    widget.request['patientBloodGroup'],
  );
  String? _tested;
  String _method = 'immediate_spin';
  final _picked = <int>{};
  Future<Json>? _candidates;
  bool _saving = false;

  int get _id => widget.request['id'] as int;
  String? get _group => _recorded ?? _tested;

  @override
  void initState() {
    super.initState();
    if (_recorded != null) _load();
  }

  void _load() => setState(() {
    _picked.clear();
    _candidates = ref.read(labBloodApiProvider).candidates(_id, _tested);
  });

  Future<void> _save() async {
    setState(() => _saving = true);
    try {
      await ref
          .read(labBloodApiProvider)
          .match(
            _id,
            [
              for (final unitId in _picked)
                {'unitId': unitId, 'result': 'compatible'},
            ],
            _method,
            _recorded == null ? _tested : null,
          );
      refreshBlood(ref, _id);
      showMessage('${_picked.length} unit(s) cross-matched');
      if (mounted) Navigator.of(context).pop();
    } catch (error) {
      showFailure(error);
      if (mounted) setState(() => _saving = false);
    }
  }

  @override
  Widget build(BuildContext context) {
    return Column(
      children: [
        Padding(
          padding: const EdgeInsets.fromLTRB(16, 0, 16, 8),
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.stretch,
            spacing: AppSpace.md,
            children: [
              Text(
                'Match units · up to ${widget.remaining}',
                style: AppText.title,
              ),
              if (_recorded != null)
                Text('Patient blood group: $_recorded', style: AppText.subtitle)
              else
                DropdownButtonFormField<String>(
                  initialValue: _tested,
                  decoration: const InputDecoration(
                    labelText: 'Patient group (from the grouping test)',
                  ),
                  items: [
                    for (final g in bloodGroups)
                      DropdownMenuItem(value: g, child: Text(g)),
                  ],
                  onChanged: (g) {
                    _tested = g;
                    _load();
                  },
                ),
              DropdownButtonFormField<String>(
                initialValue: _method,
                decoration: const InputDecoration(labelText: 'Method'),
                items: [
                  for (final e in matchMethods.entries)
                    DropdownMenuItem(value: e.key, child: Text(e.value)),
                ],
                onChanged: (m) => _method = m ?? _method,
              ),
            ],
          ),
        ),
        Expanded(
          child: MatchCandidates(
            candidates: _candidates,
            picked: _picked,
            limit: widget.remaining,
            onToggle: (id, on) =>
                setState(() => on ? _picked.add(id) : _picked.remove(id)),
          ),
        ),
        SafeArea(
          child: Padding(
            padding: const EdgeInsets.all(AppSpace.md),
            child: SizedBox(
              width: double.infinity,
              child: FilledButton(
                onPressed: _saving || _picked.isEmpty || _group == null
                    ? null
                    : _save,
                child: Text(
                  _saving ? 'Saving…' : 'Cross-match ${_picked.length}',
                ),
              ),
            ),
          ),
        ),
      ],
    );
  }
}
