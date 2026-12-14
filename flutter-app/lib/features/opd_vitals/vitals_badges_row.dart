import 'package:material_ui/material_ui.dart';

import '../../shared/theme/app_theme.dart';
import 'opd_vitals_rules.dart';

/// Amber (informational) / red (urgent-looking) abnormal-vitals chips.
/// Advisory only — never blocks anything the doctor does.
class VitalsBadgesRow extends StatelessWidget {
  const VitalsBadgesRow({super.key, required this.badges});

  final List<VitalsBadge> badges;

  @override
  Widget build(BuildContext context) {
    if (badges.isEmpty) return const SizedBox.shrink();
    return Wrap(
      spacing: 6,
      runSpacing: 6,
      children: [
        for (final badge in badges)
          Chip(
            label: Text(badge.label),
            labelStyle: const TextStyle(
              color: Colors.white,
              fontWeight: FontWeight.w600,
            ),
            backgroundColor: badge.critical ? StatusTone.danger : StatusTone.warning,
            side: BorderSide.none,
            visualDensity: VisualDensity.compact,
            padding: const EdgeInsets.symmetric(horizontal: 4),
          ),
      ],
    );
  }
}
