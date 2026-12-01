import '../../shared/models/lab_order.dart';

/// One visit's lab orders.
class LabVisitGroup {
  LabVisitGroup(this.visitId, this.orders);

  final int visitId;
  final List<LabOrderSummary> orders;

  String get patientName => orders.first.patientName ?? 'Unknown patient';
  int get testCount =>
      orders.fold(0, (total, order) => total + order.testCount);
}

/// Orders still to be done, grouped by visit, oldest first.
List<LabVisitGroup> pendingByVisit(List<LabOrderSummary> orders) {
  final pending = orders.where(
    (order) =>
        order.status == LabStatus.ordered ||
        order.status == LabStatus.inProgress,
  );
  final groups = <int, LabVisitGroup>{};
  final sorted = pending.toList()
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

/// Finished orders, newest first.
List<LabOrderSummary> completedOrders(List<LabOrderSummary> orders) =>
    orders.where((order) => order.status == LabStatus.completed).toList()
      ..sort((a, b) => (b.completedAt ?? '').compareTo(a.completedAt ?? ''));

String testsText(int count) => count == 1 ? '1 test' : '$count tests';
