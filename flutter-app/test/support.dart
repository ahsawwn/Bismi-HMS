import 'dart:convert';
import 'dart:typed_data';

import 'package:bismi_staff/features/consult/draft_store.dart';
import 'package:bismi_staff/features/notifications/staff_alerts.dart';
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

/// Permissions granted unless told otherwise; records what the app asked for.
class FakeStaffAlerts implements StaffAlerts {
  FakeStaffAlerts({
    this.notifications = true,
    this.fullScreen = true,
    this.overlay = true,
    this.battery = true,
    this.token,
  });

  final String? token;

  bool notifications;
  bool fullScreen;
  bool overlay;
  bool battery;
  final calls = <String>[];

  @override
  Future<void> startListening() async => calls.add('start');
  @override
  Future<void> stopListening() async => calls.add('stop');
  @override
  Future<bool> notificationsAllowed() async => notifications;
  @override
  Future<void> requestNotifications() async => calls.add('notifications');
  @override
  Future<bool> fullScreenAllowed() async => fullScreen;
  @override
  Future<void> requestFullScreen() async => calls.add('fullScreen');
  @override
  Future<bool> overlayAllowed() async => overlay;
  @override
  Future<void> requestOverlay() async => calls.add('overlay');
  @override
  Future<bool> batteryExempt() async => battery;
  @override
  Future<void> requestBatteryExemption() async => calls.add('battery');
  @override
  Future<void> openSettings() async => calls.add('settings');
  @override
  Future<String?> deviceToken() async => token;
  @override
  Stream<String> get deviceTokenChanges => const Stream.empty();
  @override
  Stream<void> get acknowledged => const Stream.empty();
}

/// Provider overrides for a phone that already knows its server.
Future<ProviderContainer> testContainer({
  required FakeServer server,
  required MemorySessionStore store,
  String? serverUrl = 'http://10.0.0.5:3777',
  ServerProbe? probe,
  StaffAlerts? alerts,
  DraftStore drafts = const SecureDraftStore(),
}) async {
  SharedPreferences.setMockInitialValues({serverUrlKey: ?serverUrl});
  final prefs = await SharedPreferences.getInstance();
  return ProviderContainer(
    retry: (_, _) => null,
    overrides: [
      sharedPreferencesProvider.overrideWithValue(prefs),
      sessionStoreProvider.overrideWithValue(store),
      draftStoreProvider.overrideWithValue(drafts),
      staffAlertsProvider.overrideWithValue(alerts ?? FakeStaffAlerts()),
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
