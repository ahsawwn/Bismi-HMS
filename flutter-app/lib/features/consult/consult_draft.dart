typedef Json = Map<String, dynamic>;

/// The consultation's own text: server key → (label, longest text).
const textFields = {
  'chiefComplaints': ('Chief complaints', 1000),
  'examinationNotes': ('Examination notes', 2000),
  'diagnosis': ('Diagnosis', 1000),
  // The prescription repeats the advice and allows 1000 there.
  'advice': ('Advice', 1000),
};

const consultKeys = [
  'chiefComplaints',
  'examinationNotes',
  'diagnosis',
  'advice',
  'followUpOn',
];

String? blankToNull(Object? value) {
  final text = value?.toString().trim() ?? '';
  return text.isEmpty ? null : text;
}

Map<String, String?> consultText(Json? consultation) => {
  for (final key in consultKeys) key: blankToNull(consultation?[key]),
};

/// One editable row, copied from a prescription item or empty.
Json medicine([Json from = const {}]) => {
  for (final key in _medicineKeys) key: from[key],
};

const _medicineKeys = [
  'medicineName',
  'dosage',
  'frequency',
  'durationDays',
  'instructions',
];

/// A row in the shape the server expects.
Json medicineInput(Json row) => {
  for (final key in _medicineKeys)
    key: key == 'durationDays' ? row[key] : blankToNull(row[key]),
};

bool isBlankMedicine(Json row) =>
    medicineInput(row).values.every((value) => value == null);

String medicinesKey(Iterable<Json> rows) =>
    rows.map((row) => medicineInput(row).values.join('|')).join('\n');

/// What the doctor has entered and the server may not have yet. Kept on the
/// phone until the consult completes.
class ConsultDraft {
  ConsultDraft();

  ConsultDraft.fromJson(Json json)
    : text = (json['text'] as Map).cast<String, String?>(),
      base = (json['base'] as Map).cast<String, String?>(),
      medicines = (json['medicines'] as List).cast<Json>().toList(),
      rxBase = json['rxBase'] as String,
      tests = (json['tests'] as List).cast<int>().toSet(),
      profiles = (json['profiles'] as List).cast<int>().toSet(),
      iv = json['iv'] as Json?,
      labAttempt = json['labAttempt'] as Json?,
      ivAttempt = json['ivAttempt'] as Json?,
      completing = json['completing'] as bool;

  Map<String, String?> text = consultText(null);

  /// The server's text when it was last read or saved.
  Map<String, String?> base = consultText(null);
  List<Json> medicines = [];

  /// [medicinesKey] of the server's prescription when it was last read.
  String rxBase = '';
  Set<int> tests = {};
  Set<int> profiles = {};
  Json? iv;

  /// An order whose reply never came back; the server may have it.
  Json? labAttempt;
  Json? ivAttempt;

  /// "Complete" was sent and nothing has been edited since.
  bool completing = false;

  Json toJson() => {
    'text': text,
    'base': base,
    'medicines': medicines,
    'rxBase': rxBase,
    'tests': tests.toList(),
    'profiles': profiles.toList(),
    'iv': iv,
    'labAttempt': labAttempt,
    'ivAttempt': ivAttempt,
    'completing': completing,
  };

  bool get textDirty => consultKeys.any((key) => text[key] != base[key]);

  List<Json> get filledMedicines => [
    for (final row in medicines)
      if (!isBlankMedicine(row)) row,
  ];

  bool get medicinesChanged => medicinesKey(filledMedicines) != rxBase;

  bool get hasUnsent =>
      textDirty ||
      medicinesChanged ||
      tests.isNotEmpty ||
      profiles.isNotEmpty ||
      iv != null;

  /// Takes the server's value for every field not edited on this phone.
  void mergeText(Json? consultation) {
    final server = consultText(consultation);
    for (final key in consultKeys) {
      if (text[key] == base[key]) text[key] = server[key];
    }
    base = server;
  }

  /// Why the consult can't complete yet, or null when it can.
  String? get problem {
    if (filledMedicines.any(
      (row) => blankToNull(row['medicineName']) == null,
    )) {
      return 'A medicine has no name. Enter one or remove it.';
    }
    if (iv != null && iv!['fluid'] == null) {
      return 'Choose an IV fluid or clear the IV order.';
    }
    return null;
  }
}
