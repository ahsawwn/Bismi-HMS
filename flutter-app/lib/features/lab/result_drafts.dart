import 'dart:async';

import 'package:flutter/foundation.dart';

const autosaveDelay = Duration(seconds: 1);

class _Draft {
  _Draft(this.text);

  String text;
  Object? error;
  bool saving = false;
}

/// Typed results the server does not hold yet. Each is saved [autosaveDelay]
/// after its field is left.
class ResultDrafts extends ChangeNotifier {
  ResultDrafts({required this.save});

  final Future<void> Function(int itemId, String value) save;
  final _drafts = <int, _Draft>{};
  final _timers = <int, Timer>{};
  final _running = <int, Future<void>>{};
  final _held = <int>{};
  bool _disposed = false;

  bool get hasUnsaved => _drafts.isNotEmpty;
  String? textOf(int id) => _drafts[id]?.text;
  bool isSaving(int id) => _drafts[id]?.saving ?? false;
  Object? errorOf(int id) => _drafts[id]?.error;

  void edit(int id, String text, {required String saved}) {
    _timers.remove(id)?.cancel();
    final draft = _drafts[id];
    if (text.trim() == saved.trim() && !isSaving(id)) {
      _drafts.remove(id);
    } else if (draft == null) {
      _drafts[id] = _Draft(text);
    } else {
      draft
        ..text = text
        ..error = null;
    }
    _changed();
  }

  void focused(int id) => _timers.remove(id)?.cancel();

  void left(int id) {
    _timers.remove(id)?.cancel();
    if (_disposed || _held.contains(id) || !_drafts.containsKey(id)) return;
    _timers[id] = Timer(autosaveDelay, () => unawaited(saveNow(id)));
  }

  /// Keeps autosave away from a test that may be about to be refused: a saved
  /// result can no longer be refused.
  void hold(int id) {
    _held.add(id);
    _timers.remove(id)?.cancel();
  }

  void release(int id, {required bool discard}) {
    _held.remove(id);
    if (!discard) return left(id);
    _drafts.remove(id);
    _changed();
  }

  /// One save per test at a time; a later edit is saved after it.
  Future<void> saveNow(int id) {
    _timers.remove(id)?.cancel();
    return _running[id] ??= _run(id).whenComplete(() {
      _running.remove(id);
    });
  }

  /// True when nothing is left unsaved.
  Future<bool> flush() async {
    for (final id in _drafts.keys.toList()) {
      if (!_held.contains(id)) await saveNow(id);
    }
    return !hasUnsaved;
  }

  Future<void> _run(int id) async {
    while (true) {
      final draft = _drafts[id];
      if (draft == null) return;
      final text = draft.text;
      draft
        ..saving = true
        ..error = null;
      _changed();
      try {
        await save(id, text);
      } catch (error) {
        draft
          ..saving = false
          ..error = error;
        _changed();
        return;
      }
      draft.saving = false;
      if (draft.text != text) continue;
      _drafts.remove(id);
      _changed();
      return;
    }
  }

  void _changed() {
    if (!_disposed) notifyListeners();
  }

  @override
  void dispose() {
    _disposed = true;
    for (final timer in _timers.values) {
      timer.cancel();
    }
    super.dispose();
  }
}
