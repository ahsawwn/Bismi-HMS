import 'consult_api.dart';
import 'consult_draft.dart';
import 'order_attempt.dart';

const prescriptionConflict = ConsultProblem(
  'The prescription was changed on another device. '
  'Review the medicines, then complete.',
);

Json? ownPrescription(List<Json> prescriptions, int doctorId) =>
    prescriptions.where((rx) => rx['doctorId'] == doctorId).firstOrNull;

/// Brings the server's medicines into [draft]. True when both sides changed
/// and the doctor has to review the combined list.
bool mergePrescription(ConsultDraft draft, Json? rx) {
  final server = [
    for (final item in rx?['items'] as List? ?? const [])
      medicine(item as Json),
  ];
  final key = medicinesKey(server);
  if (key == draft.rxBase) return false;
  final changed = draft.medicinesChanged;
  final same = medicinesKey(draft.filledMedicines) == key;
  if (!changed) {
    draft.medicines = server;
  } else if (!same) {
    final mine = {
      for (final row in draft.medicines) medicinesKey([row]),
    };
    draft.medicines = [
      ...draft.medicines,
      ...server.where((row) => !mine.contains(medicinesKey([row]))),
    ];
  }
  draft.rxBase = key;
  return changed && !same;
}

/// Creates or updates this doctor's prescription; safe to repeat.
Future<void> sendPrescription(
  ConsultApi api,
  ConsultDraft draft,
  int doctorId,
  int visitId,
) async {
  final existing = ownPrescription(await api.prescriptions(visitId), doctorId);
  if (mergePrescription(draft, existing)) {
    throw prescriptionConflict;
  }
  final rows = draft.filledMedicines.map(medicineInput).toList();
  if (rows.isEmpty && existing == null) return;
  final input = {
    'doctorId': doctorId,
    'complaints': draft.text['chiefComplaints'],
    for (final key in ['diagnosis', 'advice', 'followUpOn'])
      key: draft.text[key],
    'items': rows,
  };
  if (existing == null) {
    await api.createPrescription({'visitId': visitId, ...input});
  } else {
    await api.updatePrescription(existing['id'] as int, input);
  }
  draft.rxBase = medicinesKey(rows);
}
