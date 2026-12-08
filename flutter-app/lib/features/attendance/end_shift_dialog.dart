import 'package:flutter/services.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/api/api_exception.dart';
import '../../shared/widgets/app_messages.dart';
import 'attendance_api.dart';

const otpLength = 6;

Future<void> showEndShiftDialog(BuildContext context) =>
    showDialog<void>(context: context, builder: (_) => const _EndShiftDialog());

class _EndShiftDialog extends ConsumerStatefulWidget {
  const _EndShiftDialog();

  @override
  ConsumerState<_EndShiftDialog> createState() => _EndShiftDialogState();
}

class _EndShiftDialogState extends ConsumerState<_EndShiftDialog> {
  final _code = TextEditingController();
  String? _error;
  bool _busy = false;

  @override
  void dispose() {
    _code.dispose();
    super.dispose();
  }

  Future<void> _submit() async {
    setState(() {
      _busy = true;
      _error = null;
    });
    try {
      await ref.read(attendanceApiProvider).checkOut(_code.text);
      if (!mounted) return;
      ref.invalidate(myAttendanceProvider);
      ref.invalidate(myAttendanceStateProvider);
      Navigator.pop(context);
      showMessage('Shift ended. You are checked out.');
    } catch (error) {
      if (!mounted) return;
      setState(() {
        _busy = false;
        _error = switch (error) {
          ApiException(code: 'NOT_CHECKED_IN') =>
            "You haven't checked in today",
          _ => errorText(error),
        };
      });
    }
  }

  @override
  Widget build(BuildContext context) => AlertDialog(
    title: const Text('End shift'),
    content: TextField(
      controller: _code,
      autofocus: true,
      maxLength: otpLength,
      keyboardType: TextInputType.number,
      inputFormatters: [FilteringTextInputFormatter.digitsOnly],
      decoration: InputDecoration(
        labelText: 'Code from reception',
        errorText: _error,
        errorMaxLines: 3,
      ),
      onChanged: (_) => setState(() => _error = null),
    ),
    actions: [
      TextButton(
        onPressed: () => Navigator.pop(context),
        child: const Text('Cancel'),
      ),
      TextButton(
        onPressed: _busy || _code.text.length != otpLength ? null : _submit,
        child: const Text('End shift'),
      ),
    ],
  );
}
