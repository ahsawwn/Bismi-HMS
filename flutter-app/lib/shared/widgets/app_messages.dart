import 'package:flutter/services.dart';
import 'package:material_ui/material_ui.dart';

import '../../features/notifications/alerts_controller.dart';
import '../api/api_exception.dart';

/// Shown over any screen, also after the one that raised it has closed.
void showMessage(String text, {SnackBarAction? action}) =>
    scaffoldMessengerKey.currentState
      ?..hideCurrentSnackBar()
      ..showSnackBar(
        SnackBar(
          content: Text(text),
          action: action,
          persist: false,
          behavior: SnackBarBehavior.floating,
          // Clear of the buttons at the bottom of the queue and the consult.
          margin: const EdgeInsets.fromLTRB(12, 0, 12, 96),
        ),
      );

/// Mirrors package.json's version; there is no runtime build-info call yet.
const _appBuild = '0.1.1';

/// [saving] is true only for work that has been kept on the phone. [username]
/// is only needed to fill the "User:" line of a critical-capability FORBIDDEN
/// error's copy-details text; pass it when the caller knows who is signed in.
void showFailure(Object error, {bool saving = false, String? username}) {
  switch (error) {
    // The router already sends an expired session to the login screen.
    case ApiException(isSessionExpired: true):
      return;
    case NetworkException() when saving:
      showMessage('Offline — saved locally');
    case ApiException(:final code, :final status, :final message, :final data):
      showMessage(
        message,
        action: SnackBarAction(
          label: 'Copy details',
          onPressed: () => Clipboard.setData(
            ClipboardData(text: _detailsText(code, status, message, data, username)),
          ),
        ),
      );
    default:
      showMessage(errorText(error));
  }
}

String _detailsText(
  String code,
  int? status,
  String message,
  Object? data,
  String? username,
) {
  if (code == 'FORBIDDEN' && data is Map && data['critical'] == true) {
    final labels = (data['missingCapabilityLabels'] as List?)?.join(', ') ?? '?';
    return [
      'Role: ${data['roleLabel'] ?? '?'}',
      'Missing capability: $labels',
      'Time: ${DateTime.now().toIso8601String().replaceFirst('T', ' ').substring(0, 19)}',
      'User: ${username ?? '?'}',
      'Build: $_appBuild',
    ].join('\n');
  }
  return '$code (HTTP ${status ?? '-'}): $message';
}
