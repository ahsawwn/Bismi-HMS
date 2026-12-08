import 'dart:convert';

import '../connect/server_url.dart';

/// What the attendance station's QR encodes: base64 of
/// `{"type":"bismi_attendance","server":…,"token":…,"device_id":…,"issued_at":…}`.
class AttendanceQrPayload {
  const AttendanceQrPayload({
    required this.token,
    required this.deviceId,
    this.server,
    this.issuedAt,
  });

  final String token;
  final String deviceId;

  /// `http://192.168.1.10:3777`, normalised; null when the station could not
  /// tell (then the phone's own server is used).
  final String? server;
  final DateTime? issuedAt;

  /// Null for anything that is not a Bismi attendance QR.
  static AttendanceQrPayload? parse(String raw) {
    try {
      final json = jsonDecode(utf8.decode(base64.decode(raw.trim())));
      if (json
          case {
            'type': 'bismi_attendance',
            'token': String token,
            'device_id': String deviceId,
          }
          when token.length >= 16) {
        final map = json as Map<String, dynamic>;
        final server = map['server'];
        final issued = map['issued_at'];
        return AttendanceQrPayload(
          token: token,
          deviceId: deviceId,
          server: server is String ? serverUrlFromInput(server) : null,
          issuedAt: issued is String ? DateTime.tryParse(issued) : null,
        );
      }
    } on FormatException {
      return null;
    }
    return null;
  }

  /// True when the QR names a server other than [current].
  bool pointsElsewhere(String? current) {
    if (server == null || current == null) return false;
    return serverUrlFromInput(current) != server;
  }
}

/// A typed station code: exactly 6 digits.
bool isStationCode(String value) => RegExp(r'^\d{6}$').hasMatch(value.trim());
