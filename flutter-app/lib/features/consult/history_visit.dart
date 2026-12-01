import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/api/api_exception.dart';
import '../../shared/time.dart';
import 'consult_api.dart';
import 'consult_draft.dart';
import 'history_sheet.dart';

final _consultationProvider = FutureProvider.autoDispose.family<Json?, int>(
  (ref, visitId) => ref.watch(consultApiProvider).consultation(visitId),
);

/// Collapsed to date, doctor and counts; read-only detail when opened.
class HistoryVisit extends StatelessWidget {
  const HistoryVisit(this.visit, {super.key});

  final PastVisit visit;

  @override
  Widget build(BuildContext context) {
    final at = parseServerTime(visit.date)?.toLocal();
    return ExpansionTile(
      title: Text(
        [at == null ? visit.date : isoDate(at), ?visit.doctor].join(' · '),
      ),
      subtitle: Text(
        '${visit.prescriptions.length} prescription(s) · '
        '${visit.labOrders.length} lab order(s)',
      ),
      childrenPadding: const EdgeInsets.fromLTRB(16, 0, 16, 16),
      expandedCrossAxisAlignment: CrossAxisAlignment.start,
      children: [_Detail(visit)],
    );
  }
}

class _Detail extends ConsumerWidget {
  const _Detail(this.visit);

  final PastVisit visit;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final consultation = ref.watch(_consultationProvider(visit.visitId));
    final text = consultText(consultation.value);
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      spacing: 6,
      children: [
        if (consultation.isLoading) const LinearProgressIndicator(),
        if (consultation.hasError)
          Text(
            errorText(consultation.error!),
            style: TextStyle(color: Theme.of(context).colorScheme.error),
          ),
        for (final MapEntry(key: field, value: (label, _))
            in textFields.entries)
          if (text[field] case final value?) Text('$label: $value'),
        if (text['followUpOn'] case final date?) Text('Follow-up: $date'),
        for (final rx in visit.prescriptions)
          for (final item in (rx['items'] as List).cast<Json>())
            Text('℞ ${_medicine(item)}'),
        for (final order in visit.labOrders) ...[
          Text('Lab (${order['status']})'),
          for (final item in (order['items'] as List).cast<Json>())
            Text('  ${_result(item)}'),
        ],
      ],
    );
  }
}

String _medicine(Json item) => [
  item['medicineName'],
  for (final key in ['dosage', 'frequency']) ?blankToNull(item[key]),
  if (item['durationDays'] case final int days) '$days days',
  ?blankToNull(item['instructions']),
].join(' · ');

String _result(Json item) {
  final result = item['refusedAt'] != null
      ? 'refused'
      : blankToNull(item['resultValue']) ?? 'no result yet';
  return '${item['testName']}: $result';
}
