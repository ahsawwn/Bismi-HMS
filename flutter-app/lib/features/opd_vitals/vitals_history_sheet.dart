import 'package:material_ui/material_ui.dart';

import '../../shared/time.dart';
import '../consult/consult_draft.dart';
import 'opd_vitals_rules.dart';
import 'vitals_badges_row.dart';

/// Every reading in a list (one visit's, or a patient's — the caller filters),
/// newest first as the server sends them.
Future<void> showVitalsHistorySheet(
  BuildContext context,
  List<Json> readings, [
  Json? thresholds,
]) => showModalBottomSheet<void>(
  context: context,
  isScrollControlled: true,
  builder: (context) => DraggableScrollableSheet(
    expand: false,
    initialChildSize: 0.6,
    builder: (context, scrollController) => SafeArea(
      child: ListView.separated(
        controller: scrollController,
        padding: const EdgeInsets.all(16),
        itemCount: readings.length,
        separatorBuilder: (_, _) => const Divider(height: 24),
        itemBuilder: (context, index) {
          final reading = readings[index];
          final badges = thresholds == null
              ? const <VitalsBadge>[]
              : vitalsBadges(reading, thresholds);
          return Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            spacing: 6,
            children: [
              Text(
                dateClockText(reading['recordedAt'] as String),
                style: Theme.of(context).textTheme.titleSmall,
              ),
              Text(vitalsSummary(reading)),
              VitalsBadgesRow(badges: badges),
              Text(
                'Recorded by ${reading['recordedByName']}',
                style: TextStyle(
                  color: Theme.of(context).colorScheme.onSurfaceVariant,
                ),
              ),
            ],
          );
        },
      ),
    ),
  ),
);
