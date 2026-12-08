import 'dart:convert';
import 'dart:typed_data';

import 'package:bismi_staff/shared/widgets/top_bar.dart';
import 'package:bismi_staff/app/app.dart';
import 'package:bismi_staff/features/notifications/event_listener.dart';
import 'package:bismi_staff/features/notifications/notification_event.dart';
import 'package:bismi_staff/features/notifications/staff_call.dart';
import 'package:bismi_staff/shared/api/api_client.dart';
import 'package:bismi_staff/shared/api/session_holder.dart';
import 'package:dio/dio.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

import 'support.dart';

/// Serves one scripted stream per connection, then rejects the session.
class FakeEvents implements HttpClientAdapter {
  final streams = <String>[];
  List<Object?> rows = [];
  final requests = <RequestOptions>[];

  @override
  Future<ResponseBody> fetch(
    RequestOptions options,
    Stream<Uint8List>? body,
    Future<void>? cancel,
  ) async {
    requests.add(options);
    if (options.path == '/notifications') return _json(200, rows);
    if (streams.isEmpty) {
      return _json(401, {'code': 'SESSION_EXPIRED', 'message': 'expired'});
    }
    return ResponseBody.fromString(streams.removeAt(0), 200);
  }

  ResponseBody _json(int status, Object? value) => ResponseBody.fromString(
    jsonEncode(value),
    status,
    headers: {
      Headers.contentTypeHeader: [Headers.jsonContentType],
    },
  );

  @override
  void close({bool force = false}) {}
}

const ready = 'event: ready\ndata: {}\n\n';

String push(int id, {String kind = 'staff_call', String body = 'Come'}) =>
    'event: notification\ndata: ${jsonEncode({'type': 'notification', 'userId': 1, 'notificationId': id, 'kind': kind, 'title': 'Dr Ayesha is calling you', 'body': body})}\n\n';

Map<String, Object?> row(
  int id, {
  Duration age = Duration.zero,
  String? readAt,
  String kind = 'staff_call_urgent',
}) => {
  'id': id,
  'kind': kind,
  'title': 'T',
  'body': 'Come',
  'readAt': readAt,
  'createdAt': DateTime.now().toUtc().subtract(age).toIso8601String(),
};

