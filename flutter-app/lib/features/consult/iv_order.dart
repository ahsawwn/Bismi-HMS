import 'consult_draft.dart';

const ivFluids = [
  'Normal saline 0.9% (NS)',
  'Ringer lactate (RL)',
  'Dextrose 5% (D5W)',
  'Dextrose 10% (D10W)',
  'Dextrose saline (DNS)',
  'Half normal saline 0.45%',
];

const ivVolumes = ['100 ml', '250 ml', '500 ml', '1000 ml'];

const ivAdditives = [
  'KCl',
  'Multivitamin',
  'Vitamin C',
  'Magnesium sulphate',
  'Calcium gluconate',
  'Insulin regular',
];

List<String> additivesOf(Json iv) =>
    (iv['additives'] as List? ?? const []).cast<String>();

/// The server stores an IV order as medicine, dosage, frequency and reason.
/// Additives are part of the medicine name so that no screen can drop them.
Json ivInput(int visitId, Json iv) {
  final rate = blankToNull(iv['rate']);
  final duration = blankToNull(iv['duration']);
  return {
    'visitId': visitId,
    'medicineName': [iv['fluid'], ...additivesOf(iv)].join(' + '),
    'dosage': blankToNull(iv['volume']),
    'frequency': blankToNull(
      [?rate, if (duration != null) 'over $duration'].join(' '),
    ),
    'reason': blankToNull(iv['notes']),
  };
}
