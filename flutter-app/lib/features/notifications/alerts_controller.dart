import 'dart:async';

import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../app/providers.dart';
import '../auth/auth_controller.dart';
import '../auth/auth_state.dart';
import '../connect/server_url.dart';
import 'alert_permissions.dart';
import 'listener_service.dart' show lastAcknowledgedKey;
import 'push_status.dart';
import 'staff_alerts.dart';

final scaffoldMessengerKey = GlobalKey<ScaffoldMessengerState>();

const _confirmWindow = Duration(seconds: 15);

/// Runs the listener while someone is signed in, and confirms acknowledged
/// calls. Watched once, by the app.
final alertsControllerProvider = Provider<void>((ref) {
  // Asks at launch, before sign-in.
  ref.listen(notificationRequestProvider, (_, _) {});
  final alerts = ref.watch(staffAlertsProvider);
  // Null while the session is still being restored.
  final signedIn = ref.watch(
    authProvider.select(
      (auth) => auth is AuthLoading ? null : auth is SignedIn,
    ),
  );
  ref.watch(
    authProvider.select((auth) => auth is SignedIn ? auth.user.id : null),
  );
  ref.watch(serverUrlProvider);

  if (signedIn == null) return;
  if (!signedIn) {
    unawaited(alerts.stopListening());
    return;
  }

  Future<void> confirm() async {
    final prefs = ref.read(sharedPreferencesProvider);
    await prefs.reload();
    final at = prefs.getInt(lastAcknowledgedKey);
    if (at == null) return;
    await prefs.remove(lastAcknowledgedKey);
    final age = DateTime.now().difference(
      DateTime.fromMillisecondsSinceEpoch(at),
    );
    if (age > _confirmWindow) return;
    scaffoldMessengerKey.currentState?.showSnackBar(
      const SnackBar(
        content: Text('Acknowledged'),
        duration: Duration(seconds: 2),
      ),
    );
  }

  // Lets the server wake this phone when the system has frozen the listener.
  Future<void> register([String? changed]) async {
    final client = ref.read(apiClientProvider);
    final token = changed ?? await alerts.deviceToken();
    if (token == null || !ref.mounted) return;
    final status = ref.read(pushStatusProvider.notifier);
    try {
      final response = await client.post<Object?>('/push/register', {
        'deviceToken': token,
      });
      if (ref.mounted) status.registered(response);
    } on Exception catch (error) {
      // Tried again on the next resume.
      debugPrint('push: phone not registered ($error)');
      if (ref.mounted) status.failed(error);
    }
  }

  unawaited(alerts.startListening());
  unawaited(register());
  final subscription = alerts.acknowledged.listen((_) => confirm());
  // Accepting a call may have just started the app.
  final lifecycle = AppLifecycleListener(
    onResume: () {
      unawaited(confirm());
      unawaited(register());
    },
  );
  final tokens = alerts.deviceTokenChanges.listen(register);
  unawaited(confirm());
  ref.onDispose(() {
    subscription.cancel();
    tokens.cancel();
    lifecycle.dispose();
  });
});