void main() {
  group('staff call', () {
    final event = NotificationEvent.fromSse((
      name: 'notification',
      data: push(7).split('data: ')[1].trim(),
    ))!;

    test('reads the caller from the title and rings for 30 seconds', () {
      final params = staffCallParams(event);
      expect(event.isStaffCall, isTrue);
      expect(params.nameCaller, 'Dr Ayesha');
      expect(params.handle, 'Come');
      expect(params.duration, 30000);
      expect(params.android?.ringtonePath, 'staff_call');
      expect(notificationIdOf(params.id), 7);
    });

    test('only urgent calls ring; both name the caller', () {
      expect(event.rings, isFalse);
      const urgent = NotificationEvent(
        id: 8,
        kind: staffCallUrgentKind,
        title: 'URGENT: Dr Ayesha needs help',
        body: 'Room 3',
      );
      expect(urgent.isStaffCall && urgent.rings, isTrue);
      expect(urgent.callerName, 'Dr Ayesha');
    });

    test('ready, resync and broken data are not notifications', () {
      expect(NotificationEvent.fromSse((name: 'ready', data: '{}')), isNull);
      expect(
        NotificationEvent.fromSse((name: 'notification', data: '{"id"')),
        isNull,
      );
      expect(notificationIdOf('something-else'), isNull);
    });
  });

  group('event listener', () {
    late FakeEvents server;
    late List<int> delivered;
    late List<Duration> waits;

    setUp(() {
      server = FakeEvents();
      delivered = [];
      waits = [];
    });

    EventListener listener({int? lastSeenId, int? wakeId}) => EventListener(
      wakeId: wakeId,
      client: ApiClient(
        baseUrl: 'http://10.0.0.5:3777',
        session: SessionHolder()..token = 't',
        onReachable: (_) {},
        adapter: server,
      ),
      token: 't',
      onEvent: (event) async => delivered.add(event.id),
      lastSeenId: lastSeenId,
      saveLastSeenId: (_) async {},
      wait: (delay) async => waits.add(delay),
    );

    test('backs off from 1s to 60s', () {
      expect([0, 1, 5, 6, 40].map((n) => backoffDelay(n).inSeconds), [
        1,
        2,
        32,
        60,
        60,
      ]);
    });

    test('delivers pushes, reconnects, and ends with the session', () async {
      server.streams.addAll([ready + push(5), '', '', ready + push(6)]);
      expect(await listener().run(), isTrue);
      expect(delivered, [5, 6]);
      // Working connections reset the backoff; empty ones grow it.
      expect(waits.map((w) => w.inSeconds), [1, 2, 4, 1]);
      expect(server.requests.first.queryParameters, {'token': 't'});
    });

    test('a first connection does not replay the old list', () async {
      server
        ..rows = [row(9), row(8)]
        ..streams.add(ready);
      await listener().run();
      expect(delivered, isEmpty);
    });

    test(
      'a push rings its call whatever the clock says, but only once',
      () async {
        const old = Duration(minutes: 5);
        server
          ..rows = [row(14, age: old), row(13, age: old)]
          ..streams.add(ready);
        await listener(lastSeenId: 12, wakeId: 14).run();
        expect(delivered, [14]);

        // Already delivered over the stream (and perhaps dismissed).
        server.streams.add(ready);
        await listener(lastSeenId: 14, wakeId: 14).run();
        expect(delivered, [14]);
      },
    );

    test('a reconnect delivers what was missed, once', () async {
      server
        ..rows = [
          row(14),
          row(13, age: const Duration(minutes: 5)),
          row(12, age: const Duration(minutes: 5), kind: 'roster_changed'),
          row(11, readAt: '2026-01-01T00:00:00Z'),
          row(10),
        ]
        ..streams.add(ready + push(14));
      await listener(lastSeenId: 10).run();
      expect(delivered, [12, 14]);
    });
  });

  group('app', () {
    late FakeServer server;

    Future<ProviderContainer> start(
      WidgetTester tester,
      FakeStaffAlerts alerts, {
      (int, Object?)? register,
    }) async {
      server = FakeServer();
      if (register != null) server.routes['/push/register'] = register;
      server.routes['/auth/session'] = (
        200,
        {
          'hasUsers': true,
          'currentUser': userJson('doctor', doctorId: 2),
          'mustChangePassword': false,
        },
      );
      final container = await testContainer(
        server: server,
        store: MemorySessionStore(storedSession('doctor', doctorId: 2)),
        alerts: alerts,
      );
      await tester.pumpWidget(
        UncontrolledProviderScope(
          container: container,
          child: const BismiStaffApp(),
        ),
      );
      await tester.pump(const Duration(milliseconds: 100));
      await tester.pump(const Duration(milliseconds: 500));
      return container;
    }

    Future<void> stop(WidgetTester tester, ProviderContainer container) async {
      await tester.pumpWidget(const SizedBox());
      container.dispose();
      await tester.pump(const Duration(seconds: 1));
    }

    testWidgets('registers the phone for pushes', (tester) async {
      final alerts = FakeStaffAlerts(token: 'device-1');
      final container = await start(tester, alerts);
      final sent = server.requests.where((r) => r.path == '/push/register');
      expect(sent.single.data, {'deviceToken': 'device-1'});
      await stop(tester, container);
    });

    for (final (name, reply, warning) in [
      ('old server', (404, {'code': 'NOT_FOUND', 'message': 'x'}), 'too old'),
      ('server without key', (200, {'pushEnabled': false}), 'fcm-key.json'),
      ('server with push', (200, {'pushEnabled': true}), null),
    ]) {
      testWidgets('push warning: $name', (tester) async {
        final alerts = FakeStaffAlerts(token: 'device-1');
        final container = await start(tester, alerts, register: reply);
        await tester.pump();
        final banner = find.textContaining('ring while the phone is locked');
        expect(banner, warning == null ? findsNothing : findsOneWidget);
        if (warning != null) {
          expect(find.textContaining(warning), findsOneWidget);
          await tester.tap(find.text('Hide'));
          await tester.pump();
          expect(banner, findsNothing);
        }
        await stop(tester, container);
      });
    }

    testWidgets('listens while signed in and stops on logout', (tester) async {
      final alerts = FakeStaffAlerts();
      final container = await start(tester, alerts);
      expect(alerts.calls, ['start']);
      Future<void> tap(Finder target) async {
        await tester.tap(target);
        await tester.pump(const Duration(milliseconds: 100));
        await tester.pump(const Duration(milliseconds: 500));
      }

      // Doctors' fifth tab is Chat; Profile opens from the top-bar avatar.
      await tap(find.byType(ProfileAvatar));
      await tester.drag(find.byType(ListView), const Offset(0, -600));
      await tester.pump();
      await tap(find.text('Log out'));
      expect(alerts.calls, ['start']);
      await tap(find.widgetWithText(FilledButton, 'Log out').last);
      expect(alerts.calls, ['start', 'stop']);
      await stop(tester, container);
    });

    testWidgets('refused notifications show a banner but still listen', (
      tester,
    ) async {
      final alerts = FakeStaffAlerts(notifications: false);
      final container = await start(tester, alerts);
      expect(alerts.calls, containsAll(['notifications', 'start']));
      await tester.tap(find.text('Open settings'));
      expect(alerts.calls.last, 'settings');
      await stop(tester, container);
    });

    testWidgets('explains the battery exemption before asking', (tester) async {
      final alerts = FakeStaffAlerts(battery: false);
      final container = await start(tester, alerts);
      expect(alerts.calls, isNot(contains('battery')));
      await tester.tap(find.text('Continue'));
      await tester.pump(const Duration(milliseconds: 500));
      expect(alerts.calls.last, 'battery');
      await stop(tester, container);
    });
  });
}
