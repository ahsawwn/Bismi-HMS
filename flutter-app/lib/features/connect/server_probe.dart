import 'package:dio/dio.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

typedef ServerProbe = Future<bool> Function(String url);

/// True when a Bismi server answers at [url]: the public
/// `GET /api/auth/status`, whose body is exactly `{"ok":true}`.
Future<bool> probeServer(String url) async {
  final dio = Dio(
    BaseOptions(
      connectTimeout: const Duration(seconds: 10),
      receiveTimeout: const Duration(seconds: 10),
    ),
  );
  try {
    final response = await dio.get<Object?>('$url/api/auth/status');
    final body = response.data;
    return body is Map && body.length == 1 && body['ok'] == true;
  } on DioException {
    return false;
  } finally {
    dio.close(force: true);
  }
}

final serverProbeProvider = Provider<ServerProbe>((ref) => probeServer);
