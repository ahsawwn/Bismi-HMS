import 'package:freezed_annotation/freezed_annotation.dart';

part 'app_notification.freezed.dart';
part 'app_notification.g.dart';

/// A row of `GET /api/notifications`.
@freezed
abstract class AppNotification with _$AppNotification {
  const AppNotification._();

  const factory AppNotification({
    required int id,
    required String kind,
    required String title,
    required String body,
    required String scheduledFor,
    String? readAt,
    @Default({}) Map<String, dynamic> payload,
  }) = _AppNotification;

  factory AppNotification.fromJson(Map<String, dynamic> json) =>
      _$AppNotificationFromJson(json);

  bool get unread => readAt == null;
}
