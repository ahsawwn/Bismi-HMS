import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:shared_preferences/shared_preferences.dart';

import '../features/connect/server_url.dart';
import '../shared/api/api_client.dart';
import '../shared/api/connection_status.dart';
import '../shared/api/session_holder.dart';
import '../shared/api/session_store.dart';

/// Overridden in `main()` once the preferences are loaded.
final sharedPreferencesProvider = Provider<SharedPreferences>(
  (ref) => throw UnimplementedError('sharedPreferencesProvider not overridden'),
);

final sessionStoreProvider = Provider<SessionStore>(
  (ref) => SecureSessionStore(),
);

final sessionHolderProvider = Provider<SessionHolder>((ref) {
  final holder = SessionHolder();
  ref.onDispose(holder.dispose);
  return holder;
});

/// Rebuilt whenever the server address changes.
final apiClientProvider = Provider<ApiClient>((ref) {
  final client = ApiClient(
    baseUrl: ref.watch(serverUrlProvider) ?? '',
    session: ref.watch(sessionHolderProvider),
    onReachable: (reachable) =>
        ref.read(connectionStatusProvider.notifier).report(reachable),
  );
  ref.onDispose(client.close);
  return client;
});
