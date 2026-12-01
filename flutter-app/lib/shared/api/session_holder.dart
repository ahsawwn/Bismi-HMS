import 'dart:async';

/// The bearer token in memory, shared by the API client (which reads it) and
/// the auth controller (which owns it). Kept separate so neither provider
/// depends on the other.
class SessionHolder {
  String? token;

  final _expired = StreamController<String>.broadcast();

  /// Emits the rejected token.
  Stream<String> get expired => _expired.stream;

  /// Ignored when [rejected] is an older token, so a late 401 cannot end a
  /// newer session.
  void reportExpired(String rejected) {
    if (rejected == token && !_expired.isClosed) _expired.add(rejected);
  }

  void dispose() => _expired.close();
}
