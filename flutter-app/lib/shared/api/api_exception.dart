/// The server answered with an error (`{code, message}`).
class ApiException implements Exception {
  const ApiException(
    this.code,
    this.message, {
    this.status,
    this.data,
    this.patientIds = const [],
  });

  final String code;
  final String message;
  final int? status;

  /// Structured detail some refusals carry (the JSON `data` field).
  final Object? data;

  /// Records a patient-identity refusal names (`PHONE_IN_USE`: the phone's owners).
  final List<int> patientIds;

  /// The bearer token is no longer accepted. A wrong password is also a 401
  /// (`INVALID_CREDENTIALS`) and must not end the session.
  bool get isSessionExpired =>
      status == 401 && (code == 'SESSION_EXPIRED' || code == 'UNAUTHORIZED');

  @override
  String toString() => message;
}

/// The server could not be reached.
class NetworkException implements Exception {
  const NetworkException([
    this.message = "Can't reach the hospital server. Check the Wi-Fi.",
  ]);

  final String message;

  @override
  String toString() => message;
}

/// Text that is safe to show staff for any error.
String errorText(Object error) => switch (error) {
  ApiException(:final message) => message,
  NetworkException(:final message) => message,
  _ => 'Something went wrong. Please try again.',
};
