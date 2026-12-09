import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../../shared/theme/app_theme.dart';
import '../../../shared/widgets/app_card.dart';
import '../../../shared/widgets/async_list.dart';
import '../../consult/consult_draft.dart';
import 'catalog_admin_api.dart';
import 'lab_profile_edit_page.dart';

/// Every profile, active first. Bundle prices are set by an admin on the
/// desktop; lab logins never see them (the server leaves them out).
class LabProfilesList extends ConsumerWidget {
  const LabProfilesList({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    return AsyncList<List<Json>>(
      value: ref.watch(allLabProfilesProvider),
      onRefresh: () => ref.refresh(allLabProfilesProvider.future),
      emptyIcon: Icons.inventory_2_outlined,
      empty: (_) => 'No profiles yet. Tap New profile to bundle tests.',
      items: (profiles) {
        final sorted = [...profiles]
          ..sort((a, b) {
            final active =
                (b['active'] != false ? 1 : 0) - (a['active'] != false ? 1 : 0);
            return active != 0
                ? active
                : (a['name'] as String).compareTo(b['name'] as String);
          });
        return [for (final p in sorted) _ProfileCard(p)];
      },
    );
  }
}

class _ProfileCard extends StatelessWidget {
  const _ProfileCard(this.profile);

  final Json profile;

  @override
  Widget build(BuildContext context) {
    final muted = Theme.of(context).colorScheme.onSurfaceVariant;
    final count = profile['testCount'] as int? ?? 0;
    final details = [
      ?blankToNull(profile['code']),
      '$count test${count == 1 ? '' : 's'}',
      ?blankToNull(profile['sampleType']),
      if (profile['active'] == false) 'Inactive',
    ];
    return AppCard(
      padding: const EdgeInsets.all(AppSpace.lg),
      semanticLabel: profile['name'] as String,
      onTap: () => Navigator.of(context).push(
        MaterialPageRoute<void>(
          builder: (_) => LabProfileEditPage(profile: profile),
        ),
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        spacing: AppSpace.xs,
        children: [
          Text(profile['name'] as String, style: AppText.rowTitle),
          Text(
            details.join(' · '),
            style: TextStyle(color: muted, fontSize: 13),
          ),
          if (blankToNull(profile['description']) case final d?)
            Text(d, maxLines: 2, overflow: TextOverflow.ellipsis),
        ],
      ),
    );
  }
}
