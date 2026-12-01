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

/// [saving] is true only for work that has been kept on the phone.
void showFailure(Object error, {bool saving = false}) {
  switch (error) {
    // The router already sends an expired session to the login screen.
    case ApiException(isSessionExpired: true):
      return;
    case NetworkException() when saving:
      showMessage('Offline — saved locally');
    case ApiException(:final code, :final status, :final message):
      showMessage(
        message,
        action: SnackBarAction(
          label: 'Copy details',
          onPressed: () => Clipboard.setData(
            ClipboardData(text: '$code (HTTP ${status ?? '-'}): $message'),
          ),
        ),
      );
    default:
      showMessage(errorText(error));
  }
}
