import '../../shared/api/api_exception.dart';
import 'consult_draft.dart';

/// Stops a completion for something the doctor has to look at.
class ConsultProblem implements Exception {
  const ConsultProblem(this.message);

  final String message;
}

Set<int> idsOf(List<Json> rows) => {for (final row in rows) row['id'] as int};

/// Orders that were not there when the [attempt] was made.
List<Json> arrivedSince(List<Json> rows, Json attempt) => [
  for (final row in rows)
    if (!(attempt['known'] as List).contains(row['id'])) row,
];

/// A 4xx reply means nothing was created; anything else leaves it unknown.
bool wasRefused(Object error) =>
    error is ApiException && (error.status ?? 500) < 500;
