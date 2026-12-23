import 'package:go_router/go_router.dart';
import 'package:material_ui/material_ui.dart';

import '../features/chat/chat_api.dart';
import '../features/chat/chat_list_screen.dart';
import '../features/chat/chat_thread_screen.dart';
import '../features/consult/consult_draft.dart';
import '../features/consult/consult_screen.dart';
import '../features/lab_catalog/lab_tests_screen.dart';
import '../features/earnings/earnings_screen.dart';
import '../features/home_visit/home_visit_screen.dart';
import '../features/lab/lab_bench_screen.dart';
import '../features/referrals/referral_tests_screen.dart';
import '../features/vials/dispatch_screen.dart';
import '../features/lab/lab_order_screen.dart';
import '../features/lab_walkin/lab_walkin_screen.dart';
import '../features/lab/tests/lab_tests_page.dart';
import '../features/notifications/notification_center_api.dart';
import '../features/notifications/notifications_screen.dart';
import '../features/opd_vitals/opd_vitals_api.dart';
import '../features/opd_vitals/opd_vitals_screen.dart';
import '../features/patients/desk_patient_screen.dart';
import '../features/patients/patient_history_screen.dart';
import '../features/patients/patients_screen.dart';
import '../features/print_approvals/print_approvals_api.dart';
import '../features/print_approvals/print_approvals_screen.dart';
import '../features/attendance/attendance_scan_screen.dart';
import '../features/attendance/attendance_state.dart';
import '../features/profile/profile_screen.dart';
import '../features/queue/doctor_queue_screen.dart';
import '../features/registration/new_patient_screen.dart';
import '../features/registration/new_visit_screen.dart';
import '../features/registration/pick_patient_screen.dart';
import '../features/tasks/task_api.dart';
import '../features/tasks/tasks_screen.dart';
import '../features/today/today_screen.dart';
import '../features/ward/admission_screen.dart';
import '../features/ward/beds_screen.dart';
import '../features/ward/iv_order_detail_screen.dart';
import '../features/ward/iv_orders_screen.dart';
import '../features/ward/ward_api.dart';
import '../features/ward/ward_patients_screen.dart';
import '../features/queue/doctor_iv_orders_screen.dart';
import '../shared/widgets/main_scaffold.dart';

const _profile = NavDestination('Profile', Icons.person_outline, Icons.person);
final _notifications = NavDestination(
  'Notifications',
  Icons.notifications_outlined,
  Icons.notifications,
  badge: unreadBadgeProvider,
);

final _tasks = NavDestination(
  'Tasks',
  Icons.assignment_outlined,
  Icons.assignment,
  badge: taskBadgeProvider,
);

/// The lab shell has six tabs: a shorter label keeps them on one line.
final _alerts = NavDestination(
  'Alerts',
  Icons.notifications_outlined,
  Icons.notifications,
  badge: unreadBadgeProvider,
);

final _chat = NavDestination(
  'Chat',
  Icons.forum_outlined,
  Icons.forum,
  badge: chatBadgeProvider,
);

GoRoute _chatRoute(String role) => GoRoute(
  path: '/$role/chat',
  builder: (_, _) => ChatListScreen(role: role),
);

/// Full-screen thread above the shell (also opened from a chat notification).
GoRoute _chatThreadRoute(String role) => GoRoute(
  path: '/$role/chat/:groupId',
  builder: (_, state) => ChatThreadScreen(
    groupId: int.parse(state.pathParameters['groupId']!),
    title: state.extra as String?,
  ),
);

/// Shells that give their Profile tab to Chat open Profile from the avatar.
GoRoute _profilePage(String role) => GoRoute(
  path: '/$role/profile',
  builder: (_, _) => Scaffold(
    appBar: AppBar(title: const Text('Profile')),
    body: const ProfileScreen(),
  ),
);

const _patientsTab = NavDestination(
  'Patients',
  Icons.person_search_outlined,
  Icons.person_search,
);

/// Admin and reception phones: Today, patient lookup, notifications, profile
/// (reception adds Chat). Admin is read-only; reception may also register
/// patients and create visits + tokens. Payments and printing stay on the desktop.
StatefulShellRoute _deskShell(String role) => _shell({
  const NavDestination('Today', Icons.today_outlined, Icons.today): GoRoute(
    path: '/$role/today',
    builder: (_, _) => TodayScreen(role: role),
  ),
  _patientsTab: GoRoute(
    path: '/$role/patients',
    builder: (_, _) => PatientsScreen(role: role),
  ),
  if (role == 'reception') _chat: _chatRoute(role),
  _notifications: GoRoute(
    path: '/$role/notifications',
    builder: (_, _) => const NotificationsScreen(),
  ),
  _profile: GoRoute(
    path: '/$role/profile',
    builder: (_, _) => const ProfileScreen(),
  ),
});

GoRoute _deskPatientRoute(String role) => GoRoute(
  path: '/$role/patient/:patientId',
  builder: (_, state) => DeskPatientScreen(
    patientId: int.parse(state.pathParameters['patientId']!),
    role: role,
  ),
);

