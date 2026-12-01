import 'package:freezed_annotation/freezed_annotation.dart';

part 'lab_order.freezed.dart';
part 'lab_order.g.dart';

@JsonEnum(fieldRename: FieldRename.snake)
enum LabStatus { ordered, inProgress, completed, cancelled }

@freezed
abstract class LabOrderSummary with _$LabOrderSummary {
  const factory LabOrderSummary({
    required int id,
    required int visitId,
    required LabStatus status,
    required String orderedAt,
    required int testCount,
    String? patientName,
    String? completedAt,
  }) = _LabOrderSummary;

  factory LabOrderSummary.fromJson(Map<String, dynamic> json) =>
      _$LabOrderSummaryFromJson(json);
}
