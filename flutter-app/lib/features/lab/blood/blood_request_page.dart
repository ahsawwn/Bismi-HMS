import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../../shared/theme/app_theme.dart';
import '../../../shared/widgets/app_card.dart';
import '../../../shared/widgets/app_messages.dart';
import '../../../shared/widgets/async_list.dart';
import '../../../shared/widgets/confirm.dart';
import '../../auth/auth_controller.dart';
import '../../auth/auth_state.dart';
import '../../consult/consult_draft.dart';
import 'cross_match_text.dart';
import 'issue_units_sheet.dart';
import 'lab_blood_api.dart';
import 'match_units_sheet.dart';

/// One request: its cross-matches with Verify (a different lab user than
/// the one who matched), plus Match units and Issue.
class BloodRequestPage extends ConsumerWidget {
  const BloodRequestPage({super.key, required this.request});

  final Json request;

  Future<void> _verify(BuildContext context, WidgetRef ref, Json row) async {
    final yes = await confirm(
      context,
      title: 'Verify bag ${row['bagNumber']}?',
      message:
          'You confirm the cross-match of ${row['unitBloodGroup']} '
          '${componentLabel(row['component'])} for ${row['patientBloodGroup']}.',
      action: 'Verify',
    );
    if (!yes) return;
    try {
      await ref.read(labBloodApiProvider).verify(row['id'] as int);
      refreshBlood(ref, request['id'] as int);
      showMessage('Cross-match verified');
    } catch (error) {
      showFailure(error);
    }
  }

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final id = request['id'] as int;
    final me = ref.watch(
      authProvider.select((a) => a is SignedIn ? a.user.id : null),
    );
    final settings = ref.watch(bloodDashboardProvider).value?['settings'];
    final needsVerify = settings?['requireSecondVerification'] != false;
    final rows = ref.watch(requestCrossMatchesProvider(id));
    final live = [
      for (final r in rows.value ?? const <Json>[])
        if (r['releasedAt'] == null) r,
    ];
    final remaining = (request['unitsRequested'] as int) - live.length;
    final issuable = [
      for (final r in live)
        if (r['unitStatus'] == 'crossmatched' &&
            r['compatibility'] == 'compatible' &&
            (!needsVerify || r['verifiedAt'] != null))
          r,
    ];
    final canMatch =
        remaining > 0 && {'pending', 'matched'}.contains(request['status']);
    return Scaffold(
      appBar: AppBar(title: Text(request['patientName'] as String)),
      body: AsyncList<List<Json>>(
        value: rows,
        onRefresh: () => ref.refresh(requestCrossMatchesProvider(id).future),
        emptyIcon: Icons.bloodtype_outlined,
        header: (_) => Text(
          '${request['unitsRequested']} × ${componentLabel(request['component'])}'
          ' · patient ${request['patientBloodGroup'] ?? 'group unknown'}'
          '${blankToNull(request['indication']) == null ? '' : '\n${request['indication']}'}',
          style: AppText.subtitle,
        ),
        empty: (_) => 'No units cross-matched yet.',
        items: (all) => [
          SectionHeader('Cross-matches', count: all.length),
          for (final row in all)
            AppCard(
              padding: const EdgeInsets.all(AppSpace.lg),
              child: Row(
                children: [
                  Expanded(child: CrossMatchText(row)),
                  if (needsVerify &&
                      row['verifiedAt'] == null &&
                      row['releasedAt'] == null &&
                      row['compatibility'] == 'compatible' &&
                      row['unitStatus'] == 'crossmatched' &&
                      row['crossMatchedBy'] != me)
                    OutlinedButton(
                      onPressed: () => _verify(context, ref, row),
                      child: const Text('Verify'),
                    ),
                ],
              ),
            ),
        ],
      ),
      bottomNavigationBar: SafeArea(
        child: Padding(
          padding: const EdgeInsets.all(AppSpace.md),
          child: Row(
            spacing: AppSpace.md,
            children: [
              Expanded(
                child: OutlinedButton(
                  onPressed: canMatch
                      ? () => showMatchUnitsSheet(context, request, remaining)
                      : null,
                  child: Text('Match units ($remaining left)'),
                ),
              ),
              Expanded(
                child: FilledButton(
                  onPressed: issuable.isEmpty
                      ? null
                      : () => showIssueUnitsSheet(context, request, issuable),
                  child: Text('Issue (${issuable.length})'),
                ),
              ),
            ],
          ),
        ),
      ),
    );
  }
}
