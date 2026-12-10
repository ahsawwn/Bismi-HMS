/// `Rs 1,234.56` from integer paise, like the desktop `formatMoney`.
/// Only admin and reception screens show money on the phone, plus a
/// doctor's or lab technician's own share (`features/earnings/`).
String formatMoney(num paise) {
  final negative = paise < 0;
  final whole = paise.abs().round();
  final rupees = (whole ~/ 100).toString();
  final cents = (whole % 100).toString().padLeft(2, '0');
  final grouped = rupees.replaceAllMapped(
    RegExp(r'\B(?=(\d{3})+(?!\d))'),
    (_) => ',',
  );
  return '${negative ? '-' : ''}Rs $grouped.$cents';
}

/// Payment method labels as the desk spells them.
String methodLabel(String method) => switch (method) {
  'cash' => 'Cash',
  'card' => 'Card',
  'jazzcash' => 'JazzCash',
  'easypaisa' => 'Easypaisa',
  'raast' => 'Raast',
  'bank_transfer' => 'Bank Transfer',
  'cheque' => 'Cheque',
  'other' => 'Other',
  _ => method.isEmpty ? method : method[0].toUpperCase() + method.substring(1),
};
