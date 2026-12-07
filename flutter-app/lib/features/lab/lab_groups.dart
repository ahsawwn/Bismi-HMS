import '../../shared/models/lab_order.dart';
import '../../shared/time.dart';

/// One visit's lab orders, oldest first.
class LabVisitGroup {
  LabVisitGroup(this.visitId, this.orders);

  final int visitId;
  final List<LabOrderSummary> orders;

  String get patientName => orders.first.patientName ?? 'Unknown patient';
  String get visitText =>
      visitLine(visitId, orders.first.tokenLabel, orders.first.doctorName);
  String get oldestAt => orders.first.orderedAt;

  /// Some order of the visit has a result or was opened at the bench.
  bool get started =>
      orders.any((order) => order.status == LabStatus.inProgress);
  int get testCount =>
      orders.fold(0, (total, order) => total + order.testCount);
}

bool isOpen(LabStatus status) =>
    status == LabStatus.ordered || status == LabStatus.inProgress;

/// Orders still to be done, grouped by visit, oldest first.
List<LabVisitGroup> pendingByVisit(List<LabOrderSummary> orders) {
  final groups = <int, LabVisitGroup>{};
  final sorted = orders.where((order) => isOpen(order.status)).toList()
    ..sort((a, b) {
      final byTime = a.orderedAt.compareTo(b.orderedAt);
      return byTime != 0 ? byTime : a.id.compareTo(b.id);
    });
  for (final order in sorted) {
    groups
        .putIfAbsent(order.visitId, () => LabVisitGroup(order.visitId, []))
        .orders
        .add(order);
  }
  return groups.values.toList(growable: false);
}

/// Orders finished on [today], newest first. Unlike `orderedAt`, the server
/// writes `completedAt` in the hospital's local time.
List<LabOrderSummary> completedOn(
  List<LabOrderSummary> orders,
  DateTime today,
) => [
  for (final order in orders)
    if (order.status == LabStatus.completed &&
        (order.completedAt ?? '').startsWith(isoDate(today)))
      order,
]..sort((a, b) => b.completedAt!.compareTo(a.completedAt!));

/// "14:05" from the server's local `completedAt`.
String localClock(String? stamp) =>
    stamp == null || stamp.length < 16 ? '' : stamp.substring(11, 16);

/// Refused, or holding a result. The server stamps `completedAt` even when a
/// result is cleared, and keeps a calculated value whose inputs went missing.
/// [value] is what is typed but not saved yet.
bool isSettled(LabItem item, {String? value}) {
  if (item.refusedAt != null) return true;
  final text = (value ?? item.resultValue ?? '').trim();
  return text.isNotEmpty && (!item.isCalculated || item.pendingInputs.isEmpty);
}

/// A result, once recorded, can no longer be refused.
bool canRefuse(LabItem item) =>
    item.refusedAt == null && item.completedAt == null;

/// "T-004 · Dr Ayesha · Visit #12"; a visit may have neither of the first two.
String visitLine(int visitId, String? tokenLabel, String? doctorName) =>
    [?tokenLabel, ?doctorName, 'Visit #$visitId'].join(' · ');

String testsText(int count) => count == 1 ? '1 test' : '$count tests';
