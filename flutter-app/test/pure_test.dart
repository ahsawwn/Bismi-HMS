import 'dart:convert';

import 'package:bismi_staff/app/router.dart';
import 'package:bismi_staff/features/auth/auth_state.dart';
import 'package:bismi_staff/features/connect/server_url.dart';
import 'package:bismi_staff/features/lab/lab_groups.dart';
import 'package:bismi_staff/shared/api/sse.dart';
import 'package:bismi_staff/shared/models/lab_order.dart';
import 'package:bismi_staff/shared/models/user.dart';
import 'package:bismi_staff/shared/time.dart';
import 'package:flutter_test/flutter_test.dart';

import 'support.dart';

LabOrderSummary order(int id, int visit, String status, String at) =>
    LabOrderSummary.fromJson({
      'id': id,
      'visitId': visit,
      'patientId': 3,
      'patientName': 'P$visit',
      'status': status,
      'orderedAt': at,
      'completedAt': null,
      'testCount': 2,
    });

void main() {
  test('server addresses are normalised to an origin', () {
    expect(serverUrlFromInput('192.168.1.10'), 'http://192.168.1.10:3777');
    expect(
      serverUrlFromInput(' 192.168.1.10:8080/ '),
      'http://192.168.1.10:8080',
    );
    expect(
      serverUrlFromInput('https://bismi.local:3777'),
      'https://bismi.local:3777',
    );
    expect(serverUrlFromInput('HTTPS://bismi.local'), 'https://bismi.local');
    for (final bad in [
      '',
      'ftp://x',
      'http://x/path',
      'a b',
      'u:p@host',
      'x?y=1',
    ]) {
      expect(serverUrlFromInput(bad), isNull, reason: bad);
    }
  });

  test('zone-less stamps are read as UTC', () {
    final now = DateTime.utc(2026, 12, 1, 10, 5);
    expect(waitText('2026-12-01 10:00:00', now: now), '5 min');
    expect(waitText('2026-12-01T09:00:00+00:00', now: now), '1 h 05 min');
    expect(waitText('2026-12-01 10:04:40', now: now), 'Just now');
  });

  test('SSE parsing skips keep-alives and joins data lines', () async {
    final bytes = utf8.encode(
      'event: ready\ndata: {}\n\n:\n\nevent: notification\ndata: a\ndata: b\n\n',
    );
    final events = await parseSse(
      Stream.fromIterable([bytes.sublist(0, 9), bytes.sublist(9)]),
    ).toList();
    expect(events, [
      (name: 'ready', data: '{}'),
      (name: 'notification', data: 'a\nb'),
    ]);
  });

  test('pending lab orders group by visit, oldest first', () {
    final groups = pendingByVisit([
      order(6, 10, 'ordered', '2026-12-01 10:00:00'),
      order(3, 8, 'ordered', '2026-12-01 10:00:00'),
      order(2, 7, 'in_progress', '2026-12-01 09:00:00'),
      order(1, 7, 'completed', '2026-12-01 08:00:00'),
      order(4, 7, 'ordered', '2026-12-01 11:00:00'),
      order(5, 9, 'cancelled', '2026-12-01 07:00:00'),
    ]);
    expect(groups.map((group) => group.visitId), [7, 8, 10]);
    expect(groups.first.orders.map((order) => order.id), [2, 4]);
    expect(groups.first.testCount, 4);
  });

  group('redirects', () {
    SignedIn signedIn(String role) => SignedIn(User.fromJson(userJson(role)));
    String? go(AuthState auth, String location, {String? url = 'http://x'}) =>
        redirectFor(serverUrl: url, auth: auth, location: location);

    test('no server means connect', () {
      expect(go(const SignedOut(), '/login', url: null), '/connect');
      expect(go(const SignedOut(), '/connect', url: null), isNull);
    });

    test('roles land on their own home and stay in their own area', () {
      expect(go(signedIn('doctor'), '/login'), '/doctor/queue');
      expect(go(signedIn('lab'), '/login'), '/lab/queue');
      expect(go(signedIn('lab'), '/doctor/queue'), '/lab/queue');
      expect(go(signedIn('doctor'), '/doctor/visit/4'), isNull);
      expect(go(signedIn('nurse'), '/login'), '/nurse/beds');
      expect(go(signedIn('nurse'), '/nurse/admission/3'), isNull);
      expect(go(signedIn('nurse'), '/doctor/patients'), '/nurse/beds');
      expect(go(signedIn('nurse'), '/nurse/tasks'), isNull);
      expect(go(signedIn('cleaner'), '/login'), '/cleaner/tasks');
      expect(go(signedIn('cleaner'), '/cleaner/profile'), isNull);
      expect(go(signedIn('cleaner'), '/nurse/beds'), '/cleaner/tasks');
      expect(go(signedIn('admin'), '/login'), '/admin/today');
      expect(go(signedIn('admin'), '/admin/patient/4'), isNull);
      expect(go(signedIn('admin'), '/doctor/visit/4'), '/admin/today');
      expect(go(signedIn('reception'), '/login'), '/reception/today');
      expect(go(signedIn('reception'), '/reception/lab-tests'), isNull);
      expect(go(signedIn('reception'), '/admin/today'), '/reception/today');
    });

    test('other roles are told to use the desktop app', () {
      for (final role in ['pharmacy', 'accountant', 'new']) {
        expect(go(signedIn(role), '/doctor/queue'), '/unsupported');
      }
    });

    test('a forced password change blocks everything else', () {
      final auth = SignedIn(
        User.fromJson(userJson('doctor')),
        mustChangePassword: true,
      );
      expect(go(auth, '/doctor/queue'), '/change-password');
    });
  });
}
