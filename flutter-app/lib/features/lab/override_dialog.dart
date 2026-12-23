import 'package:material_ui/material_ui.dart';

import '../../shared/widgets/compact_dialog.dart';

const minOverrideReasonLength = 10;

class OverrideResult {
  const OverrideResult(this.value, this.reason);

  final String value;
  final String reason;
}

/// Asks for a replacement value and a reason (at least
/// [minOverrideReasonLength] characters) to type over a calculated test's
/// auto-computed result. Null on cancel.
Future<OverrideResult?> askOverride(
  BuildContext context, {
  required String testName,
  required String currentValue,
}) => showDialog<OverrideResult>(
  context: context,
  builder: (_) =>
      _OverrideDialog(testName: testName, currentValue: currentValue),
);

class _OverrideDialog extends StatefulWidget {
  const _OverrideDialog({required this.testName, required this.currentValue});

  final String testName;
  final String currentValue;

  @override
  State<_OverrideDialog> createState() => _OverrideDialogState();
}

class _OverrideDialogState extends State<_OverrideDialog> {
  late final _value = TextEditingController(text: widget.currentValue);
  final _reason = TextEditingController();

  @override
  void dispose() {
    _value.dispose();
    _reason.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final reason = _reason.text.trim();
    final value = _value.text.trim();
    return CompactDialog(
      title: 'Override ${widget.testName}',
      content: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          TextField(
            controller: _value,
            autofocus: true,
            decoration: const InputDecoration(labelText: 'Value'),
            onChanged: (_) => setState(() {}),
          ),
          const SizedBox(height: 12),
          TextField(
            controller: _reason,
            maxLength: 500,
            maxLines: 3,
            minLines: 1,
            decoration: InputDecoration(
              labelText: 'Reason for override',
              hintText: 'e.g. Manual recount by senior tech',
              helperText: 'At least $minOverrideReasonLength characters',
            ),
            onChanged: (_) => setState(() {}),
          ),
        ],
      ),
      primary: FilledButton(
        onPressed: value.isEmpty || reason.length < minOverrideReasonLength
            ? null
            : () => Navigator.pop(context, OverrideResult(value, reason)),
        child: const Text('Save override'),
      ),
    );
  }
}
