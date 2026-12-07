// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'visit_token.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

_VisitToken _$VisitTokenFromJson(Map<String, dynamic> json) => _VisitToken(
  id: (json['id'] as num).toInt(),
  visitId: (json['visitId'] as num).toInt(),
  patientName: json['patientName'] as String,
  tokenLabel: json['tokenLabel'] as String,
  status: $enumDecode(_$TokenStatusEnumMap, json['status']),
  createdAt: json['createdAt'] as String,
  calledAt: json['calledAt'] as String?,
);

Map<String, dynamic> _$VisitTokenToJson(_VisitToken instance) =>
    <String, dynamic>{
      'id': instance.id,
      'visitId': instance.visitId,
      'patientName': instance.patientName,
      'tokenLabel': instance.tokenLabel,
      'status': _$TokenStatusEnumMap[instance.status]!,
      'createdAt': instance.createdAt,
      'calledAt': instance.calledAt,
    };

const _$TokenStatusEnumMap = {
  TokenStatus.waiting: 'waiting',
  TokenStatus.inConsult: 'in_consult',
  TokenStatus.done: 'done',
  TokenStatus.skipped: 'skipped',
  TokenStatus.cancelled: 'cancelled',
};

_QueueGroup _$QueueGroupFromJson(Map<String, dynamic> json) => _QueueGroup(
  doctorId: (json['doctorId'] as num).toInt(),
  doctorName: json['doctorName'] as String,
  waiting: (json['waiting'] as List<dynamic>)
      .map((e) => VisitToken.fromJson(e as Map<String, dynamic>))
      .toList(),
  inConsult: json['inConsult'] == null
      ? null
      : VisitToken.fromJson(json['inConsult'] as Map<String, dynamic>),
  recentlyDone:
      (json['recentlyDone'] as List<dynamic>?)
          ?.map((e) => VisitToken.fromJson(e as Map<String, dynamic>))
          .toList() ??
      const <VisitToken>[],
);

Map<String, dynamic> _$QueueGroupToJson(_QueueGroup instance) =>
    <String, dynamic>{
      'doctorId': instance.doctorId,
      'doctorName': instance.doctorName,
      'waiting': instance.waiting,
      'inConsult': instance.inConsult,
      'recentlyDone': instance.recentlyDone,
    };
