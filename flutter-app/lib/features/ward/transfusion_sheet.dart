import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/widgets/app_messages.dart';
import '../../shared/widgets/sticky_action_bar.dart';
import '../consult/consult_draft.dart';
import 'blood_api.dart';

/// Pre-vitals to start (`crossMatchId`), or post-vitals and any reaction to
/// end (`transfusionId`). At least one reading either way.
Future<bool?> showTransfusionSheet(
  BuildContext context, {
  required String title,
  int? crossMatchId,
  int? transfusionId,
}) => showModalBottomSheet<bool>(
  context: context,
  isScrollControlled: true,
  useSafeArea: true,
  builder: (_) => FractionallySizedBox(
    heightFactor: 1,
    child: TransfusionSheet(
      title: title,
      crossMatchId: crossMatchId,
      transfusionId: transfusionId,
    ),
  ),
);

class TransfusionSheet extends ConsumerStatefulWidget {
  const TransfusionSheet({
    super.key,
    required this.title,
    this.crossMatchId,
    this.transfusionId,
  });

  final String title;
  final int? crossMatchId;
  final int? transfusionId;

  @override
  ConsumerState<TransfusionSheet> createState() => _TransfusionSheetState();
}

class _TransfusionSheetState extends ConsumerState<TransfusionSheet> {
  final _temp = TextEditingController();
  final _bp = TextEditingController();
  final _pulse = TextEditingController();
  final _spo2 = TextEditingController();
  final _details = TextEditingController();
  String? _reaction;
  bool _saving = false;
  String? _error;

  bool get _ending => widget.transfusionId != null;

  @override
  void dispose() {
    for (final c in [_temp, _bp, _pulse, _spo2, _details]) {
      c.dispose();
    }
    super.dispose();
  }

  Json? _vitals() {
    final temp = double.tryParse(_temp.text.trim());
    final pulse = int.tryParse(_pulse.text.trim());
    final spo2 = int.tryParse(_spo2.text.trim());
    final bp = blankToNull(_bp.text);
    if (bp != null && !RegExp(r'^\d{2,3}/\d{2,3}$').hasMatch(bp)) {
      setState(() => _error = 'Blood pressure looks like 120/80');
      return null;
    }
    if (temp == null && pulse == null && spo2 == null && bp == null) {
      setState(() => _error = 'Enter at least one vital sign');
      return null;
    }
    return {'temp': temp, 'bp': bp, 'pulse': pulse, 'spo2': spo2};
  }

  Future<void> _save() async {
    final vitals = _vitals();
    if (vitals == null) return;
    if (_reaction != null && blankToNull(_details.text) == null) {
      return setState(() => _error = 'Describe the reaction');
    }
    setState(() {
      _saving = true;
      _error = null;
    });
    try {
      final api = ref.read(bloodApiProvider);
      if (_ending) {
        await api.end(widget.transfusionId!, {
          'postVitals': vitals,
          'reaction': _reaction,
          'reactionDetails': blankToNull(_details.text),
        });
        showMessage(
          _reaction == null
              ? 'Transfusion ended'
              : 'Reaction recorded — the doctor is being called',
        );
      } else {
        await api.start(widget.crossMatchId!, vitals);
        showMessage('Transfusion started');
      }
      if (mounted) Navigator.of(context).pop(true);
    } catch (error) {
      showFailure(error);
      if (mounted) setState(() => _saving = false);
    }
  }

  Widget _field(
    TextEditingController c,
    String label, {
    bool decimal = false,
    TextInputType? type,
  }) => SizedBox(
    width: 150,
    child: TextField(
      controller: c,
      keyboardType: type ?? TextInputType.numberWithOptions(decimal: decimal),
      decoration: InputDecoration(labelText: label),
    ),
  );

  @override
  Widget build(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
    return Padding(
      padding: EdgeInsets.only(bottom: MediaQuery.viewInsetsOf(context).bottom),
      child: Column(
        children: [
          ListTile(
            title: Text(
              widget.title,
              style: Theme.of(context).textTheme.titleLarge,
            ),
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
                Text(
                  _ending
                      ? 'Post-transfusion vitals'
                      : 'Pre-transfusion vitals',
                  style: Theme.of(context).textTheme.titleSmall,
                ),
                Wrap(
                  spacing: 12,
                  runSpacing: 4,
                  children: [
                    _field(_temp, 'Temp °C', decimal: true),
                    _field(_bp, 'BP (120/80)', type: TextInputType.datetime),
                    _field(_pulse, 'Pulse /min'),
                    _field(_spo2, 'SpO₂ %'),
                  ],
                ),
                if (_ending) ...[
                  const SizedBox(height: 16),
                  DropdownButtonFormField<String?>(
                    initialValue: _reaction,
                    decoration: const InputDecoration(labelText: 'Reaction'),
                    items: [
                      const DropdownMenuItem(
                        value: null,
                        child: Text('No reaction'),
                      ),
                      for (final e in reactionLabels.entries)
                        DropdownMenuItem(value: e.key, child: Text(e.value)),
                    ],
                    onChanged: (value) => setState(() => _reaction = value),
                  ),
                  if (_reaction != null)
                    TextField(
                      controller: _details,
                      maxLines: 3,
                      maxLength: 1000,
                      decoration: const InputDecoration(
                        labelText: 'What happened and what was done',
                      ),
                    ),
                ],
                if (_error != null)
                  Text(
                    _error!,
                    style: TextStyle(color: scheme.error, fontSize: 12),
                  ),
              ],
            ),
          ),
          StickyActionBar(
            child: FilledButton.icon(
              onPressed: _saving ? null : _save,
              icon: Icon(
                _ending ? Icons.stop_circle_outlined : Icons.play_arrow,
              ),
              label: Text(_ending ? 'End transfusion' : 'Start transfusion'),
            ),
          ),
        ],
      ),
    );
  }
}
