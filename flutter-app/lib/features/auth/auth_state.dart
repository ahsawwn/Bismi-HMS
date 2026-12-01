import '../../shared/models/user.dart';

sealed class AuthState {
  const AuthState();
}

/// The stored session is being read and checked.
class AuthLoading extends AuthState {
  const AuthLoading();
}

class SignedOut extends AuthState {
  const SignedOut({this.expired = false});

  final bool expired;
}

class SignedIn extends AuthState {
  const SignedIn(this.user, {this.mustChangePassword = false});

  final User user;
  final bool mustChangePassword;
}
