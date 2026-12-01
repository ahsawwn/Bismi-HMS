import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../app/providers.dart';
import '../../shared/api/api_client.dart';
import '../../shared/api/session_store.dart';
import '../../shared/models/user.dart';

typedef SessionCheck = ({User? user, bool mustChangePassword});

class AuthApi {
  const AuthApi(this._client);

  final ApiClient _client;

  Future<StoredSession> login(String username, String password) async {
    final body = await _client.post<Map<String, dynamic>>('/auth/login', {
      'input': {'username': username, 'password': password},
    });
    return (
      token: body['token'] as String,
      user: User.fromJson(body['user'] as Map<String, dynamic>),
    );
  }

  /// Who the stored token belongs to. The user is null once it is no longer
  /// valid; that is a 200, not a 401.
  Future<SessionCheck> session() async {
    final body = await _client.get<Map<String, dynamic>>('/auth/session');
    final user = body['currentUser'] as Map<String, dynamic>?;
    return (
      user: user == null ? null : User.fromJson(user),
      mustChangePassword: body['mustChangePassword'] as bool,
    );
  }

  Future<void> logout() => _client.post<Object?>('/auth/logout');
}

final authApiProvider = Provider<AuthApi>(
  (ref) => AuthApi(ref.watch(apiClientProvider)),
);
