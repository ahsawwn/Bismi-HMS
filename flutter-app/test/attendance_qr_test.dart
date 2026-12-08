import 'dart:convert';

import 'package:bismi_staff/features/attendance/attendance_state.dart';
import 'package:bismi_staff/features/attendance/qr_payload.dart';
import 'package:flutter_test/flutter_test.dart';

String encode(Map<String, Object?> json) =>
    base64.encode(utf8.encode(jsonEncode(json)));

void main() {
  final station = {
    'type': 'bismi_attendance',
    'server': 'http://192.168.1.10:3777',
    'token': 'abcdefghijklmnopqrstuvwxyz012345',
    'device_id': 'reception_pc_1',
    'issued_at': '2026-12-08T09:14:00Z',
  };

  group('attendance QR payload', () {
    test('reads the station QR', () {
      final payload = AttendanceQrPayload.parse(encode(station))!;
      expect(payload.token, station['token']);
      expect(payload.deviceId, 'reception_pc_1');
      expect(payload.server, 'http://192.168.1.10:3777');
      expect(payload.issuedAt, DateTime.utc(2026, 12, 8, 9, 14));
    });

    test('refuses other QR codes', () {
      expect(AttendanceQrPayload.parse('https://example.com'), isNull);
      expect(
        AttendanceQrPayload.parse(encode({...station, 'type': 'x'})),
        isNull,
      );
      expect(
        AttendanceQrPayload.parse(encode({...station, 'token': 'short'})),
        isNull,
      );
      expect(AttendanceQrPayload.parse('%%%'), isNull);
    });

    test('notices a QR from another server', () {
      final payload = AttendanceQrPayload.parse(encode(station))!;
      expect(payload.pointsElsewhere('http://192.168.1.10:3777'), isFalse);
      expect(payload.pointsElsewhere('192.168.1.10'), isFalse);
      expect(payload.pointsElsewhere('http://192.168.1.20:3777'), isTrue);
      final unknown = AttendanceQrPayload.parse(
        encode({...station, 'server': null}),
      )!;
      expect(unknown.pointsElsewhere('http://192.168.1.20:3777'), isFalse);
    });

    test('station codes are six digits', () {
      expect(isStationCode('123456'), isTrue);
      expect(isStationCode(' 123456 '), isTrue);
      expect(isStationCode('12345'), isFalse);
      expect(isStationCode('12345a'), isFalse);
    });
  });

  test('attendance state parses choices and worked time', () {
    final state = AttendanceState.fromJson({
      'checkedIn': true,
      'paused': false,
      'checkInAt': '2026-12-08 04:00:00',
      'shiftId': 3,
      'worked': {'workedMinutes': 480},
      'choices': ['pause', 'shift_close', 'unknown'],
      'pendingOverride': {
        'id': 9,
        'action': 'check_out',
        'requestedAt': '2026-12-08 05:00:00',
      },
      'qrEnabled': true,
    });
    expect(state.choices, [
      AttendanceAction.pause,
      AttendanceAction.shiftClose,
    ]);
    expect(state.hasShift, isTrue);
    expect(workedText(state.workedMinutes), '8h 0m');
    expect(state.pendingOverride!.action, AttendanceAction.checkOut);
  });
}
