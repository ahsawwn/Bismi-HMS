import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/widgets/app_messages.dart';
import '../auth/auth_controller.dart';
import '../auth/auth_state.dart';
import '../opd_vitals/opd_vitals_api.dart';
import '../queue/queue_api.dart';
import 'action_bar.dart';
import 'consult_api.dart';
import 'consult_controller.dart';
import 'consult_form.dart';
import 'draft_store.dart';
import 'order_attempt.dart';
import 'section_card.dart';
import '../../shared/widgets/error_card.dart';
import '../../shared/widgets/skeleton.dart';

class ConsultEditor extends ConsumerStatefulWidget {
  const ConsultEditor({
    super.key,
    required this.visitId,
    required this.tokenLabel,
  });

  final int visitId;
  final String tokenLabel;

  @override
  ConsumerState<ConsultEditor> createState() => _ConsultEditorState();
}

class _ConsultEditorState extends ConsumerState<ConsultEditor> {
  late final ConsultController _consult;
  late final AppLifecycleListener _lifecycle;

  @override
  void initState() {
    super.initState();
    _consult = ConsultController(
      api: ref.read(consultApiProvider),
      store: ref.read(draftStoreProvider),
      // Only a signed-in doctor with a profile has a token to open this from.
      doctorId: (ref.read(authProvider) as SignedIn).user.doctorId!,
      visitId: widget.visitId,
      onFailure: _failed,
    )..load();
    _lifecycle = AppLifecycleListener(onHide: _consult.flush);
  }

  void _failed(Object error) => error is ConsultProblem
      ? showMessage(error.message)
      : showFailure(
          error,
          saving: _consult.kept,
          username: switch (ref.read(authProvider)) {
            SignedIn(:final user) => user.username,
            _ => null,
          },
        );

  @override
  void dispose() {
    _lifecycle.dispose();
    _consult.dispose();
    super.dispose();
  }

  Future<void> _saveDraft() async {
    closeKeyboard();
    if (await _consult.saveDraft(manual: true)) showMessage('Draft saved');
  }

  Future<void> _complete() async {
    closeKeyboard();
    // Phones do not print: the patient collects the IV slip from reception.
    final ivOrdered = _consult.draft.iv != null;
    final done = await _consult.complete();
    if (done) {
      showMessage(
        ivOrdered
            ? 'Consult complete · Print IV slip at reception · ${widget.tokenLabel}'
            : 'Consult complete · ${widget.tokenLabel}',
      );
    }
    if (!mounted) return;
    // Orders may have gone through even when completing did not.
    ref
      ..invalidate(visitLabOrdersProvider(widget.visitId))
      ..invalidate(visitIvOrdersProvider(widget.visitId));
    if (!done) return;
    ref.invalidate(doctorQueueProvider);
    context.go('/doctor/queue');
  }

  /// Mirrors the desktop's gate in ConsultationDialog.tsx: an OPD/walk-in-lab
  /// visit with `vitals.opd_required` on and no recorded vital disables
  /// Complete (never hidden — Request/Record stay available either way).
  String? _completeDisabledReason() {
    final visit = ref.watch(visitProvider(widget.visitId)).value;
    final visitType = visit?['visitType'] as String? ?? 'opd';
    if (!const ['opd', 'walkin_lab'].contains(visitType)) return null;
    final requirement = ref.watch(opdVitalsRequirementProvider).value;
    if (requirement?['opdRequired'] != true) return null;
    final vitals = ref.watch(visitVitalsProvider(widget.visitId)).value;
    if (vitals == null || vitals.isNotEmpty) return null;
    return 'Record vitals first (or ask the nurse)';
  }

  @override
  Widget build(BuildContext context) => ListenableBuilder(
    listenable: _consult,
    builder: (context, _) {
      if (_consult.loadError case final error?) {
        return ErrorView(error, onRetry: _consult.load);
      }
      if (!_consult.loaded) {
        return const SkeletonList(count: 4);
      }
      return Column(
        children: [
          // Rebuilt when another device's changes replace what is shown.
          Expanded(
            child: ConsultForm(
              _consult,
              key: ValueKey(_consult.completedAt),
              tokenLabel: widget.tokenLabel,
            ),
          ),
          if (_consult.completedAt == null)
            ConsultActionBar(
              _consult,
              onSaveDraft: _saveDraft,
              onComplete: _complete,
              completeDisabledReason: _completeDisabledReason(),
            ),
        ],
      );
    },
  );
}
