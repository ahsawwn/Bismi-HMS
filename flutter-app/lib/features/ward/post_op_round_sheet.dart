import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/widgets/app_messages.dart';
import '../../shared/widgets/sticky_action_bar.dart';
import '../consult/consult_draft.dart';
import 'surgery_api.dart';

/// One post-op round: vitals, wound status, drain/urine output and notes.
/// At least one observation; the server re-checks every range.
Future<bool?> showPostOpRoundSheet(BuildContext context, int surgeryId) =>
    showModalBottomSheet<bool>(
      context: context,
      isScrollControlled: true,
      useSafeArea: true,
      builder: (_) => FractionallySizedBox(
        heightFactor: 1,
        child: PostOpRoundSheet(surgeryId: surgeryId),
      ),
    );

class PostOpRoundSheet extends ConsumerStatefulWidget {
  const PostOpRoundSheet({super.key, required this.surgeryId});

  final int surgeryId;

  @override
  ConsumerState<PostOpRoundSheet> createState() => _PostOpRoundSheetState();
}

class _PostOpRoundSheetState extends ConsumerState<PostOpRoundSheet> {
  final _temp = TextEditingController();
  final _bp = TextEditingController();
  final _pulse = TextEditingController();
  final _spo2 = TextEditingController();
  final _pain = TextEditingController();
  final _drain = TextEditingController();
  final _urine = TextEditingController();
  final _painMgmt = TextEditingController();
  final _notes = TextEditingController();
  String? _wound;
  bool _saving = false;
  String? _error;

  List<TextEditingController> get _all => [
    _temp,
    _bp,
    _pulse,
    _spo2,
    _pain,
    _drain,
    _urine,
    _painMgmt,
    _notes,
  ];

  @override
  void dispose() {
    for (final c in _all) {
      c.dispose();
    }
    super.dispose();
  }

  Json? _input() {
    final bp = blankToNull(_bp.text);
    if (bp != null && !RegExp(r'^\d{2,3}/\d{2,3}$').hasMatch(bp)) {
      setState(() => _error = 'Blood pressure looks like 120/80');
      return null;
    }
    final pain = int.tryParse(_pain.text.trim());
    if (pain != null && (pain < 0 || pain > 10)) {
      setState(() => _error = 'Pain score is 0 to 10');
      return null;
    }
    final input = {
      'vitals': {
        'temp': double.tryParse(_temp.text.trim()),
        'bp': bp,
        'pulse': int.tryParse(_pulse.text.trim()),
        'spo2': int.tryParse(_spo2.text.trim()),
        'painScore': pain,
      },
      'woundStatus': _wound,
      'drainOutputMl': int.tryParse(_drain.text.trim()),
      'urineOutputMl': int.tryParse(_urine.text.trim()),
      'painManagement': blankToNull(_painMgmt.text),
      'notes': blankToNull(_notes.text),
    };
    final any =
        (input['vitals']! as Json).values.any((v) => v != null) ||
        input.entries.any((e) => e.key != 'vitals' && e.value != null);
    if (!any) {
      setState(() => _error = 'Record at least one observation');
      return null;
    }
    return input;
  }

  Future<void> _save() async {
    final input = _input();
    if (input == null) return;
    setState(() {
      _saving = true;
      _error = null;
    });
    try {
      await ref.read(surgeryApiProvider).addRound(widget.surgeryId, input);
      showMessage('Post-op round saved');
      if (mounted) Navigator.of(context).pop(true);
    } catch (error) {
      showFailure(error);
      if (mounted) setState(() => _saving = false);
    }
  }

  Widget _field(TextEditingController c, String label, {TextInputType? type}) =>
      SizedBox(
        width: 150,
        child: TextField(
          controller: c,
          keyboardType: type ?? TextInputType.number,
          decoration: InputDecoration(labelText: label),
        ),
      );

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    return Padding(
      padding: EdgeInsets.only(bottom: MediaQuery.viewInsetsOf(context).bottom),
      child: Column(
        children: [
          ListTile(
            title: Text('Post-op round', style: theme.textTheme.titleLarge),
            trailing: IconButton(
              tooltip: 'Close',
              onPressed: _saving ? null : () => Navigator.of(context).pop(),
              icon: const Icon(Icons.close),
            ),
          ),
          Expanded(
            child: ListView(
              padding: const EdgeInsets.fromLTRB(16, 0, 16, 80),
              children: [
                Text('Vitals', style: theme.textTheme.titleSmall),
                Wrap(
                  spacing: 12,
                  runSpacing: 4,
                  children: [
                    _field(
                      _temp,
                      'Temp °C',
                      type: const TextInputType.numberWithOptions(
                        decimal: true,
                      ),
                    ),
                    _field(_bp, 'BP (120/80)', type: TextInputType.datetime),
                    _field(_pulse, 'Pulse /min'),
                    _field(_spo2, 'SpO₂ %'),
                    _field(_pain, 'Pain 0–10'),
                  ],
                ),
                const SizedBox(height: 16),
                DropdownButtonFormField<String?>(
                  initialValue: _wound,
                  decoration: const InputDecoration(labelText: 'Wound'),
                  items: [
                    const DropdownMenuItem(
                      value: null,
                      child: Text('Not checked'),
                    ),
                    for (final e in woundStatuses.entries)
                      DropdownMenuItem(value: e.key, child: Text(e.value)),
                  ],
                  onChanged: (value) => setState(() => _wound = value),
                ),
                Wrap(
                  spacing: 12,
                  children: [
                    _field(_drain, 'Drain output ml'),
                    _field(_urine, 'Urine output ml'),
                  ],
                ),
                TextField(
                  controller: _painMgmt,
                  maxLength: 500,
                  decoration: const InputDecoration(
                    labelText: 'Pain management',
                  ),
                ),
                TextField(
                  controller: _notes,
                  maxLines: 3,
                  maxLength: 2000,
                  decoration: const InputDecoration(labelText: 'Notes'),
                ),
                if (_error != null)
                  Text(
                    _error!,
                    style: TextStyle(
                      color: theme.colorScheme.error,
                      fontSize: 12,
                    ),
                  ),
              ],
            ),
          ),
          StickyActionBar(
            child: FilledButton.icon(
              onPressed: _saving ? null : _save,
              icon: const Icon(Icons.save_outlined),
              label: const Text('Save round'),
            ),
          ),
        ],
      ),
    );
  }
}