GoRoute _tasksRoute(String role) =>
    GoRoute(path: '/$role/tasks', builder: (_, _) => const TasksScreen());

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
    _patientsTab: GoRoute(
      path: '/doctor/patients',
      builder: (_, _) => const PatientsScreen(),
    ),
    _tasks: _tasksRoute('doctor'),
    _chat: _chatRoute('doctor'),
    _notifications: GoRoute(
      path: '/doctor/notifications',
      builder: (_, _) => const NotificationsScreen(),
    ),
  }),
  _shell({
    const NavDestination('Queue', Icons.science_outlined, Icons.science):
        GoRoute(path: '/lab/queue', builder: (_, _) => const LabBenchScreen()),
    const NavDestination('Tests', Icons.biotech_outlined, Icons.biotech):
        GoRoute(path: '/lab/tests', builder: (_, _) => const LabTestsPage()),
    NavDestination(
      'Approvals',
      Icons.print_outlined,
      Icons.print,
      badge: pendingPrintCountProvider,
    ): GoRoute(
      path: '/lab/print-approvals',
      builder: (_, _) => const PrintApprovalsScreen(),
    ),
    _tasks: _tasksRoute('lab'),
    _chat: _chatRoute('lab'),
    _alerts: GoRoute(
      path: '/lab/notifications',
      builder: (_, _) => const NotificationsScreen(),
    ),
  }),
  _shell({
    const NavDestination('Beds', Icons.bed_outlined, Icons.bed): GoRoute(
      path: '/nurse/beds',
      builder: (_, state) => BedsScreen(
        focusBedId: int.tryParse(state.uri.queryParameters['focus'] ?? ''),
      ),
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
    NavDestination(
      'OPD',
      Icons.monitor_heart_outlined,
      Icons.monitor_heart,
      badge: opdWaitingCountProvider,
    ): GoRoute(
      path: '/nurse/opd',
      builder: (_, _) => const OpdVitalsQueueScreen(),
    ),
    _tasks: _tasksRoute('nurse'),
    _chat: _chatRoute('nurse'),
    _notifications: GoRoute(
      path: '/nurse/notifications',
      builder: (_, _) => const NotificationsScreen(),
    ),
  }),
  _shell({
    _tasks: _tasksRoute('cleaner'),
    _chat: _chatRoute('cleaner'),
    _notifications: GoRoute(
      path: '/cleaner/notifications',
      builder: (_, _) => const NotificationsScreen(),
    ),
    _profile: GoRoute(
      path: '/cleaner/profile',
      builder: (_, _) => const ProfileScreen(),
    ),
  }),
  _deskShell('admin'),
  _deskShell('reception'),
  for (final role in ['admin', 'reception']) _deskPatientRoute(role),
  GoRoute(
    path: '/reception/lab-tests',
    builder: (_, _) => const LabTestsScreen(),
  ),
  // Reception registration (online only; token slip printed at the desk).
  GoRoute(
    path: '/reception/patients/new',
    builder: (_, _) => const NewPatientScreen(),
  ),
  GoRoute(
    path: '/reception/visit/pick',
    builder: (_, _) => const PickPatientScreen(),
  ),
  GoRoute(
    path: '/reception/visit/new/:patientId',
    builder: (_, state) => NewVisitScreen(
      patientId: int.parse(state.pathParameters['patientId']!),
    ),
  ),
  for (final role in ['doctor', 'lab', 'nurse', 'cleaner', 'reception'])
    _chatThreadRoute(role),
  for (final role in ['doctor', 'lab', 'nurse']) _profilePage(role),
  // Attendance QR scanner, for every role (outside the tab shells).
  for (final role in [
    'doctor',
    'lab',
    'nurse',
    'cleaner',
    'admin',
    'reception',
  ])
    GoRoute(
      path: '/$role/attendance/scan',
      builder: (_, state) => AttendanceScanScreen(
        preset: AttendanceAction.fromWire(state.uri.queryParameters['action']),
      ),
    ),
  GoRoute(
    path: '/nurse/admission/:admissionId',
    builder: (_, state) => AdmissionScreen(
      admissionId: int.parse(state.pathParameters['admissionId']!),
    ),
  ),
  GoRoute(
    path: '/nurse/iv-orders',
    builder: (_, _) => const IvOrdersScreen(),
  ),
  GoRoute(
    path: '/nurse/iv-orders/:ivOrderId',
    builder: (_, state) =>
        IvOrderDetailScreen(state.extra as Json? ?? const <String, Object?>{}),
  ),
  GoRoute(
    path: '/doctor/iv-orders',
    builder: (_, _) => const DoctorIvOrdersScreen(),
  ),
  GoRoute(
    path: '/doctor/iv-orders/:ivOrderId',
    builder: (_, state) => IvOrderDetailScreen(
      state.extra as Json? ?? const <String, Object?>{},
      readOnly: true,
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
  GoRoute(path: '/lab/walkin', builder: (_, _) => const LabWalkinScreen()),
  GoRoute(
    path: '/lab/referral',
    builder: (_, _) => const ReferralTestsScreen(),
  ),
  GoRoute(path: '/lab/dispatch', builder: (_, _) => const DispatchScreen()),
  for (final role in ['doctor', 'lab'])
    GoRoute(
      path: '/$role/earnings',
      builder: (_, _) => const MyEarningsScreen(),
    ),
  GoRoute(
    path: '/lab/order/:orderId',
    builder: (_, state) =>
        LabOrderScreen(orderId: int.parse(state.pathParameters['orderId']!)),
  ),
  // Shared by doctor and nurse (whichever is assigned re-authorizes server-side).
  GoRoute(
    path: '/home-visit/:visitId',
    builder: (_, state) =>
        HomeVisitScreen(int.parse(state.pathParameters['visitId']!)),
  ),
];
