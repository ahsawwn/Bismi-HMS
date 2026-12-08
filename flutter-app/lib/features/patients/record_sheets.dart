import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/api/api_exception.dart';
import '../../shared/time.dart';
import '../consult/consult_draft.dart';
import '../documents/visit_documents.dart';
import 'patients_api.dart';

String dayOf(Object? stamp) {
  if (stamp is! String) return '';
  final at = parseServerTime(stamp);
  return at == null ? stamp : isoDate(at);
}

/// Read-only detail of one record. Nothing on the phone edits a past visit.
/// Results are shown here; the visit sheet also lists the PDFs filed for it.
Future<void> _sheet(BuildContext context, String title, Widget body) =>
    showModalBottomSheet<void>(
      context: context,
      isScrollControlled: true,
      useSafeArea: true,
      showDragHandle: true,
      builder: (context) => DraggableScrollableSheet(
        expand: false,
        initialChildSize: 0.6,
        maxChildSize: 0.9,
        builder: (context, scroll) => ListView(
          controller: scroll,
          padding: const EdgeInsets.fromLTRB(16, 0, 16, 24),
          children: [
            Text(title, style: Theme.of(context).textTheme.titleMedium),
            const SizedBox(height: 12),
            body,
          ],
        ),
      ),
    );

Future<void> showConsultSheet(BuildContext context, Json visit) => _sheet(
  context,
  [
    visit['businessDate'] ?? dayOf(visit['createdAt']),
    ?blankToNull(visit['doctorName']),
  ].join(' · '),
  Column(
    crossAxisAlignment: CrossAxisAlignment.start,
    children: [
      _Consultation(visit['id'] as int),
      VisitDocuments(visit['id'] as int),
    ],
  ),
);

Future<void> showPrescriptionSheet(BuildContext context, Json rx) => _sheet(
  context,
  [
    'Prescription',
    dayOf(rx['createdAt']),
    ?blankToNull(rx['doctorName']),
  ].join(' · '),
  _Lines([
    for (final item in (rx['items'] as List).cast<Json>())
      '℞ ${_medicine(item)}',
    if (blankToNull(rx['advice']) case final advice?) 'Advice: $advice',
  ]),
);

Future<void> showLabSheet(BuildContext context, Json order) => _sheet(
  context,
  ['Lab order', dayOf(order['orderedAt']), order['status']].join(' · '),
  _Lines([
    for (final item in (order['items'] as List).cast<Json>()) _result(item),
    if (blankToNull(order['notes']) case final notes?) 'Notes: $notes',
  ]),
);

class _Consultation extends ConsumerWidget {
  const _Consultation(this.visitId);

  final int visitId;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final consultation = ref.watch(visitConsultationProvider(visitId));
    if (consultation.isLoading) return const LinearProgressIndicator();
    if (consultation.hasError) return Text(errorText(consultation.error!));
    final text = consultText(consultation.value);
    final lines = [
      for (final MapEntry(key: field, value: (label, _)) in textFields.entries)
        if (text[field] case final value?) '$label: $value',
      if (text['followUpOn'] case final date?) 'Follow-up: $date',
    ];
    return _Lines(lines.isEmpty ? ['No consultation notes.'] : lines);
  }
}

class _Lines extends StatelessWidget {
  const _Lines(this.lines);

  final List<String> lines;

  @override
  Widget build(BuildContext context) => Column(
    crossAxisAlignment: CrossAxisAlignment.start,
    spacing: 8,
    children: [for (final line in lines) SelectableText(line)],
  );
}

String _medicine(Json item) => [
  item['medicineName'],
  for (final key in ['dosage', 'frequency']) ?blankToNull(item[key]),
  if (item['durationDays'] case final int days) '$days days',
  ?blankToNull(item['instructions']),
].join(' · ');

String _result(Json item) {
  if (item['refusedAt'] != null) {
    return '${item['testName']}: refused'
        '${blankToNull(item['refusedReason']) == null ? '' : ' (${item['refusedReason']})'}';
  }
  final value = blankToNull(item['resultValue']);
  if (value == null) return '${item['testName']}: no result yet';
  final unit = blankToNull((item['referenceRange'] as Json?)?['unit']);
  final notes = blankToNull(item['resultNotes']);
  return '${item['testName']}: $value${unit == null ? '' : ' $unit'}'
      '${notes == null ? '' : '\n  $notes'}';
}
