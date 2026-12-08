import 'package:freezed_annotation/freezed_annotation.dart';

part 'user.freezed.dart';
part 'user.g.dart';

enum UserRole {
  admin,
  reception,
  doctor,
  lab,
  pharmacy,
  accountant,
  nurse,
  cleaner,
  unknown,
}

@freezed
abstract class User with _$User {
  const factory User({
    required int id,
    required String username,
    required String fullName,
    @JsonKey(unknownEnumValue: UserRole.unknown) required UserRole role,
    required String roleLabel,
    int? doctorId,
    int? staffId,
  }) = _User;

  factory User.fromJson(Map<String, dynamic> json) => _$UserFromJson(json);
}
