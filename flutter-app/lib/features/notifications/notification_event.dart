import 'dart:convert';

import '../../shared/api/sse.dart';

const staffCallKind = 'staff_call';
const _callingSuffix = ' is calling you';

/// One `notification_queue` row. The SSE push carries no payload, so a staff
/// call reads its caller and message from the title and body.
class NotificationEvent {
  const NotificationEvent({
    required this.id,
    required this.kind,
    required this.title,
    required this.body,
  });

  final int id;
  final String kind;
  final String title;
  final String body;

  bool get isStaffCall => kind == staffCallKind;

  /// "Dr Ayesha is calling you" becomes "Dr Ayesha".
  String get callerName => title.endsWith(_callingSuffix)
      ? title.substring(0, title.length - _callingSuffix.length)
      : title;

  /// Null for `ready`, `resync` and anything unreadable.
  static NotificationEvent? fromSse(SseEvent event) {
    if (event.name != 'notification') return null;
    try {
      return _fromMap(jsonDecode(event.data), idKey: 'notificationId');
    } on FormatException {
      return null;
    }
  }

  /// A row of `GET /api/notifications`.
  static NotificationEvent? fromRow(Object? row) => _fromMap(row, idKey: 'id');

  static NotificationEvent? _fromMap(Object? json, {required String idKey}) {
    if (json is! Map) return null;
    final id = json[idKey];
    if (id is! int) return null;
    return switch (json) {
      {'kind': String kind, 'title': String title, 'body': String body} =>
        NotificationEvent(id: id, kind: kind, title: title, body: body),
      _ => null,
    };
  }
}
