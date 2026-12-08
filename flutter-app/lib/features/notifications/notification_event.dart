import 'dart:convert';

import '../../shared/api/sse.dart';

const staffCallKind = 'staff_call';
const staffCallUrgentKind = 'staff_call_urgent';

/// An urgent staff task rings exactly like an urgent call.
const taskUrgentKind = 'task_urgent';
const _callingSuffix = ' is calling you';
const _urgentPrefix = 'URGENT: ';
const _urgentSuffix = ' needs help';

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

  /// Either kind of staff call.
  bool get isStaffCall => kind == staffCallKind || kind == staffCallUrgentKind;

  /// Only urgent calls and urgent tasks ring full screen; the rest are
  /// notifications.
  bool get rings => kind == staffCallUrgentKind || kind == taskUrgentKind;

  /// "Dr Ayesha is calling you" and "URGENT: Dr Ayesha needs help" become
  /// "Dr Ayesha".
  String get callerName {
    if (title.endsWith(_callingSuffix)) {
      return title.substring(0, title.length - _callingSuffix.length);
    }
    if (title.startsWith(_urgentPrefix) && title.endsWith(_urgentSuffix)) {
      return title.substring(
        _urgentPrefix.length,
        title.length - _urgentSuffix.length,
      );
    }
    return title;
  }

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
