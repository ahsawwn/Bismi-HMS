import 'dart:async';

import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

/// Re-reads the provider every [interval] while the app is on screen, and once
/// when it comes back. The process outlives the UI (the call listener keeps it
/// alive), so a plain timer would poll all night.
void pollWhileVisible(Ref ref, Duration interval) {
  final timer = Timer(interval, ref.invalidateSelf);
  void stop() => timer.cancel();
  final lifecycle = AppLifecycleListener(
    onHide: stop,
    onShow: ref.invalidateSelf,
  );
  ref.onDispose(() {
    stop();
    lifecycle.dispose();
  });
}
