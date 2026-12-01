import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../features/shared/event_stream.dart';
import '../shared/theme/app_theme.dart';
import 'router.dart';

const hospitalName = 'Bismi Complex Hospital';

class BismiStaffApp extends ConsumerWidget {
  const BismiStaffApp({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    // Keeps /api/events open while someone is signed in.
    ref.watch(eventStreamProvider);
    return MaterialApp.router(
      title: hospitalName,
      debugShowCheckedModeBanner: false,
      theme: buildTheme(AppColors.light),
      darkTheme: buildTheme(AppColors.dark),
      themeMode: ThemeMode.system,
      routerConfig: ref.watch(routerProvider),
    );
  }
}
