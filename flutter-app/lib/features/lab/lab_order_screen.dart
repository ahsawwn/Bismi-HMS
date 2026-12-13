import 'dart:async';

import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../documents/patient_documents_page.dart';
import '../../shared/models/lab_order.dart';
import '../../shared/widgets/app_messages.dart';
import '../../shared/widgets/async_list.dart';
import '../../shared/widgets/confirm.dart';
import '../consult/section_card.dart' show closeKeyboard;
import '../vials/order_tubes_card.dart';
import 'lab_groups.dart';
import 'lab_item_card.dart';
import 'lab_order_actions.dart';
import 'lab_order_controller.dart';
import 'lab_order_header.dart';
import 'result_drafts.dart';

/// Result entry while the order is open, read-only afterwards.
class LabOrderScreen extends ConsumerStatefulWidget {
  const LabOrderScreen({super.key, required this.orderId});

  final int orderId;

  @override
  ConsumerState<LabOrderScreen> createState() => _LabOrderScreenState();
}

class _LabOrderScreenState extends ConsumerState<LabOrderScreen> {
  late final _drafts = ResultDrafts(save: _controller.record);
  late final AppLifecycleListener _lifecycle;
  bool _leaving = false;
  bool _keyboardOpen = false;

  LabOrderController get _controller =>
      ref.read(labOrderProvider(widget.orderId).notifier);

  @override
  void initState() {
    super.initState();
    _lifecycle = AppLifecycleListener(onHide: () => unawaited(_drafts.flush()));
  }

  /// Back hides the keyboard but leaves the field focused; that counts as
  /// leaving it, so that its result is saved.
  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    final open = MediaQuery.viewInsetsOf(context).bottom > 0;
    if (_keyboardOpen && !open) closeKeyboard();
    _keyboardOpen = open;
  }

  @override
  void dispose() {
    _lifecycle.dispose();
    _drafts.dispose();
    super.dispose();
  }

  Future<void> _leave() async {
    if (_leaving) return;
    _leaving = true;
    try {
      final saved = await _drafts.flush();
      if (!mounted) return;
      if (!saved) {
        final leave = await confirm(
          context,
          title: 'Leave without saving?',
          message: 'Some results could not be saved and will be lost.',
          action: 'Leave',
          destructive: true,
        );
        if (!leave || !mounted) return;
      }
      Navigator.of(context).pop();
    } finally {
      _leaving = false;
    }
  }

  Future<void> _complete() async {
    if (!await _drafts.flush()) {
      showMessage('Some results are not saved yet.');
      return;
    }
    try {
      await _controller.complete();
      showMessage('Order completed');
      if (mounted) Navigator.of(context).pop();
    } catch (error) {
      showFailure(error);
    }
  }

  @override
  Widget build(BuildContext context) {
    final provider = labOrderProvider(widget.orderId);
    final value = ref.watch(provider);
    return ListenableBuilder(
      listenable: _drafts,
      builder: (context, _) => PopScope(
        canPop: !_drafts.hasUnsaved,
        onPopInvokedWithResult: (didPop, _) {
          if (!didPop) unawaited(_leave());
        },
        child: Scaffold(
          appBar: AppBar(
            title: Text('Lab order #${widget.orderId}'),
            actions: [
              if (value.value?.patientId case final patientId?)
                PatientDocumentsButton(patientId, value.value?.patientName),
            ],
          ),
          body: AsyncList<LabOrder>(
            value: value,
            onRefresh: () => ref.refresh(provider.future),
            empty: (_) => 'This order has no tests.',
            items: (order) => [
              LabOrderHeader(order),
              OrderTubesCard(order.id),
              for (final item in order.items)
                LabItemCard(
                  key: ValueKey(item.id),
                  orderId: order.id,
                  item: item,
                  drafts: _drafts,
                  open: isOpen(order.status),
                ),
            ],
          ),
          bottomNavigationBar: switch (value.value) {
            final order? when isOpen(order.status) => CompleteOrderBar(
              ready: order.items.every(
                (item) => isSettled(item, value: _drafts.textOf(item.id)),
              ),
              onComplete: _complete,
            ),
            final order? when order.status == LabStatus.completed => ReportBar(
              order,
            ),
            _ => null,
          },
        ),
      ),
    );
  }
}
