import 'dart:async';

import '../../shared/api/api_exception.dart';
import 'consult_api.dart';
import 'consult_draft.dart';
import 'draft_keeper.dart';
import 'order_attempt.dart';
import 'send_iv.dart';
import 'send_labs.dart';
import 'send_prescription.dart';

const _alreadyCompleted =
    'This consultation is already completed. Later changes were not saved.';

const autosaveDelay = Duration(seconds: 2);

/// A consult being written. Every change is kept on the phone; text is saved
/// to the server as a draft, everything else when the consult completes.
class ConsultController extends DraftKeeper {
  ConsultController({
    required this.api,
    required super.store,
    required super.doctorId,
    required super.visitId,
    required super.onFailure,
  });

  final ConsultApi api;

  Object? loadError;
  DateTime? lastSavedAt;
  Timer? _autosave;

  Future<void> load() async {
    loadError = null;
    notify();
    ConsultDraft? stored;
    try {
      stored = await store.read(doctorId, visitId);
    } catch (error) {
      onFailure(error);
    }
    draft = stored ?? ConsultDraft();
    try {
      final consultation = await api.consultation(visitId);
      final prescriptions = await api.prescriptions(visitId);
      completedAt = consultation?['completedAt'] as String?;
      if (completedAt != null && stored != null) {
        // It can't be changed any more: show the server's version.
        draft = ConsultDraft();
        await store.clear(doctorId, visitId);
        if (!stored.completing && stored.hasUnsent) {
          onFailure(const ConsultProblem(_alreadyCompleted));
        }
      }
      draft.mergeText(consultation);
      final mine = ownPrescription(prescriptions, doctorId);
      if (mergePrescription(draft, mine)) onFailure(prescriptionConflict);
      loaded = true;
    } catch (error) {
      // Offline with work on the phone: let the doctor carry on.
      loaded = stored != null && error is NetworkException;
      if (!loaded) loadError = error;
    }
    notify();
  }

  void scheduleAutosave() {
    _autosave?.cancel();
    _autosave = Timer(autosaveDelay, () => unawaited(saveDraft()));
  }

  /// True when the server has the text. The phone keeps it either way.
  Future<bool> saveDraft({bool manual = false}) => run(manual, () async {
    if (!isOpen) return;
    await persist();
    if (manual || draft.textDirty) await _saveText(complete: false);
  });

  /// True once the server has everything and the token is closed.
  Future<bool> complete() => run(true, () async {
    if (!isOpen) return;
    _autosave?.cancel();
    if (draft.problem case final problem?) throw ConsultProblem(problem);
    await persist();
    final current = await api.consultation(visitId);
    final done = current?['completedAt'] as String?;
    if (done == null) {
      await _saveText(complete: false);
      await sendPrescription(api, draft, doctorId, visitId);
      await sendLabs(api, draft, visitId, persist);
      await sendIv(api, draft, visitId, persist);
      draft.completing = true;
      await persist();
      await _saveText(complete: true);
    } else if (!draft.completing) {
      completedAt = done;
      throw const ConsultProblem(_alreadyCompleted);
    }
    finish();
    try {
      await store.clear(doctorId, visitId);
    } catch (error) {
      onFailure(error);
    }
  });

  Future<void> _saveText({required bool complete}) async {
    final sent = {...draft.text};
    await api.saveConsultation({
      'visitId': visitId,
      'doctorId': doctorId,
      ...sent,
      'complete': complete,
    });
    draft.base = sent;
    lastSavedAt = DateTime.now();
    if (!complete) await persist();
  }

  /// Keeps and sends what is unsaved, when leaving or going to background.
  void flush() {
    _autosave?.cancel();
    if (isOpen) unawaited(saveDraft());
  }

  @override
  void dispose() {
    flush();
    super.dispose();
  }
}
