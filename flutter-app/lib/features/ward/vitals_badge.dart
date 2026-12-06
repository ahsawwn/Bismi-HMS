import 'package:material_ui/material_ui.dart';

import '../../shared/theme/app_theme.dart';
import '../../shared/widgets/status_badge.dart';
import 'vitals_rules.dart';

/// "Last vitals: 3 h ago" — amber at 2-4 h, red over 4 h or never.
class VitalsBadge extends StatelessWidget {
  const VitalsBadge(this.lastVitalsAt, {super.key, this.compact = false});

  final String? lastVitalsAt;
  final bool compact;

  @override
  Widget build(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
    final color = switch (vitalsDue(lastVitalsAt)) {
      VitalsDue.ok => scheme.onSurfaceVariant,
      VitalsDue.soon => warningColor,
      VitalsDue.overdue => scheme.error,
    };
    final text = lastVitalsText(lastVitalsAt);
    return StatusBadge(compact ? text : 'Last vitals: $text', color: color);
  }
}
