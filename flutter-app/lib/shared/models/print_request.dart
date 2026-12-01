import 'package:freezed_annotation/freezed_annotation.dart';

part 'print_request.freezed.dart';
part 'print_request.g.dart';

@JsonEnum(fieldRename: FieldRename.snake)
enum PrintKind { labReport, packet, prescription, invoice, billingHandoff }

@freezed
abstract class PrintRequest with _$PrintRequest {
  const factory PrintRequest({
    required int id,
    required int visitId,
    required PrintKind kind,
    required String requestedBy,
    required String createdAt,
    required String patientName,
    String? doctorName,
    String? tokenLabel,
  }) = _PrintRequest;

  factory PrintRequest.fromJson(Map<String, dynamic> json) =>
      _$PrintRequestFromJson(json);
}
