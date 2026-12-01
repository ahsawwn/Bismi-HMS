// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'app_notification.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

_AppNotification _$AppNotificationFromJson(Map<String, dynamic> json) =>
    _AppNotification(
      id: (json['id'] as num).toInt(),
      kind: json['kind'] as String,
      title: json['title'] as String,
      body: json['body'] as String,
      scheduledFor: json['scheduledFor'] as String,
      readAt: json['readAt'] as String?,
      payload: json['payload'] as Map<String, dynamic>? ?? const {},
    );

Map<String, dynamic> _$AppNotificationToJson(_AppNotification instance) =>
    <String, dynamic>{
      'id': instance.id,
      'kind': instance.kind,
      'title': instance.title,
      'body': instance.body,
      'scheduledFor': instance.scheduledFor,
      'readAt': instance.readAt,
      'payload': instance.payload,
    };
