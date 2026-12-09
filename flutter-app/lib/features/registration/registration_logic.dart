import 'package:flutter/services.dart';

import '../../shared/api/api_exception.dart';

/// Registration must reach the server: token numbers are handed out there,
/// so every reception device sees one sequence. There is no offline queue.
const offlineRegistrationText =
    'Cannot register offline. Connect to hospital WiFi.';

const noPatientPermissionText =
    "You don't have permission to create patients. Ask your admin.";

/// Who a visit is for, relative to the patient record (`visits.patient_relation`).
const patientRelations = {
  'self': 'Self',
  'spouse': 'Spouse',
  'child': 'Child',
  'parent': 'Parent',
  'other': 'Other',
};

/// Same reason the desktop sends for "No CNIC (walk-in)".
const walkInReason = 'No CNIC available (walk-in)';

String digitsOf(String text) => text.replaceAll(RegExp(r'\D'), '');

/// `35202-1234567-1` from up to 13 digits, as typed.
String formatCnic(String text) {
  final d = digitsOf(text);
  final cut = d.length > 13 ? d.substring(0, 13) : d;
  final b = StringBuffer();
  for (var i = 0; i < cut.length; i++) {
    if (i == 5 || i == 12) b.write('-');
    b.write(cut[i]);
  }
  return b.toString();
}

/// `0300-1234567` from up to 11 digits, as typed.
String formatPhone(String text) {
  final d = digitsOf(text);
  final cut = d.length > 11 ? d.substring(0, 11) : d;
  return cut.length > 4 ? '${cut.substring(0, 4)}-${cut.substring(4)}' : cut;
}

bool isCompleteCnic(String text) => digitsOf(text).length == 13;

bool isPakistaniMobile(String text) =>
    RegExp(r'^03\d{9}$').hasMatch(digitsOf(text));

/// Re-formats the field on every edit; the caret goes to the end.
class PatternFormatter extends TextInputFormatter {
  const PatternFormatter(this.format);

  final String Function(String) format;

  @override
  TextEditingValue formatEditUpdate(
    TextEditingValue oldValue,
    TextEditingValue newValue,
  ) {
    final text = format(newValue.text);
    return TextEditingValue(
      text: text,
      selection: TextSelection.collapsed(offset: text.length),
    );
  }
}

const cnicFormatter = PatternFormatter(formatCnic);
const phoneFormatter = PatternFormatter(formatPhone);

/// Text for a failed registration step. A lost connection says plainly that
/// nothing can be registered until the phone is back on the hospital Wi-Fi.
String registrationErrorText(Object error) => switch (error) {
  NetworkException() => offlineRegistrationText,
  ApiException(code: 'PERMISSION_DENIED') => noPatientPermissionText,
  _ => errorText(error),
};

/// The `DeskPatient` body `create_patient` and `create_reception_visit` take.
Map<String, Object?> patientInput({
  required String name,
  required String? cnic,
  required String phone,
  required String gender,
  int? ageYears,
  String? dateOfBirth,
  String? address,
  String? notes,
  bool allowSharedPhone = false,
}) {
  String? blank(String? v) => (v == null || v.trim().isEmpty) ? null : v.trim();
  return {
    'name': name.trim(),
    'cnic': blank(cnic),
    'cnicReason': blank(cnic) == null ? walkInReason : null,
    'phone': formatPhone(phone),
    'gender': gender,
    'ageYears': dateOfBirth == null ? ageYears : null,
    'dateOfBirth': dateOfBirth,
    'address': blank(address),
    'notes': blank(notes),
    'allowSharedPhone': allowSharedPhone,
  };
}
