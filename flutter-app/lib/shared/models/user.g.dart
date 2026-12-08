// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'user.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

_User _$UserFromJson(Map<String, dynamic> json) => _User(
  id: (json['id'] as num).toInt(),
  username: json['username'] as String,
  fullName: json['fullName'] as String,
  role: $enumDecode(
    _$UserRoleEnumMap,
    json['role'],
    unknownValue: UserRole.unknown,
  ),
  roleLabel: json['roleLabel'] as String,
  doctorId: (json['doctorId'] as num?)?.toInt(),
  staffId: (json['staffId'] as num?)?.toInt(),
);

Map<String, dynamic> _$UserToJson(_User instance) => <String, dynamic>{
  'id': instance.id,
  'username': instance.username,
  'fullName': instance.fullName,
  'role': _$UserRoleEnumMap[instance.role]!,
  'roleLabel': instance.roleLabel,
  'doctorId': instance.doctorId,
  'staffId': instance.staffId,
};

const _$UserRoleEnumMap = {
  UserRole.admin: 'admin',
  UserRole.reception: 'reception',
  UserRole.doctor: 'doctor',
  UserRole.lab: 'lab',
  UserRole.pharmacy: 'pharmacy',
  UserRole.accountant: 'accountant',
  UserRole.nurse: 'nurse',
  UserRole.cleaner: 'cleaner',
  UserRole.unknown: 'unknown',
};
