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
      'completedAt': instance.completedAt,
    };

const _$LabStatusEnumMap = {
  LabStatus.ordered: 'ordered',
  LabStatus.inProgress: 'in_progress',
  LabStatus.completed: 'completed',
  LabStatus.cancelled: 'cancelled',
};
