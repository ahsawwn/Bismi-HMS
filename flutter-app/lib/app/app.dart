import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../features/chat/chat_opener.dart';
import '../features/notifications/alerts_controller.dart';
import '../features/shared/event_stream.dart';
import '../shared/theme/app_theme.dart';
import '../shared/theme/theme_text.dart';
import 'router.dart';

const hospitalName = 'Bismi Complex Hospital';

class BismiStaffApp extends ConsumerWidget {
  const BismiStaffApp({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    // Keeps /api/events open while someone is signed in.
    ref.watch(eventStreamProvider);
    // Keeps the background call listener running while someone is signed in.
    ref.watch(alertsControllerProvider);
    // A tapped chat notification opens its thread.
    ref.watch(chatOpenerProvider);
    return MaterialApp.router(
      title: hospitalName,
      scaffoldMessengerKey: scaffoldMessengerKey,
      debugShowCheckedModeBanner: false,
      theme: buildTheme(AppColors.light),
      darkTheme: buildTheme(AppColors.dark),
      themeMode: ThemeMode.system,
      routerConfig: ref.watch(routerProvider),
      // Pages without an app bar (sign-in, splash) still get status bar icons
      // that read on the background.
      builder: (context, child) => AnnotatedRegion(
        value: overlayStyle(
          Theme.of(context).brightness == Brightness.dark
              ? AppColors.dark
              : AppColors.light,
        ),
        child: child ?? const SizedBox.shrink(),
      ),
    );
  }
}
