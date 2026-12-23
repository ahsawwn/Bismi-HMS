import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../shared/api/api_exception.dart';
import '../../shared/models/lab_order.dart';
import 'lab_api.dart';
import 'lab_groups.dart';

/// One order. It is read again after each change, because a result can fill in
/// calculated tests.
class LabOrderController extends AsyncNotifier<LabOrder> {
  LabOrderController(this._id);

  final int _id;

  LabApi get _api => ref.read(labApiProvider);

  @override
  Future<LabOrder> build() => ref.watch(labApiProvider).order(_id);

  Future<void> record(int itemId, String value) async {
    final notes = (await future).items
        .firstWhere((item) => item.id == itemId)
        .resultNotes;
    final saved = await _api.recordResult(itemId, value, notes);
    if (!ref.mounted) return;
    final order = state.value;
    if (order != null) {
      state = AsyncData(
        order.copyWith(
          items: [
            for (final item in order.items) item.id == itemId ? saved : item,
          ],
        ),
      );
    }
    await _reread();
  }

  Future<void> refuse(int itemId, String reason) async {
    await _api.refuse(itemId, reason);
    await _reread();
  }

  /// Types a value over a calculated test's auto-computed result. [reason]
  /// must be at least 10 characters; the server rejects anything shorter.
  Future<void> overrideResult(int itemId, String value, String reason) async {
    final notes = (await future).items
        .firstWhere((item) => item.id == itemId)
        .resultNotes;
    final saved = await _api.recordResult(
      itemId,
      value,
      notes,
      manualOverride: true,
      manualReason: reason,
    );
    if (!ref.mounted) return;
    final order = state.value;
    if (order != null) {
      state = AsyncData(
        order.copyWith(
          items: [
            for (final item in order.items) item.id == itemId ? saved : item,
          ],
        ),
      );
    }
    await _reread();
  }

  /// Reverts an overridden item; the formula engine recomputes it next.
  Future<void> clearOverride(int itemId) async {
    await _api.clearOverride(itemId);
    await _reread();
  }

  /// Checks the server's own copy first: another lab machine may have
  /// cancelled the order or cleared a result since it was read here.
  Future<void> complete() async {
    final order = await _api.order(_id);
    if (!ref.mounted) return;
    state = AsyncData(order);
    if (!isOpen(order.status)) {
      throw ApiException(
        'LAB_ORDER_CLOSED',
        'This order is already ${order.status.name}.',
      );
    }
    if (!order.items.every(isSettled)) {
      throw const ApiException(
        'LAB_ORDER_INCOMPLETE',
        'Some tests still need a result or a refusal.',
      );
    }
    await _api.complete(_id);
    if (ref.mounted) ref.invalidate(labOrdersProvider);
  }

  /// Best effort: the change itself is already saved.
  Future<void> _reread() async {
    if (!ref.mounted) return;
    try {
      final order = await _api.order(_id);
      if (ref.mounted) state = AsyncData(order);
    } on Exception {
      // Pulling to refresh shows the rest.
    }
  }
}

final labOrderProvider = AsyncNotifierProvider.autoDispose
    .family<LabOrderController, LabOrder, int>(LabOrderController.new);
