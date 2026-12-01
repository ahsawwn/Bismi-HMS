// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'attendance.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

_Attendance _$AttendanceFromJson(Map<String, dynamic> json) => _Attendance(
  id: (json['id'] as num).toInt(),
  checkInAt: json['checkInAt'] as String,
  checkOutAt: json['checkOutAt'] as String?,
);

Map<String, dynamic> _$AttendanceToJson(_Attendance instance) =>
    <String, dynamic>{
      'id': instance.id,
      'checkInAt': instance.checkInAt,
      'checkOutAt': instance.checkOutAt,
    };
