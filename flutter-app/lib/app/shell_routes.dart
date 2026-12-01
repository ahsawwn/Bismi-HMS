import 'package:go_router/go_router.dart';
import 'package:material_ui/material_ui.dart';

import '../features/auth/profile_screen.dart';
import '../features/consult/consult_screen.dart';
import '../features/consult/current_consult_screen.dart';
import '../features/lab/lab_completed_screen.dart';
import '../features/lab/lab_queue_screen.dart';
import '../features/lab/lab_visit_screen.dart';
import '../features/queue/doctor_queue_screen.dart';
import '../shared/widgets/main_scaffold.dart';

const _profile = NavDestination('Profile', Icons.person_outline);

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
    const NavDestination('Queue', Icons.groups_outlined): GoRoute(
      path: '/doctor/queue',
      builder: (_, _) => const DoctorQueueScreen(),
    ),
    const NavDestination('Consult', Icons.medical_services_outlined): GoRoute(
      path: '/doctor/consult',
      builder: (_, _) => const CurrentConsultScreen(),
    ),
    _profile: GoRoute(
      path: '/doctor/profile',
      builder: (_, _) => const ProfileScreen(),
    ),
  }),
  _shell({
    const NavDestination('Queue', Icons.science_outlined): GoRoute(
      path: '/lab/queue',
      builder: (_, _) => const LabQueueScreen(),
    ),
    const NavDestination('Completed', Icons.task_alt): GoRoute(
      path: '/lab/completed',
      builder: (_, _) => const LabCompletedScreen(),
    ),
    _profile: GoRoute(
      path: '/lab/profile',
      builder: (_, _) => const ProfileScreen(),
    ),
  }),
  GoRoute(
    path: '/doctor/visit/:visitId',
    builder: (_, state) =>
        ConsultScreen(visitId: int.parse(state.pathParameters['visitId']!)),
  ),
  GoRoute(
    path: '/lab/visit/:visitId',
    builder: (_, state) =>
        LabVisitScreen(visitId: int.parse(state.pathParameters['visitId']!)),
  ),
];
