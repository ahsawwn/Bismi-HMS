import 'package:flutter/services.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../theme/app_theme.dart';

class NavDestination {
  const NavDestination(this.label, this.icon, this.selectedIcon, {this.badge});

  final String label;

  /// Outlined, while the tab is not open.
  final IconData icon;

  /// Filled, while it is.
  final IconData selectedIcon;

  /// How many things wait behind this tab.
  final Provider<int>? badge;
}

/// The bottom tab bar: 64dp plus the system navigation inset. The open tab
/// shows its filled icon and label in the primary colour; the rest are
/// outlined and muted. No pill indicator and no ripple.
class AppBottomNav extends StatelessWidget {
  const AppBottomNav({
    super.key,
    required this.destinations,
    required this.currentIndex,
    required this.onSelect,
  });

  final List<NavDestination> destinations;
  final int currentIndex;
  final ValueChanged<int> onSelect;

  @override
  Widget build(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
    return DecoratedBox(
      decoration: BoxDecoration(
        color: scheme.surfaceContainer,
        border: Border(top: BorderSide(color: scheme.outline)),
      ),
      child: SafeArea(
        top: false,
        child: SizedBox(
          height: 64,
          child: Row(
            children: [
              for (final (index, item) in destinations.indexed)
                Expanded(
                  child: _NavItem(
                    item,
                    selected: index == currentIndex,
                    onTap: () {
                      HapticFeedback.selectionClick();
                      onSelect(index);
                    },
                  ),
                ),
            ],
          ),
        ),
      ),
    );
  }
}

class _NavItem extends StatelessWidget {
  const _NavItem(this.item, {required this.selected, required this.onTap});

  final NavDestination item;
  final bool selected;
  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
    final color = selected ? scheme.primary : scheme.onSurfaceVariant;
    return Semantics(
      selected: selected,
      button: true,
      label: item.label,
      excludeSemantics: true,
      child: InkResponse(
        onTap: onTap,
        highlightShape: BoxShape.rectangle,
        containedInkWell: true,
        splashFactory: NoSplash.splashFactory,
        child: Column(
          mainAxisAlignment: MainAxisAlignment.center,
          spacing: 4,
          children: [
            CountBadge(
              item.badge,
              child: Icon(
                selected ? item.selectedIcon : item.icon,
                size: 24,
                color: color,
              ),
            ),
            Text(
              item.label,
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
              style: AppText.caption.copyWith(
                fontSize: 11.5,
                color: color,
                fontWeight: selected ? FontWeight.w600 : FontWeight.w500,
              ),
            ),
          ],
        ),
      ),
    );
  }
}

/// A red count over an icon; hidden at zero.
class CountBadge extends ConsumerWidget {
  const CountBadge(this.count, {super.key, required this.child});

  final Provider<int>? count;
  final Widget child;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final count = this.count;
    final value = count == null ? 0 : ref.watch(count);
    return Badge.count(
      count: value,
      isLabelVisible: value > 0,
      child: child,
    );
  }
}
