import 'dart:convert';
import 'dart:typed_data';

import 'package:bismi_staff/app/providers.dart';
import 'package:bismi_staff/features/connect/server_probe.dart';
import 'package:bismi_staff/features/connect/server_url.dart';
import 'package:bismi_staff/shared/api/api_client.dart';
import 'package:bismi_staff/shared/api/connection_status.dart';
import 'package:bismi_staff/shared/api/session_store.dart';
import 'package:bismi_staff/shared/models/user.dart';
import 'package:dio/dio.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:shared_preferences/shared_preferences.dart';

Map<String, Object?> userJson(String role, {int? doctorId}) => {
  'id': 1,
  'username': 'tester',
  'fullName': 'Test Person',
  'role': role,
  'roleLabel': role,
  'doctorId': doctorId,
};

class MemorySessionStore implements SessionStore {
  MemorySessionStore([this.value]);

  StoredSession? value;

  @override
  Future<StoredSession?> read() async => value;
  @override
  Future<void> write(StoredSession session) async => value = session;
  @override
  Future<void> clear() async => value = null;
}

StoredSession storedSession(String role, {int? doctorId}) => (
  token: 'stored-token',
  user: User.fromJson(userJson(role, doctorId: doctorId)),
);

/// Answers requests by path; an unknown path is a connection failure.
class FakeServer implements HttpClientAdapter {
  final Map<String, (int, Object?)> routes = {};
  final List<RequestOptions> requests = [];

  @override
  Future<ResponseBody> fetch(
    RequestOptions options,
    Stream<Uint8List>? requestStream,
    Future<void>? cancelFuture,
  ) async {
    requests.add(options);
    final route = routes[options.path];
    if (route == null) {
      throw DioException.connectionError(
        requestOptions: options,
        reason: 'refused',
      );
    }
    return ResponseBody.fromString(
      jsonEncode(route.$2),
      route.$1,
      headers: {
        Headers.contentTypeHeader: [Headers.jsonContentType],
      },
    );
  }

  @override
  void close({bool force = false}) {}
}

/// Provider overrides for a phone that already knows its server.
Future<ProviderContainer> testContainer({
  required FakeServer server,
  required MemorySessionStore store,
  String? serverUrl = 'http://10.0.0.5:3777',
  ServerProbe? probe,
}) async {
  SharedPreferences.setMockInitialValues({serverUrlKey: ?serverUrl});
  final prefs = await SharedPreferences.getInstance();
  return ProviderContainer(
    retry: (_, _) => null,
    overrides: [
      sharedPreferencesProvider.overrideWithValue(prefs),
      sessionStoreProvider.overrideWithValue(store),
      serverProbeProvider.overrideWithValue(probe ?? (_) async => false),
      apiClientProvider.overrideWith(
        (ref) => ApiClient(
          baseUrl: ref.watch(serverUrlProvider) ?? '',
          session: ref.watch(sessionHolderProvider),
          onReachable: (reachable) =>
              ref.read(connectionStatusProvider.notifier).report(reachable),
          adapter: server,
        ),
      ),
    ],
  );
}
