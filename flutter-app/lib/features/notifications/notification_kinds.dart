import 'package:material_ui/material_ui.dart';

import '../../shared/models/app_notification.dart';
import 'notification_event.dart'
    show staffCallKind, staffCallUrgentKind, taskUrgentKind;

IconData notificationIcon(String kind) => switch (kind) {
  staffCallKind => Icons.phone_in_talk_outlined,
  staffCallUrgentKind => Icons.emergency_outlined,
  taskUrgentKind => Icons.assignment_late_outlined,
  _ when kind.startsWith('task_') => Icons.assignment_outlined,
  _ when kind.startsWith('roster') => Icons.calendar_month_outlined,
  _ when kind.startsWith('shift') => Icons.schedule,
  _ when kind.startsWith('lab_') => Icons.science_outlined,
  'surgery_completed' => Icons.healing_outlined,
  _ when kind.startsWith('print_request_') => Icons.print_outlined,
  _ => Icons.notifications_outlined,
};

/// Lab results on one of this doctor's visits are ready.
const labResultsForDoctorKind = 'lab_result_ready_for_doctor';

/// A newly-critical lab value on one of this doctor's visits.
const labCriticalValueKind = 'lab_critical_value';

/// The page a lab hand-off is about; null when there is none.
String? notificationRoute(AppNotification row) => switch (row) {
  AppNotification(
    kind: 'lab_order_new',
    payload: {'lab_order_id': final int id},
  ) =>
    '/lab/order/$id',
  AppNotification(kind: 'print_request_pending') => '/lab/print-approvals',
  // The phone never opens report PDFs: the record's Labs tab shows the results.
  AppNotification(
    kind: labResultsForDoctorKind,
    payload: {'patient_id': final int id},
  ) =>
    '/doctor/patient/$id?tab=labs',
  AppNotification(
    kind: labCriticalValueKind,
    payload: {'patient_id': final int id},
  ) =>
    '/doctor/patient/$id?tab=labs',
  AppNotification(
    kind: 'surgery_completed',
    payload: {'admissionId': final int id},
  ) =>
    '/nurse/admission/$id',
  _ => null,
};
