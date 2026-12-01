import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';
import 'package:shared_preferences/shared_preferences.dart';

import 'app/app.dart';
import 'app/providers.dart';
import 'features/notifications/staff_alerts.dart';

Future<void> main() async {
  WidgetsFlutterBinding.ensureInitialized();
  await AndroidStaffAlerts.setUp();
  final prefs = await SharedPreferences.getInstance();
  runApp(
    ProviderScope(
      // Screens poll and offer Retry themselves.
      retry: (_, _) => null,
      overrides: [sharedPreferencesProvider.overrideWithValue(prefs)],
      child: const BismiStaffApp(),
    ),
  );
}
