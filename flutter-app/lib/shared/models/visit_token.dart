import 'package:freezed_annotation/freezed_annotation.dart';

part 'visit_token.freezed.dart';
part 'visit_token.g.dart';

@JsonEnum(fieldRename: FieldRename.snake)
enum TokenStatus { waiting, inConsult, done, skipped, cancelled }

@freezed
abstract class VisitToken with _$VisitToken {
  const factory VisitToken({
    required int id,
    required int visitId,
    required String patientName,
    required String tokenLabel,
    required TokenStatus status,
    required String createdAt,
    String? calledAt,
  }) = _VisitToken;

  factory VisitToken.fromJson(Map<String, dynamic> json) =>
      _$VisitTokenFromJson(json);
}

/// One doctor's tokens for a business date.
@freezed
abstract class QueueGroup with _$QueueGroup {
  const factory QueueGroup({
    required int doctorId,
    required String doctorName,
    required List<VisitToken> waiting,
    VisitToken? inConsult,

    /// Seen today, newest first as the server sends them.
    @Default(<VisitToken>[]) List<VisitToken> recentlyDone,
  }) = _QueueGroup;

  factory QueueGroup.fromJson(Map<String, dynamic> json) =>
      _$QueueGroupFromJson(json);
}
