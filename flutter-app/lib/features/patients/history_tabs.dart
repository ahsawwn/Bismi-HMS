import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/widgets/async_list.dart';
import '../consult/consult_draft.dart';
import 'patients_api.dart';
import 'record_sheets.dart';

/// One tab's rows, newest first as the server sends them.
class _RecordList extends ConsumerWidget {
  const _RecordList({
    required this.provider,
    required this.empty,
    required this.tile,
  });

  final FutureProvider<List<Json>> provider;
  final String empty;
  final Widget Function(BuildContext context, Json row) tile;

  @override
  Widget build(BuildContext context, WidgetRef ref) => AsyncList<List<Json>>(
    value: ref.watch(provider),
    onRefresh: () => ref.refresh(provider.future),
    empty: (_) => empty,
    items: (rows) => [for (final row in rows) tile(context, row)],
  );
}

class VisitsTab extends StatelessWidget {
  const VisitsTab(this.patientId, {super.key});

  final int patientId;

  @override
  Widget build(BuildContext context) => _RecordList(
    provider: patientVisitsProvider(patientId),
    empty: 'No visits.',
    tile: (context, visit) => Card(
      child: ListTile(
        title: Text(
          [
            visit['businessDate'] ?? dayOf(visit['createdAt']),
            ?blankToNull(visit['doctorName']),
          ].join(' · '),
        ),
        subtitle: Text(
          [
            ?blankToNull(visit['tokenLabel']),
            visit['status'],
            ?blankToNull(visit['chiefComplaint']),
          ].join(' · '),
        ),
        trailing: const Icon(Icons.chevron_right),
        onTap: () => showConsultSheet(context, visit),
      ),
    ),
  );
}

class PrescriptionsTab extends StatelessWidget {
  const PrescriptionsTab(this.patientId, {super.key});

  final int patientId;

  @override
  Widget build(BuildContext context) => _RecordList(
    provider: patientPrescriptionsProvider(patientId),
    empty: 'No prescriptions.',
    tile: (context, rx) {
      final items = (rx['items'] as List).cast<Json>();
      return Card(
        child: ListTile(
          title: Text(
            [
              dayOf(rx['createdAt']),
              ?blankToNull(rx['doctorName']),
            ].join(' · '),
          ),
          subtitle: Text(
            items.map((item) => item['medicineName']).join(', '),
            maxLines: 2,
            overflow: TextOverflow.ellipsis,
          ),
          trailing: const Icon(Icons.chevron_right),
          onTap: () => showPrescriptionSheet(context, rx),
        ),
      );
    },
  );
}

class LabsTab extends StatelessWidget {
  const LabsTab(this.patientId, {super.key});

  final int patientId;

  @override
  Widget build(BuildContext context) => _RecordList(
    provider: patientLabOrdersProvider(patientId),
    empty: 'No lab orders.',
    tile: (context, order) {
      final items = (order['items'] as List).cast<Json>();
      return Card(
        child: ListTile(
          title: Text([dayOf(order['orderedAt']), order['status']].join(' · ')),
          subtitle: Text(
            items.map((item) => item['testName']).join(', '),
            maxLines: 2,
            overflow: TextOverflow.ellipsis,
          ),
          trailing: const Icon(Icons.chevron_right),
          onTap: () => showLabSheet(context, order),
        ),
      );
    },
  );
}

class IvsTab extends StatelessWidget {
  const IvsTab(this.patientId, {super.key});

  final int patientId;

  @override
  Widget build(BuildContext context) => _RecordList(
    provider: patientIvOrdersProvider(patientId),
    empty: 'No IV orders.',
    tile: (context, iv) => Card(
      child: ListTile(
        title: Text(iv['medicineName'] as String),
        subtitle: Text(
          [
            dayOf(iv['createdAt']),
            ?blankToNull(iv['doctorName']),
            ?blankToNull(iv['dosage']),
            ?blankToNull(iv['frequency']),
            ?blankToNull(iv['reason']),
          ].join(' · '),
        ),
      ),
    ),
  );
}
