import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import 'consult_api.dart';
import 'consult_draft.dart';
import 'history_visit.dart';
import '../../shared/widgets/empty_state.dart';
import '../../shared/widgets/error_card.dart';
import '../../shared/widgets/skeleton.dart';

typedef PastVisit = ({
  int visitId,
  String date,
  String? doctor,
  List<Json> prescriptions,
  List<Json> labOrders,
});

typedef _Patient = ({int patientId, int visitId});

/// Earlier visits this doctor may read, newest first. The server lists only
/// recent visits, so older ones come from their prescriptions and lab orders.
final historyProvider = FutureProvider.autoDispose
    .family<List<PastVisit>, _Patient>((ref, key) async {
      final api = ref.watch(consultApiProvider);
      final visits = await api.visits();
      final prescriptions = await api.patientPrescriptions(key.patientId);
      final orders = await api.patientLabOrders(key.patientId);
      final byId = {
        for (final visit in visits)
          if (visit['patientId'] == key.patientId) visit['id'] as int: visit,
      };
      final ids = {
        ...byId.keys,
        for (final row in [...prescriptions, ...orders]) row['visitId'] as int,
      }..remove(key.visitId);
      return [for (final id in ids) _past(id, byId[id], prescriptions, orders)]
        ..sort((a, b) => b.date.compareTo(a.date));
    });

PastVisit _past(int id, Json? visit, List<Json> allRx, List<Json> allOrders) {
  List<Json> of(List<Json> rows) =>
      rows.where((row) => row['visitId'] == id).toList();
  final prescriptions = of(allRx);
  final orders = of(allOrders);
  final rx = prescriptions.firstOrNull;
  return (
    visitId: id,
    date:
        (visit?['createdAt'] ?? rx?['createdAt'] ?? orders.first['orderedAt'])
            as String,
    doctor: (visit?['doctorName'] ?? rx?['doctorName']) as String?,
    prescriptions: prescriptions,
    labOrders: orders,
  );
}

Future<void> showHistory(BuildContext context, int patientId, int visitId) =>
    showModalBottomSheet<void>(
      context: context,
      isScrollControlled: true,
      useSafeArea: true,
      showDragHandle: true,
      builder: (_) => FractionallySizedBox(
        heightFactor: 0.85,
        child: _History((patientId: patientId, visitId: visitId)),
      ),
    );

class _History extends ConsumerWidget {
  const _History(this.patient);

  final _Patient patient;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final history = ref.watch(historyProvider(patient));
    return Column(
      children: [
        Text('Patient history', style: Theme.of(context).textTheme.titleMedium),
        const SizedBox(height: 8),
        Expanded(
          child: switch (history.value) {
            null when history.hasError => ErrorView(
              history.error!,
              onRetry: () => ref.invalidate(historyProvider(patient)),
            ),
            null => const SkeletonList(count: 3, padding: EdgeInsets.zero),
            [] => const EmptyState(
              icon: Icons.history,
              title: 'No earlier visits',
              message: 'This patient has no earlier visits with you.',
            ),
            final visits => ListView(
              children: [for (final visit in visits) HistoryVisit(visit)],
            ),
          },
        ),
      ],
    );
  }
}
