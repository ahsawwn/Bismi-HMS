import 'package:material_ui/material_ui.dart';

import '../theme/app_theme.dart';

/// A token label ("T-004"). [large] is the 48dp block that leads a queue card.
class TokenBadge extends StatelessWidget {
  const TokenBadge(this.label, {super.key, this.large = false});

  final String label;
  final bool large;

  @override
  Widget build(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
    final text = Text(
      label,
      maxLines: 1,
      textAlign: TextAlign.center,
      style: TextStyle(
        color: large ? scheme.primary : scheme.onSecondaryContainer,
        fontSize: large ? 15 : null,
        fontWeight: large ? FontWeight.w700 : FontWeight.w600,
        fontFeatures: AppText.tabular,
      ),
    );
    if (!large) {
      return Container(
        padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 6),
        decoration: BoxDecoration(
          color: scheme.secondaryContainer,
          borderRadius: BorderRadius.circular(radiusSmall),
        ),
        child: text,
      );
    }
    // A fixed height, or the centring would stretch it to the card's height.
    return Container(
      height: 48,
      constraints: const BoxConstraints(minWidth: 52),
      padding: const EdgeInsets.symmetric(horizontal: 6),
      alignment: Alignment.center,
      decoration: BoxDecoration(
        color: scheme.secondaryContainer,
        borderRadius: BorderRadius.circular(radiusInput),
      ),
      child: FittedBox(fit: BoxFit.scaleDown, child: text),
    );
  }
}
