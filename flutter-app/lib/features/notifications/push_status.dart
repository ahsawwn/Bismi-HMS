import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../shared/api/api_exception.dart';

/// Whether the server can wake this phone. Phones that freeze background apps
/// (Infinix/Tecno XOS) only ring a locked or backgrounded call through push.
enum PushStatus {
  /// Not registered yet, push is off in this APK, or the server was offline.
  unknown,
  registered,

  /// The server is older than push wake (`/push/register` is a 404).
  serverTooOld,

  /// The server has no `fcm-key.json`.
  serverKeyMissing,
}

class PushStatusNotifier extends Notifier<PushStatus> {
  @override
  PushStatus build() => PushStatus.unknown;

  /// [response] is the body of `POST /push/register`.
  void registered(Object? response) {
    final enabled = response is Map ? response['pushEnabled'] : null;
    state = enabled == false
        ? PushStatus.serverKeyMissing
        : PushStatus.registered;
  }

  void failed(Object error) {
    // A network blip says nothing about the server; it is retried on resume.
    if (error is ApiException && error.status == 404) {
      state = PushStatus.serverTooOld;
    }
  }
}

final pushStatusProvider = NotifierProvider<PushStatusNotifier, PushStatus>(
  PushStatusNotifier.new,
);
