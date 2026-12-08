import 'package:flutter/services.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/widgets/compact_dialog.dart';
import 'attendance_state.dart';
import 'qr_payload.dart';

/// "Pause or check out?" after a scan while on duty; null on cancel.
Future<AttendanceAction?> pickAction(
  BuildContext context,
  List<AttendanceAction> choices,
) => showModalBottomSheet<AttendanceAction>(
  context: context,
  showDragHandle: true,
  builder: (context) => SafeArea(
    child: Padding(
      padding: const EdgeInsets.fromLTRB(20, 0, 20, 16),
      child: Column(
        mainAxisSize: MainAxisSize.min,
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          Text(
            'What do you want to do?',
            style: Theme.of(context).textTheme.titleMedium,
          ),
          const SizedBox(height: 12),
          for (final (index, choice) in choices.indexed) ...[
            if (index == 0)
              FilledButton(
                onPressed: () => Navigator.pop(context, choice),
                child: Text(choice.label),
              )
            else
              OutlinedButton(
                onPressed: () => Navigator.pop(context, choice),
                child: Text(choice.label),
              ),
            const SizedBox(height: 8),
          ],
        ],
      ),
    ),
  ),
);

/// One short text field in a [CompactDialog]; returns the trimmed text.
Future<String?> _askText(
  BuildContext context, {
  required String title,
  required String label,
  required String action,
  required bool Function(String) valid,
  bool digitsOnly = false,
  int? maxLength,
  String? helper,
}) {
  final controller = TextEditingController();
  return showDialog<String>(
    context: context,
    builder: (context) => StatefulBuilder(
      builder: (context, setState) => CompactDialog(
        title: title,
        content: TextField(
          controller: controller,
          autofocus: true,
          maxLength: maxLength,
          keyboardType: digitsOnly
              ? TextInputType.number
              : const TextInputType.numberWithOptions(decimal: true),
          inputFormatters: digitsOnly
              ? [FilteringTextInputFormatter.digitsOnly]
              : null,
          decoration: InputDecoration(
            labelText: label,
            helperText: helper,
            helperMaxLines: 3,
          ),
          onChanged: (_) => setState(() {}),
        ),
        primary: FilledButton(
          onPressed: valid(controller.text.trim())
              ? () => Navigator.pop(context, controller.text.trim())
              : null,
          child: Text(action),
        ),
      ),
    ),
  ).whenComplete(controller.dispose);
}

/// The 6-digit code under the station's QR.
Future<String?> askStationCode(BuildContext context) => _askText(
  context,
  title: 'Enter the code',
  label: '6-digit code',
  helper:
      'Shown under the QR on the reception screen. It changes every minute.',
  action: 'Continue',
  digitsOnly: true,
  maxLength: 6,
  valid: isStationCode,
);

/// Cash counted for a shift close, in paise.
Future<int?> askCash(BuildContext context) async {
  final text = await _askText(
    context,
    title: 'Close shift',
    label: 'Cash counted in the drawer (Rs)',
    action: 'Close shift',
    valid: (value) => (double.tryParse(value) ?? -1) >= 0,
  );
  final rupees = text == null ? null : double.tryParse(text);
  return rupees == null ? null : (rupees * 100).round();
}

/// Optional reason for an admin override; null on cancel, '' for none.
Future<String?> askOverrideReason(
  BuildContext context,
  AttendanceAction action,
) => _askText(
  context,
  title: 'Ask an admin: ${action.label}',
  label: 'Reason (optional)',
  helper: 'An admin approves it from their screen; you get a notification.',
  action: 'Send request',
  maxLength: 300,
  valid: (_) => true,
);
