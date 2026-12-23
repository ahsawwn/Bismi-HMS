// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'lab_order.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

_LabOrderSummary _$LabOrderSummaryFromJson(Map<String, dynamic> json) =>
    _LabOrderSummary(
      id: (json['id'] as num).toInt(),
      visitId: (json['visitId'] as num).toInt(),
      status: $enumDecode(_$LabStatusEnumMap, json['status']),
      orderedAt: json['orderedAt'] as String,
      testCount: (json['testCount'] as num).toInt(),
      patientName: json['patientName'] as String?,
      doctorName: json['doctorName'] as String?,
      tokenLabel: json['tokenLabel'] as String?,
      completedAt: json['completedAt'] as String?,
    );

Map<String, dynamic> _$LabOrderSummaryToJson(_LabOrderSummary instance) =>
    <String, dynamic>{
      'id': instance.id,
      'visitId': instance.visitId,
      'status': _$LabStatusEnumMap[instance.status]!,
      'orderedAt': instance.orderedAt,
      'testCount': instance.testCount,
      'patientName': instance.patientName,
      'doctorName': instance.doctorName,
      'tokenLabel': instance.tokenLabel,
      'completedAt': instance.completedAt,
    };

const _$LabStatusEnumMap = {
  LabStatus.ordered: 'ordered',
  LabStatus.inProgress: 'in_progress',
  LabStatus.completed: 'completed',
  LabStatus.cancelled: 'cancelled',
};

_LabOrder _$LabOrderFromJson(Map<String, dynamic> json) => _LabOrder(
  id: (json['id'] as num).toInt(),
  visitId: (json['visitId'] as num).toInt(),
  status: $enumDecode(_$LabStatusEnumMap, json['status']),
  orderedAt: json['orderedAt'] as String,
  items: (json['items'] as List<dynamic>)
      .map((e) => LabItem.fromJson(e as Map<String, dynamic>))
      .toList(),
  patientId: (json['patientId'] as num?)?.toInt(),
  patientName: json['patientName'] as String?,
  doctorName: json['doctorName'] as String?,
  tokenLabel: json['tokenLabel'] as String?,
  completedAt: json['completedAt'] as String?,
  notes: json['notes'] as String?,
);

Map<String, dynamic> _$LabOrderToJson(_LabOrder instance) => <String, dynamic>{
  'id': instance.id,
  'visitId': instance.visitId,
  'status': _$LabStatusEnumMap[instance.status]!,
  'orderedAt': instance.orderedAt,
  'items': instance.items,
  'patientId': instance.patientId,
  'patientName': instance.patientName,
  'doctorName': instance.doctorName,
  'tokenLabel': instance.tokenLabel,
  'completedAt': instance.completedAt,
  'notes': instance.notes,
};

_LabItem _$LabItemFromJson(Map<String, dynamic> json) => _LabItem(
  id: (json['id'] as num).toInt(),
  labTestId: (json['labTestId'] as num).toInt(),
  testName: json['testName'] as String,
  resultType: $enumDecode(_$LabResultTypeEnumMap, json['resultType']),
  isCalculated: json['isCalculated'] as bool,
  pendingInputs: (json['pendingInputs'] as List<dynamic>)
      .map((e) => e as String)
      .toList(),
  resultValue: json['resultValue'] as String?,
  resultNotes: json['resultNotes'] as String?,
  completedAt: json['completedAt'] as String?,
  refusedAt: json['refusedAt'] as String?,
  refusedReason: json['refusedReason'] as String?,
  referenceRange: json['referenceRange'] == null
      ? null
      : LabRange.fromJson(json['referenceRange'] as Map<String, dynamic>),
  manualOverrideReason: json['manualOverrideReason'] as String?,
  manualOverrideBy: (json['manualOverrideBy'] as num?)?.toInt(),
  manualOverrideByName: json['manualOverrideByName'] as String?,
  manualOverrideAt: json['manualOverrideAt'] as String?,
);

Map<String, dynamic> _$LabItemToJson(_LabItem instance) => <String, dynamic>{
  'id': instance.id,
  'labTestId': instance.labTestId,
  'testName': instance.testName,
  'resultType': _$LabResultTypeEnumMap[instance.resultType]!,
  'isCalculated': instance.isCalculated,
  'pendingInputs': instance.pendingInputs,
  'resultValue': instance.resultValue,
  'resultNotes': instance.resultNotes,
  'completedAt': instance.completedAt,
  'refusedAt': instance.refusedAt,
  'refusedReason': instance.refusedReason,
  'referenceRange': instance.referenceRange,
  'manualOverrideReason': instance.manualOverrideReason,
  'manualOverrideBy': instance.manualOverrideBy,
  'manualOverrideByName': instance.manualOverrideByName,
  'manualOverrideAt': instance.manualOverrideAt,
};

const _$LabResultTypeEnumMap = {
  LabResultType.numeric: 'numeric',
  LabResultType.text: 'text',
  LabResultType.positiveNegative: 'positive_negative',
};

_LabRange _$LabRangeFromJson(Map<String, dynamic> json) => _LabRange(
  minValue: (json['minValue'] as num?)?.toDouble(),
  maxValue: (json['maxValue'] as num?)?.toDouble(),
  textRange: json['textRange'] as String?,
  unit: json['unit'] as String?,
);

Map<String, dynamic> _$LabRangeToJson(_LabRange instance) => <String, dynamic>{
  'minValue': instance.minValue,
  'maxValue': instance.maxValue,
  'textRange': instance.textRange,
  'unit': instance.unit,
};
