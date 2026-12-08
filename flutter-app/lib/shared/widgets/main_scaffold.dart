import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';
import 'package:material_ui/material_ui.dart';

import '../../app/app.dart' show hospitalName;
import '../../features/attendance/check_in_button.dart';
import '../../features/notifications/notification_center_api.dart';
import '../../features/notifications/permission_banner.dart';
import 'app_bottom_nav.dart';
import 'connection_banner.dart';
import 'top_bar.dart';

export 'app_bottom_nav.dart' show NavDestination;

class MainScaffold extends ConsumerWidget {
  const MainScaffold({
    super.key,
    required this.shell,
    required this.destinations,
  });

  final StatefulNavigationShell shell;
  final List<NavDestination> destinations;

  void _openTab(bool Function(NavDestination) test) {
    final index = destinations.indexWhere(test);
    if (index >= 0) shell.goBranch(index);
  }

  void _openNotifications() =>
      _openTab((item) => item.badge == unreadBadgeProvider);

  /// The Profile tab, or (in shells whose fifth tab is Chat) the Profile page.
  void _openProfile(BuildContext context) {
    final index = destinations.indexWhere((item) => item.label == 'Profile');
    if (index >= 0) return shell.goBranch(index);
    final role = GoRouterState.of(context).matchedLocation.split('/')[1];
    context.push('/$role/profile');
  }

  @override
  Widget build(BuildContext context, WidgetRef ref) => Scaffold(
    appBar: AppBar(
      // Top-level tabs never show a back arrow; detail pages have their own bar.
      automaticallyImplyLeading: false,
      title: const Text(hospitalName, overflow: TextOverflow.ellipsis),
      actions: [
        const CheckInButton(),
        const ConnectionDot(),
        IconButton(
          tooltip: 'Notifications',
          onPressed: _openNotifications,
          icon: CountBadge(
            unreadBadgeProvider,
            child: const Icon(Icons.notifications_outlined),
          ),
        ),
        ProfileAvatar(onTap: () => _openProfile(context)),
        const SizedBox(width: 4),
      ],
    ),
    body: SafeArea(
      top: false,
      bottom: false,
      child: Column(
        children: [
          const PermissionBanner(),
          const ConnectionBanner(),
          Expanded(child: shell),
        ],
      ),
    ),
    // Pads itself above the Android system navigation.
    bottomNavigationBar: AppBottomNav(
      destinations: destinations,
      currentIndex: shell.currentIndex,
      onSelect: (index) =>
          shell.goBranch(index, initialLocation: index == shell.currentIndex),
    ),
  );
}
