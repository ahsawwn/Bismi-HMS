Map<String, Object?> itemJson(int id, [Map<String, Object?> over = const {}]) =>
    {
      'id': id,
      'labOrderId': 5,
      'labTestId': id + 100,
      'testName': 'Test $id',
      'resultValue': null,
      'resultNotes': null,
      'completedAt': null,
      'refusedAt': null,
      'refusedReason': null,
      'resultType': 'numeric',
      'autoComputed': false,
      'isCalculated': false,
      'referenceRange': null,
      'pendingInputs': <String>[],
      ...over,
    };

Map<String, Object?> orderJson(
  List<Map<String, Object?>> items, {
  String status = 'ordered',
}) => {
  'id': 5,
  'visitId': 12,
  'patientId': 1,
  'patientName': 'Lab Patient',
  'status': status,
  'orderedAt': '2026-11-30 10:00:00',
  'completedAt': status == 'completed' ? '2026-11-30 16:00:00' : null,
  'notes': null,
  'items': items,
};
