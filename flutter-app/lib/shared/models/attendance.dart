import 'package:freezed_annotation/freezed_annotation.dart';

part 'attendance.freezed.dart';
part 'attendance.g.dart';

/// One check-in/check-out pair. Stamps are UTC.
@freezed
abstract class Attendance with _$Attendance {
  const Attendance._();

  const factory Attendance({
    required int id,
    required String checkInAt,
    String? checkOutAt,
  }) = _Attendance;

  factory Attendance.fromJson(Map<String, dynamic> json) =>
      _$AttendanceFromJson(json);

  bool get onDuty => checkOutAt == null;
}
