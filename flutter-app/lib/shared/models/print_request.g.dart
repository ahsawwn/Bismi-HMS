// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'print_request.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

_PrintRequest _$PrintRequestFromJson(Map<String, dynamic> json) =>
    _PrintRequest(
      id: (json['id'] as num).toInt(),
      visitId: (json['visitId'] as num).toInt(),
      kind: $enumDecode(_$PrintKindEnumMap, json['kind']),
      requestedBy: json['requestedBy'] as String,
      createdAt: json['createdAt'] as String,
      patientName: json['patientName'] as String,
      doctorName: json['doctorName'] as String?,
      tokenLabel: json['tokenLabel'] as String?,
    );

Map<String, dynamic> _$PrintRequestToJson(_PrintRequest instance) =>
    <String, dynamic>{
      'id': instance.id,
      'visitId': instance.visitId,
      'kind': _$PrintKindEnumMap[instance.kind]!,
      'requestedBy': instance.requestedBy,
      'createdAt': instance.createdAt,
      'patientName': instance.patientName,
      'doctorName': instance.doctorName,
      'tokenLabel': instance.tokenLabel,
    };

const _$PrintKindEnumMap = {
  PrintKind.labReport: 'lab_report',
  PrintKind.packet: 'packet',
  PrintKind.prescription: 'prescription',
  PrintKind.invoice: 'invoice',
  PrintKind.billingHandoff: 'billing_handoff',
};
