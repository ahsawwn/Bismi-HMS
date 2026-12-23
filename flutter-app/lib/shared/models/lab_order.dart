import 'package:freezed_annotation/freezed_annotation.dart';

part 'lab_order.freezed.dart';
part 'lab_order.g.dart';

@JsonEnum(fieldRename: FieldRename.snake)
enum LabStatus { ordered, inProgress, completed, cancelled }

@JsonEnum(fieldRename: FieldRename.snake)
enum LabResultType { numeric, text, positiveNegative }

@freezed
abstract class LabOrderSummary with _$LabOrderSummary {
  const factory LabOrderSummary({
    required int id,
    required int visitId,
    required LabStatus status,
    required String orderedAt,
    required int testCount,
    String? patientName,
    String? doctorName,
    String? tokenLabel,
    String? completedAt,
  }) = _LabOrderSummary;

  factory LabOrderSummary.fromJson(Map<String, dynamic> json) =>
      _$LabOrderSummaryFromJson(json);
}

@freezed
abstract class LabOrder with _$LabOrder {
  const factory LabOrder({
    required int id,
    required int visitId,
    required LabStatus status,
    required String orderedAt,
    required List<LabItem> items,
    int? patientId,
    String? patientName,
    String? doctorName,
    String? tokenLabel,
    String? completedAt,
    String? notes,
  }) = _LabOrder;

  factory LabOrder.fromJson(Map<String, dynamic> json) =>
      _$LabOrderFromJson(json);
}

@freezed
abstract class LabItem with _$LabItem {
  const factory LabItem({
    required int id,
    required int labTestId,
    required String testName,
    required LabResultType resultType,
    required bool isCalculated,
    required List<String> pendingInputs,
    String? resultValue,
    String? resultNotes,
    String? completedAt,
    String? refusedAt,
    String? refusedReason,
    LabRange? referenceRange,
    String? manualOverrideReason,
    int? manualOverrideBy,
    String? manualOverrideByName,
    String? manualOverrideAt,
  }) = _LabItem;

  factory LabItem.fromJson(Map<String, dynamic> json) =>
      _$LabItemFromJson(json);
}

/// The range the server resolved for this patient's gender and age.
@freezed
abstract class LabRange with _$LabRange {
  const factory LabRange({
    double? minValue,
    double? maxValue,
    String? textRange,
    String? unit,
  }) = _LabRange;

  factory LabRange.fromJson(Map<String, dynamic> json) =>
      _$LabRangeFromJson(json);
}
