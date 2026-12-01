import 'package:material_ui/material_ui.dart';

const minReasonLength = 5;

/// Asks for a reason of at least [minReasonLength] characters; null on cancel.
Future<String?> askReason(
  BuildContext context, {
  required String title,
  required String hint,
  required String action,
}) => showDialog<String>(
  context: context,
  builder: (_) => _ReasonDialog(title: title, hint: hint, action: action),
);

class _ReasonDialog extends StatefulWidget {
  const _ReasonDialog({
    required this.title,
    required this.hint,
    required this.action,
  });

  final String title;
  final String hint;
  final String action;

  @override
  State<_ReasonDialog> createState() => _ReasonDialogState();
}

class _ReasonDialogState extends State<_ReasonDialog> {
  final _text = TextEditingController();

  @override
  void dispose() {
    _text.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final reason = _text.text.trim();
    return AlertDialog(
      title: Text(widget.title),
      content: TextField(
        controller: _text,
        autofocus: true,
        // The server limits a refusal to 500 bytes; Urdu takes 2 per letter.
        maxLength: 200,
        maxLines: 3,
        minLines: 1,
        decoration: InputDecoration(
          labelText: 'Reason',
          hintText: widget.hint,
          helperText: 'At least $minReasonLength characters',
        ),
        onChanged: (_) => setState(() {}),
      ),
      actions: [
        TextButton(
          onPressed: () => Navigator.pop(context),
          child: const Text('Cancel'),
        ),
        TextButton(
          onPressed: reason.length < minReasonLength
              ? null
              : () => Navigator.pop(context, reason),
          child: Text(widget.action),
        ),
      ],
    );
  }
}
