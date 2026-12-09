import 'package:material_ui/material_ui.dart';

import '../../shared/time.dart';

/// Labels match the desktop (`features/documents/lib/documentKinds.ts`).
const _labels = {
  'prescription': 'Prescription',
  'lab_report': 'Lab report',
  'invoice_a4': 'Invoice (A4)',
  'invoice_a4_half': 'Invoice (half A4)',
  'invoice_80mm': 'Receipt (80mm)',
  'token': 'Token slip',
  'iv_slip': 'IV slip',
  'us_report': 'Ultrasound report',
  'operative_notes': 'Operative notes',
  'surgical_checklist': 'Safety checklist',
  'ot_booking': 'OT booking slip',
  'transfusion': 'Transfusion record',
  'cross_match': 'Cross-match report',
  'blood_issue': 'Blood issue slip',
  'patient_statement': 'Patient statement',
  'patient_summary': 'Patient summary',
  'visit_packet': 'Visit packet',
  'walkin_lab_receipt': 'Walk-in lab receipt',
};

String kindLabel(String kind) => _labels[kind] ?? kind;

IconData kindIcon(String kind) => switch (kind) {
  'prescription' => Icons.medication_outlined,
  'lab_report' => Icons.science_outlined,
  'iv_slip' => Icons.vaccines_outlined,
  'us_report' => Icons.monitor_heart_outlined,
  'operative_notes' ||
  'surgical_checklist' ||
  'ot_booking' => Icons.content_cut_outlined,
  'transfusion' || 'cross_match' || 'blood_issue' => Icons.bloodtype_outlined,
  _ => Icons.description_outlined,
};

String sizeText(int bytes) => bytes < 1024 * 1024
    ? '${(bytes / 1024).ceil()} KB'
    : '${(bytes / (1024 * 1024)).toStringAsFixed(1)} MB';

/// `createdAt` is UTC; shown as the phone's local date and time.
String documentDate(Object? stamp) =>
    stamp is String ? dateClockText(stamp) : '';
