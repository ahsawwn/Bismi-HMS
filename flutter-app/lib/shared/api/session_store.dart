import 'dart:convert';

import 'package:flutter_secure_storage/flutter_secure_storage.dart';

import '../models/user.dart';

typedef StoredSession = ({String token, User user});

abstract interface class SessionStore {
  Future<StoredSession?> read();
  Future<void> write(StoredSession session);
  Future<void> clear();
}

class SecureSessionStore implements SessionStore {
  SecureSessionStore([this._storage = const FlutterSecureStorage()]);

  static const tokenKey = 'session_token';
  static const userKey = 'session_user';

  final FlutterSecureStorage _storage;

  @override
  Future<StoredSession?> read() async {
    final token = await _storage.read(key: tokenKey);
    final user = await _storage.read(key: userKey);
    if (token == null || user == null) return null;
    return (
      token: token,
      user: User.fromJson(jsonDecode(user) as Map<String, dynamic>),
    );
  }

  @override
  Future<void> write(StoredSession session) async {
    await _storage.write(
      key: userKey,
      value: jsonEncode(session.user.toJson()),
    );
    await _storage.write(key: tokenKey, value: session.token);
  }

  @override
  Future<void> clear() async {
    await _storage.delete(key: tokenKey);
    await _storage.delete(key: userKey);
  }
}
