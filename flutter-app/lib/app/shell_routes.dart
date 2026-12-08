import 'package:go_router/go_router.dart';
import 'package:material_ui/material_ui.dart';

import '../features/consult/consult_screen.dart';
import '../features/lab/lab_completed_screen.dart';
import '../features/lab/lab_order_screen.dart';
import '../features/lab/lab_queue_screen.dart';
import '../features/notifications/notification_center_api.dart';
import '../features/notifications/notifications_screen.dart';
import '../features/patients/patient_history_screen.dart';
import '../features/patients/patients_screen.dart';
import '../features/print_approvals/print_approvals_api.dart';
import '../features/print_approvals/print_approvals_screen.dart';
import '../features/profile/profile_screen.dart';
import '../features/queue/doctor_queue_screen.dart';
import '../features/ward/admission_screen.dart';
import '../features/ward/beds_screen.dart';
import '../features/ward/ward_api.dart';
import '../features/ward/ward_patients_screen.dart';
import '../shared/widgets/main_scaffold.dart';

const _profile = NavDestination('Profile', Icons.person_outline, Icons.person);
final _notifications = NavDestination(
  'Notifications',
  Icons.notifications_outlined,
  Icons.notifications,
  badge: unreadBadgeProvider,
);

StatefulShellRoute _shell(Map<NavDestination, GoRoute> tabs) =>
    StatefulShellRoute.indexedStack(
      builder: (_, _, shell) => MainScaffold(
        shell: shell,
        destinations: tabs.keys.toList(growable: false),
      ),
      branches: [
        for (final route in tabs.values) StatefulShellBranch(routes: [route]),
      ],
    );

/// Bottom-navigation shells, one per supported role, plus the detail pages
/// that open above them.
final List<RouteBase> shellRoutes = [
  _shell({
    const NavDestination('Queue', Icons.groups_outlined, Icons.groups): GoRoute(
      path: '/doctor/queue',
      builder: (_, _) => const DoctorQueueScreen(),
    ),
    const NavDestination(
      'Patients',
      Icons.person_search_outlined,
      Icons.person_search,
    ): GoRoute(
      path: '/doctor/patients',
      builder: (_, _) => const PatientsScreen(),
    ),
    _notifications: GoRoute(
      path: '/doctor/notifications',
      builder: (_, _) => const NotificationsScreen(),
    ),
    _profile: GoRoute(
      path: '/doctor/profile',
      builder: (_, _) => const ProfileScreen(),
    ),
  }),
  _shell({
    const NavDestination('Queue', Icons.science_outlined, Icons.science):
        GoRoute(path: '/lab/queue', builder: (_, _) => const LabQueueScreen()),
    NavDestination(
      'Approvals',
      Icons.print_outlined,
      Icons.print,
      badge: pendingPrintCountProvider,
    ): GoRoute(
      path: '/lab/print-approvals',
      builder: (_, _) => const PrintApprovalsScreen(),
    ),
    const NavDestination(
      'Completed',
      Icons.task_alt_outlined,
      Icons.task_alt,
    ): GoRoute(
      path: '/lab/completed',
      builder: (_, _) => const LabCompletedScreen(),
    ),
    _notifications: GoRoute(
      path: '/lab/notifications',
      builder: (_, _) => const NotificationsScreen(),
    ),
    _profile: GoRoute(
      path: '/lab/profile',
      builder: (_, _) => const ProfileScreen(),
    ),
  }),
  _shell({
    const NavDestination('Beds', Icons.bed_outlined, Icons.bed): GoRoute(
      path: '/nurse/beds',
      builder: (_, _) => const BedsScreen(),
    ),
    NavDestination(
      'Patients',
      Icons.groups_outlined,
      Icons.groups,
      badge: needsVitalsCountProvider,
    ): GoRoute(
      path: '/nurse/patients',
      builder: (_, _) => const WardPatientsScreen(),
    ),
    _notifications: GoRoute(
      path: '/nurse/notifications',
      builder: (_, _) => const NotificationsScreen(),
    ),
    _profile: GoRoute(
      path: '/nurse/profile',
      builder: (_, _) => const ProfileScreen(),
    ),
  }),
  GoRoute(
    path: '/nurse/admission/:admissionId',
    builder: (_, state) => AdmissionScreen(
      admissionId: int.parse(state.pathParameters['admissionId']!),
    ),
  ),
  GoRoute(
    path: '/doctor/visit/:visitId',
    builder: (_, state) =>
        ConsultScreen(visitId: int.parse(state.pathParameters['visitId']!)),
  ),
  GoRoute(
    path: '/doctor/patient/:patientId',
    builder: (_, state) => PatientHistoryScreen(
      patientId: int.parse(state.pathParameters['patientId']!),
      initialTab: state.uri.queryParameters['tab'],
    ),
  ),
  GoRoute(
    path: '/lab/order/:orderId',
    builder: (_, state) =>
        LabOrderScreen(orderId: int.parse(state.pathParameters['orderId']!)),
  ),
];
