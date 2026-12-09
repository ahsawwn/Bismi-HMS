import 'package:material_ui/material_ui.dart';

import '../../shared/time.dart';
import 'registration_logic.dart';

/// What the new-patient form holds. A [ChangeNotifier] so the toggles
/// (walk-in, age/DOB, gender) rebuild the fields that depend on them.
class NewPatientDraft extends ChangeNotifier {
  final name = TextEditingController();
  final cnic = TextEditingController();
  final phone = TextEditingController();
  final age = TextEditingController();
  final address = TextEditingController();
  final notes = TextEditingController();

  bool noCnic = false;
  String? gender;
  bool useDob = false;
  DateTime? dob;

  void set(void Function() change) {
    change();
    notifyListeners();
  }

  String? get cnicOrNull => noCnic ? null : cnic.text;

  /// The first problem to fix, or null when the form can be saved.
  String? get problem {
    if (name.text.trim().isEmpty) return "Enter the patient's name";
    if (!noCnic && !isCompleteCnic(cnic.text)) {
      return 'Enter the 13-digit CNIC, or tick "No CNIC (walk-in)"';
    }
    if (!isPakistaniMobile(phone.text)) {
      return 'Enter a mobile number like 0300-1234567';
    }
    if (gender == null) return 'Choose a gender';
    if (useDob && dob == null) return 'Pick the date of birth';
    if (!useDob) {
      final years = int.tryParse(age.text.trim());
      if (years == null || years < 0 || years > 150) return 'Enter the age';
    }
    return null;
  }

  Map<String, Object?> input({bool allowSharedPhone = false}) => patientInput(
    name: name.text,
    cnic: cnicOrNull,
    phone: phone.text,
    gender: gender!,
    ageYears: useDob ? null : int.tryParse(age.text.trim()),
    dateOfBirth: useDob && dob != null ? isoDate(dob!) : null,
    address: address.text,
    notes: notes.text,
    allowSharedPhone: allowSharedPhone,
  );

  @override
  void dispose() {
    for (final c in [name, cnic, phone, age, address, notes]) {
      c.dispose();
    }
    super.dispose();
  }
}
