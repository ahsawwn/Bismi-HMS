import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';
import 'package:material_ui/material_ui.dart';

import '../../app/app.dart' show hospitalName;
import '../../features/auth/auth_controller.dart';
import '../../features/notifications/permission_banner.dart';
import 'connection_banner.dart';

class NavDestination {
  const NavDestination(this.label, this.icon);

  final String label;
  final IconData icon;
}

class MainScaffold extends ConsumerWidget {
  const MainScaffold({
    super.key,
    required this.shell,
    required this.destinations,
  });

  final StatefulNavigationShell shell;
  final List<NavDestination> destinations;

  @override
  Widget build(BuildContext context, WidgetRef ref) => Scaffold(
    appBar: AppBar(
      title: const Text(hospitalName, overflow: TextOverflow.ellipsis),
      titleTextStyle: Theme.of(context).textTheme.titleMedium,
      actions: [
        const ConnectionDot(),
        IconButton(
          tooltip: 'Log out',
          onPressed: () => ref.read(authProvider.notifier).logout(),
          icon: const Icon(Icons.logout),
        ),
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
          NavigationDestination(icon: Icon(item.icon), label: item.label),
      ],
    ),
  );
}
