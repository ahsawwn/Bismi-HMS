import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';
import 'package:material_ui/material_ui.dart';

import '../../app/app.dart' show hospitalName;
import '../../features/attendance/check_in_button.dart';
import '../../features/notifications/notification_center_api.dart';
import '../../features/notifications/permission_banner.dart';
import 'connection_banner.dart';
import 'top_bar.dart';

class NavDestination {
  const NavDestination(this.label, this.icon, {this.badge});

  final String label;
  final IconData icon;

  /// How many things wait behind this tab.
  final Provider<int>? badge;
}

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

  void _openProfile() => _openTab((item) => item.label == 'Profile');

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
        ProfileAvatar(onTap: _openProfile),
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
    bottomNavigationBar: NavigationBar(
      selectedIndex: shell.currentIndex,
      onDestinationSelected: (index) =>
          shell.goBranch(index, initialLocation: index == shell.currentIndex),
      destinations: [
        for (final item in destinations)
          NavigationDestination(
            icon: CountBadge(item.badge, child: Icon(item.icon)),
            label: item.label,
          ),
      ],
    ),
  );
}

class CountBadge extends ConsumerWidget {
  const CountBadge(this.count, {super.key, required this.child});

  final Provider<int>? count;
  final Widget child;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final count = this.count;
    final value = count == null ? 0 : ref.watch(count);
    return Badge.count(count: value, isLabelVisible: value > 0, child: child);
  }
}
