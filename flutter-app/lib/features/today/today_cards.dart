import 'package:material_ui/material_ui.dart';

import '../../shared/theme/tokens.dart';
import '../../shared/time.dart';
import '../../shared/widgets/app_card.dart';
import '../consult/consult_draft.dart';

/// Who has a drawer open, and for how long. Read-only.
class ShiftStatusCard extends StatelessWidget {
  const ShiftStatusCard(this.shifts, {super.key});

  final List<Json> shifts;

  @override
  Widget build(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
    return AppCard(
      padding: const EdgeInsets.all(AppSpace.lg),
      child: Row(
        spacing: AppSpace.md,
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Icon(
            shifts.isEmpty ? Icons.lock_clock_outlined : Icons.schedule,
            color: shifts.isEmpty ? scheme.onSurfaceVariant : scheme.primary,
          ),
          Expanded(
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              spacing: 4,
              children: [
                Text(
                  shifts.isEmpty ? 'No shift open' : 'Shift open',
                  style: AppText.rowTitle,
                ),
                for (final shift in shifts) Text(shiftLine(shift)),
              ],
            ),
          ),
        ],
      ),
    );
  }
}

/// "Morning · opened by sana · 3h 20m active (paused)".
String shiftLine(Json shift, {DateTime? now}) {
  final opened = parseServerTime(shift['openedAt'] as String);
  final type = (shift['shiftType'] as String);
  final label = type.isEmpty ? type : type[0].toUpperCase() + type.substring(1);
  final parts = [
    label,
    if (blankToNull(shift['openedBy']) case final who?) 'opened by $who',
    if (opened != null)
      '${_duration((now ?? DateTime.now()).difference(opened))} active',
  ];
  final paused = shift['status'] == 'paused' ? ' (paused)' : '';
  return '${parts.join(' · ')}$paused';
}

String _duration(Duration span) {
  final minutes = span.inMinutes < 0 ? 0 : span.inMinutes;
  final hours = minutes ~/ 60;
  return hours == 0 ? '${minutes}m' : '${hours}h ${minutes % 60}m';
}

/// A figure with a caption; tapping opens its read-only breakdown.
class StatTile extends StatelessWidget {
  const StatTile({
    super.key,
    required this.label,
    required this.value,
    required this.icon,
    this.caption,
    this.onTap,
  });

  final String label;
  final String value;
  final String? caption;
  final IconData icon;
  final VoidCallback? onTap;

  @override
  Widget build(BuildContext context) {
    final muted = Theme.of(context).colorScheme.onSurfaceVariant;
    return AppCard(
      onTap: onTap,
      semanticLabel: '$label $value',
      padding: const EdgeInsets.all(AppSpace.md),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        spacing: 4,
        children: [
          Row(
            children: [
              Icon(icon, size: 18, color: muted),
              const SizedBox(width: 6),
              Expanded(
                child: Text(label, style: AppText.label.copyWith(color: muted)),
              ),
              if (onTap != null)
                Icon(Icons.chevron_right, size: 18, color: muted),
            ],
          ),
          FittedBox(
            fit: BoxFit.scaleDown,
            alignment: Alignment.centerLeft,
            child: Text(
              value,
              style: AppText.title.copyWith(fontFeatures: AppText.tabular),
            ),
          ),
          if (caption != null)
            Text(caption!, style: AppText.caption.copyWith(color: muted)),
        ],
      ),
    );
  }
}

/// Two tiles per row, equal height.
class StatGrid extends StatelessWidget {
  const StatGrid(this.tiles, {super.key});

  final List<Widget> tiles;

  @override
  Widget build(BuildContext context) => Column(
    spacing: AppSpace.sm,
    children: [
      for (var i = 0; i < tiles.length; i += 2)
        IntrinsicHeight(
          child: Row(
            spacing: AppSpace.sm,
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: [
              Expanded(child: tiles[i]),
              Expanded(
                child: i + 1 < tiles.length ? tiles[i + 1] : const SizedBox(),
              ),
            ],
          ),
        ),
    ],
  );
}
