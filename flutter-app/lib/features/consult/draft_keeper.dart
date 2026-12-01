import 'dart:async';

import 'package:flutter/foundation.dart';

import 'consult_draft.dart';
import 'draft_store.dart';

/// Holds a draft, keeps every change on the phone and runs saves in order.
abstract class DraftKeeper extends ChangeNotifier {
  DraftKeeper({
    required this.store,
    required this.doctorId,
    required this.visitId,
    required this.onFailure,
  });

  final DraftStore store;
  final int doctorId;
  final int visitId;
  final void Function(Object error) onFailure;

  ConsultDraft draft = ConsultDraft();
  bool loaded = false;
  String? completedAt;

  /// Set while a button's own save runs; silent autosaves don't lock the form.
  bool busy = false;

  /// The last change reached the phone's storage.
  bool kept = false;

  Timer? _local;
  Future<void> _queue = Future.value();
  bool _finished = false, _disposed = false;

  bool get isOpen => loaded && !_finished && completedAt == null;

  void change(void Function(ConsultDraft draft) edit) {
    edit(draft);
    draft.completing = false;
    _local ??= Timer(const Duration(milliseconds: 300), () {
      _local = null;
      unawaited(persist());
    });
    notify();
  }

  Future<void> persist() async {
    if (!isOpen) return;
    try {
      await store.write(doctorId, visitId, draft);
      kept = true;
    } catch (error) {
      kept = false;
      onFailure(error);
    }
  }

  /// One at a time: a slow autosave must not land after "complete".
  Future<bool> run(bool manual, Future<void> Function() job) {
    final result = _queue.then((_) async {
      if (manual) busy = true;
      notify();
      try {
        await job();
        return true;
      } catch (error) {
        await persist();
        onFailure(error);
        return false;
      } finally {
        if (manual) busy = false;
        notify();
      }
    });
    _queue = result;
    return result;
  }

  /// Nothing may write the draft back once the consult is complete.
  void finish() {
    _finished = true;
    _local?.cancel();
  }

  void notify() {
    if (!_disposed) notifyListeners();
  }

  @override
  void dispose() {
    _local?.cancel();
    _disposed = true;
    super.dispose();
  }
}
