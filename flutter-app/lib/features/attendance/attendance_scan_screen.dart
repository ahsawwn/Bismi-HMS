import 'package:flutter/services.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/api/api_exception.dart';
import '../../shared/widgets/app_messages.dart';
import '../../shared/widgets/confirm.dart';
import '../auth/auth_controller.dart';
import '../connect/server_url.dart';
import 'attendance_state.dart';
import 'qr_payload.dart';
import 'qr_scanner_view.dart';
import 'scan_dialogs.dart';
import 'scan_flow.dart';
import 'scan_result_view.dart';

/// Opens the scanner from any role's screens; [action] presets what to do.
void openAttendanceScan(BuildContext context, {AttendanceAction? action}) {
  final role = GoRouterState.of(context).matchedLocation.split('/')[1];
  final query = action == null ? '' : '?action=${action.wire}';
  context.push('/$role/attendance/scan$query');
}

/// Scan the attendance QR at reception (or type its 6-digit code) to check
/// in, pause, resume, check out or close a shift.
class AttendanceScanScreen extends ConsumerStatefulWidget {
  const AttendanceScanScreen({super.key, this.preset});

  final AttendanceAction? preset;

  @override
  ConsumerState<AttendanceScanScreen> createState() =>
      _AttendanceScanScreenState();
}

class _AttendanceScanScreenState extends ConsumerState<AttendanceScanScreen> {
  ({bool ok, String message})? _result;

  /// Returns whether the camera should keep scanning.
  Future<bool> _onCode(String raw) async {
    final payload = AttendanceQrPayload.parse(raw);
    if (payload == null) {
      showMessage(
        "That isn't the Bismi attendance QR. Scan the code on the reception screen.",
      );
      return true;
    }
    final current = ref.read(serverUrlProvider);
    if (payload.pointsElsewhere(current)) {
      await _offerServerSwitch(payload.server!);
      return false;
    }
    return _submit(token: payload.token);
  }

  Future<void> _offerServerSwitch(String server) async {
    final yes = await confirm(
      context,
      title: 'Connect to this server?',
      message:
          'This QR is from $server, not the server this phone uses. '
          'Switching signs you out; sign in again, then scan.',
      action: 'Switch server',
    );
    if (!yes) {
      if (mounted) Navigator.maybePop(context);
      return;
    }
    final auth = ref.read(authProvider.notifier);
    final urls = ref.read(serverUrlProvider.notifier);
    await auth.changeServer();
    await urls.save(server);
  }

  Future<bool> _submit({String? token, String? code}) async {
    try {
      final message = await submitAttendanceProof(
        context,
        ref,
        token: token,
        code: code,
        preset: widget.preset,
      );
      if (message == null) return true; // cancelled a question: keep scanning
      HapticFeedback.mediumImpact();
      if (mounted) setState(() => _result = (ok: true, message: message));
    } catch (error) {
      HapticFeedback.heavyImpact();
      if (mounted) {
        setState(() => _result = (ok: false, message: errorText(error)));
      }
    }
    return false;
  }

  Future<void> _manualEntry() async {
    final code = await askStationCode(context);
    if (code != null) await _submit(code: code);
  }

  Future<void> _askAdmin(AttendanceAction action) async {
    try {
      if (await requestAdminOverride(context, ref, action) && mounted) {
        showMessage('Sent to the admins. You will be notified.');
        Navigator.maybePop(context);
      }
    } catch (error) {
      showFailure(error);
    }
  }

  @override
  Widget build(BuildContext context) {
    final result = _result;
    return AnnotatedRegion<SystemUiOverlayStyle>(
      value: result == null
          ? SystemUiOverlayStyle.light
          : SystemUiOverlayStyle.dark,
      child: Scaffold(
        backgroundColor: result == null ? Colors.black : null,
        body: result == null
            ? QrScannerView(onCode: _onCode, onManualEntry: _manualEntry)
            : ScanResultView(
                ok: result.ok,
                message: result.message,
                onRetry: () => setState(() => _result = null),
                onAskAdmin: _askAdmin,
              ),
      ),
    );
  }
}
