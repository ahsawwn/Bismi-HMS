import 'package:flutter/services.dart';
import 'package:material_ui/material_ui.dart';

import '../theme/app_theme.dart';

/// The app's card: 12dp radius, 1px border, no shadow. With [onTap] it
/// presses in to 0.98 for 100ms with a light haptic instead of a ripple.
class AppCard extends StatefulWidget {
  const AppCard({
    super.key,
    required this.child,
    this.onTap,
    this.padding = EdgeInsets.zero,
    this.color,
    this.borderColor,
    this.borderWidth = 1,
    this.semanticLabel,
  });

  final Widget child;
  final VoidCallback? onTap;
  final EdgeInsetsGeometry padding;
  final Color? color;
  final Color? borderColor;
  final double borderWidth;
  final String? semanticLabel;

  @override
  State<AppCard> createState() => _AppCardState();
}

class _AppCardState extends State<AppCard> {
  bool _down = false;

  void _press(bool down) {
    if (widget.onTap != null && _down != down) setState(() => _down = down);
  }

  void _tap() {
    HapticFeedback.lightImpact();
    widget.onTap?.call();
  }

  @override
  Widget build(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
    final card = DecoratedBox(
      decoration: BoxDecoration(
        color: widget.color ?? scheme.surfaceContainer,
        borderRadius: BorderRadius.circular(radiusCard),
        border: Border.all(
          color: widget.borderColor ?? scheme.outline,
          width: widget.borderWidth,
        ),
      ),
      child: ClipRRect(
        borderRadius: BorderRadius.circular(radiusCard),
        child: Stack(
          children: [
            Padding(padding: widget.padding, child: widget.child),
            // A faint wash while pressed, in place of the ripple.
            Positioned.fill(
              child: IgnorePointer(
                child: AnimatedOpacity(
                  opacity: _down ? 1 : 0,
                  duration: AppMotion.press,
                  child: ColoredBox(
                    color: scheme.onSurface.withValues(alpha: 0.04),
                  ),
                ),
              ),
            ),
          ],
        ),
      ),
    );
    if (widget.onTap == null) return card;
    return Semantics(
      button: true,
      label: widget.semanticLabel,
      child: GestureDetector(
        behavior: HitTestBehavior.opaque,
        onTapDown: (_) => _press(true),
        onTapUp: (_) => _press(false),
        onTapCancel: () => _press(false),
        onTap: _tap,
        child: AnimatedScale(
          scale: _down ? 0.98 : 1,
          duration: AppMotion.press,
          curve: Curves.easeOut,
          child: card,
        ),
      ),
    );
  }
}

/// "WAITING · 3" above a group of cards.
class SectionHeader extends StatelessWidget {
  const SectionHeader(this.title, {super.key, this.count, this.trailing});

  final String title;
  final int? count;
  final Widget? trailing;

  @override
  Widget build(BuildContext context) {
    final muted = Theme.of(context).colorScheme.onSurfaceVariant;
    return Padding(
      padding: const EdgeInsets.fromLTRB(4, AppSpace.sm, 4, 0),
      child: Row(
        children: [
          Expanded(
            child: Text(
              [title.toUpperCase(), ?count?.toString()].join(' · '),
              style: AppText.caption.copyWith(
                color: muted,
                fontWeight: FontWeight.w600,
                letterSpacing: 0.6,
                fontFeatures: AppText.tabular,
              ),
            ),
          ),
          ?trailing,
        ],
      ),
    );
  }
}

/// A small filled pill with a number, e.g. beside a page title.
class CountPill extends StatelessWidget {
  const CountPill(this.count, {super.key});

  final int count;

  @override
  Widget build(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
    return Container(
      constraints: const BoxConstraints(minWidth: 24),
      padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 2),
      decoration: BoxDecoration(
        color: scheme.secondaryContainer,
        borderRadius: BorderRadius.circular(radiusSmall),
      ),
      child: Text(
        '$count',
        textAlign: TextAlign.center,
        style: AppText.label.copyWith(
          color: scheme.onSecondaryContainer,
          fontWeight: FontWeight.w600,
          fontFeatures: AppText.tabular,
        ),
      ),
    );
  }
}
