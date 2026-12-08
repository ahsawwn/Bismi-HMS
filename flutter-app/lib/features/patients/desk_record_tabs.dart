import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/money.dart';
import '../../shared/widgets/async_list.dart';
import '../consult/consult_draft.dart';
import 'desk_record_api.dart';
import 'record_sheets.dart';

const _tabular = TextStyle(fontFeatures: [FontFeature.tabularFigures()]);

/// Every charge with what was paid and what is owed. No collect button:
/// payments are taken at the desk.
class InvoicesTab extends ConsumerWidget {
  const InvoicesTab(this.patientId, {super.key});

  final int patientId;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final provider = patientChargesProvider(patientId);
    return AsyncList<List<Json>>(
      value: ref.watch(provider),
      onRefresh: () => ref.refresh(provider.future),
      empty: (_) => 'No charges.',
      header: (rows) {
        final owed = rows.fold<int>(
          0,
          (sum, row) => row['status'] == 'voided'
              ? sum
              : sum + (row['balancePaise'] as int),
        );
        return owed <= 0
            ? null
            : Card(
                child: ListTile(
                  leading: const Icon(Icons.account_balance_wallet_outlined),
                  title: const Text('Outstanding'),
                  trailing: Text(formatMoney(owed), style: _tabular),
                ),
              );
      },
      items: (rows) => [
        for (final row in rows)
          Card(
            child: ListTile(
              title: Text(row['description'] as String),
              subtitle: Text(
                [
                  row['businessDate'],
                  ?blankToNull(row['invoiceNumber']),
                  row['status'],
                  if ((row['balancePaise'] as int) > 0 &&
                      row['status'] != 'voided')
                    'owes ${formatMoney(row['balancePaise'] as int)}',
                ].join(' · '),
              ),
              trailing: Text(
                formatMoney(row['amountPaise'] as int),
                style: _tabular,
              ),
            ),
          ),
      ],
    );
  }
}

/// Pregnancies and ultrasound reports, read-only.
class ObstetricTab extends ConsumerWidget {
  const ObstetricTab(this.patientId, {super.key});

  final int patientId;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final pregnancies = patientPregnanciesProvider(patientId);
    final scans =
        ref.watch(patientUltrasoundsProvider(patientId)).value ?? const [];
    return AsyncList<List<Json>>(
      value: ref.watch(pregnancies),
      onRefresh: () {
        ref.invalidate(patientUltrasoundsProvider(patientId));
        return ref.refresh(pregnancies.future);
      },
      empty: (_) =>
          scans.isEmpty ? 'No obstetric records.' : 'No pregnancies recorded.',
      items: (rows) => [
        for (final row in rows) _pregnancy(context, row),
        for (final scan in scans)
          Card(
            child: ListTile(
              leading: const Icon(Icons.monitor_heart_outlined),
              title: Text('Ultrasound · ${scan['scanType']}'),
              subtitle: Text(
                [
                  blankToNull(scan['scanDate']) ?? dayOf(scan['createdAt']),
                  scan['signedAt'] == null ? 'draft' : 'signed',
                  ?blankToNull(scan['impression']),
                ].join(' · '),
                maxLines: 3,
                overflow: TextOverflow.ellipsis,
              ),
            ),
          ),
      ],
    );
  }

  Widget _pregnancy(BuildContext context, Json row) {
    final gestation = row['gestation'] as Json?;
    final highRisk = row['highRisk'] == true;
    return Card(
      child: ListTile(
        leading: Icon(
          highRisk ? Icons.warning_amber : Icons.pregnant_woman,
          color: highRisk ? Theme.of(context).colorScheme.error : null,
        ),
        title: Text('${row['obstetricCode']} · ${row['status']}'),
        subtitle: Text(
          [
            'LMP ${row['lmpDate']}',
            'EDD ${row['eddByScan'] ?? row['eddDate']}',
            if (gestation != null)
              '${gestation['weeks']}w ${gestation['days']}d',
            if (highRisk)
              'High risk: ${(row['highRiskReasons'] as List).join(', ')}',
          ].join(' · '),
        ),
      ),
    );
  }
}
