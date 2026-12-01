import 'dart:convert';

import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_secure_storage/flutter_secure_storage.dart';

import 'consult_draft.dart';

/// Unfinished consults, encrypted on the phone, one per doctor and visit.
abstract class DraftStore {
  Future<ConsultDraft?> read(int doctorId, int visitId);
  Future<void> write(int doctorId, int visitId, ConsultDraft draft);
  Future<void> clear(int doctorId, int visitId);
}

class SecureDraftStore implements DraftStore {
  const SecureDraftStore([this._storage = const FlutterSecureStorage()]);

  final FlutterSecureStorage _storage;

  String _key(int doctorId, int visitId) =>
      'consult_draft_${doctorId}_$visitId';

  @override
  Future<ConsultDraft?> read(int doctorId, int visitId) async {
    final text = await _storage.read(key: _key(doctorId, visitId));
    if (text == null) return null;
    return ConsultDraft.fromJson(jsonDecode(text) as Json);
  }

  @override
  Future<void> write(int doctorId, int visitId, ConsultDraft draft) =>
      _storage.write(key: _key(doctorId, visitId), value: jsonEncode(draft));

  @override
  Future<void> clear(int doctorId, int visitId) =>
      _storage.delete(key: _key(doctorId, visitId));
}

final draftStoreProvider = Provider<DraftStore>(
  (ref) => const SecureDraftStore(),
);
