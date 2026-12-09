import 'package:material_ui/material_ui.dart';

import '../../../shared/theme/app_theme.dart';
import '../../consult/consult_draft.dart';
import 'lab_blood_api.dart';

/// Bag, group, expiry, verdict, who matched and the verification state.
class CrossMatchText extends StatelessWidget {
  const CrossMatchText(this.row, {super.key});

  final Json row;

  @override
  Widget build(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
    final ok = row['compatibility'] == 'compatible';
    final state = row['releasedAt'] != null
        ? 'Released'
        : row['verifiedByName'] != null
        ? 'Verified by ${row['verifiedByName']}'
        : 'Not verified';
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      spacing: 2,
      children: [
        Text('Bag ${row['bagNumber']}', style: AppText.rowTitle),
        Text(
          '${row['unitBloodGroup']} ${componentLabel(row['component'])} · '
          'exp ${row['expiryOn']}',
        ),
        Text(
          '${row['compatibility']} · ${(row['unitStatus'] as String).replaceAll('_', ' ')}',
          style: TextStyle(color: ok ? null : scheme.error),
        ),
        Text(
          'Matched by ${row['crossMatchedByName']} · $state',
          style: TextStyle(color: scheme.onSurfaceVariant, fontSize: 12),
        ),
      ],
    );
  }
}
