import 'dart:async';
import 'dart:convert';

import 'package:dio/dio.dart';

import 'api_exception.dart';
import 'session_holder.dart';
import 'sse.dart';

const connectTimeout = Duration(seconds: 10);
const receiveTimeout = Duration(seconds: 30);

/// All calls to the hospital server. Paths omit the `/api` prefix.
class ApiClient {
  ApiClient({
    required String baseUrl,
    required this._session,
    required this._onReachable,
    HttpClientAdapter? adapter,
  }) : _dio = Dio(
         BaseOptions(
           // Empty until staff pick a server; dio rejects a bare path.
           baseUrl: baseUrl.isEmpty ? '' : '$baseUrl/api',
           connectTimeout: connectTimeout,
           receiveTimeout: receiveTimeout,
         ),
       ) {
    if (adapter != null) _dio.httpClientAdapter = adapter;
    _dio.interceptors.add(
      InterceptorsWrapper(onRequest: _attachToken, onError: _mapError),
    );
  }

  final Dio _dio;
  final SessionHolder _session;
  final void Function(bool reachable) _onReachable;

  Future<T> get<T>(String path, {Map<String, Object?>? query}) =>
      _unwrap(_dio.get<T>(path, queryParameters: query));

  Future<T> post<T>(String path, [Map<String, Object?> body = const {}]) =>
      _unwrap(_dio.post<T>(path, data: body));

  /// Raw bytes of a binary route (a saved PDF); errors map like [get].
  Future<List<int>> download(String path) => _unwrap(
    _dio.get<List<int>>(
      path,
      options: Options(
        responseType: ResponseType.bytes,
        receiveTimeout: const Duration(seconds: 90),
      ),
    ),
  );

  /// `GET /api/events`. Ends when the server closes the stream, and throws
  /// [NetworkException] when the connection drops or goes silent (the server
  /// sends a keep-alive every 15 seconds).
  Stream<SseEvent> events({String? token}) async* {
    final body = await _unwrap(
      _dio.get<ResponseBody>(
        '/events',
        queryParameters: {'token': ?token},
        options: Options(
          responseType: ResponseType.stream,
          headers: {'Accept': 'text/event-stream'},
        ),
      ),
    );
    try {
      yield* parseSse(body.stream.cast<List<int>>());
    } on ApiException {
      rethrow;
    } catch (_) {
      _onReachable(false);
      throw const NetworkException();
    }
  }

  void close() => _dio.close(force: true);

  Future<T> _unwrap<T>(Future<Response<T>> call) async {
    try {
      final response = await call;
      _onReachable(true);
      return response.data as T;
    } on DioException catch (error) {
      throw error.error ?? const NetworkException();
    }
  }

  void _attachToken(RequestOptions options, RequestInterceptorHandler next) {
    final token = _session.token;
    if (token != null) {
      options.headers['Authorization'] = 'Bearer $token';
      options.extra['token'] = token;
    }
    next.next(options);
  }

  Future<void> _mapError(
    DioException error,
    ErrorInterceptorHandler next,
  ) async {
    final response = error.response;
    if (response == null) {
      if (error.type != DioExceptionType.cancel) _onReachable(false);
      return next.next(error.copyWith(error: const NetworkException()));
    }
    _onReachable(true);
    final mapped = _apiException(response.statusCode, await _body(response));
    final token = error.requestOptions.extra['token'];
    if (mapped.isSessionExpired && token is String) {
      _session.reportExpired(token);
    }
    next.next(error.copyWith(error: mapped));
  }

  /// Streams and downloads carry their error body as bytes.
  Future<Object?> _body(Response<dynamic> response) async {
    final data = response.data;
    try {
      return switch (data) {
        ResponseBody() => jsonDecode(
          await utf8.decodeStream(data.stream.cast()),
        ),
        List<int>() => jsonDecode(utf8.decode(data)),
        _ => data,
      };
    } catch (_) {
      return null;
    }
  }

  ApiException _apiException(int? status, Object? body) {
    if (body case {'code': String code, 'message': String message}) {
      return ApiException(
        code,
        message,
        status: status,
        data: (body as Map)['data'],
        patientIds: [
          for (final id in body['patientIds'] as List? ?? const [])
            if (id is int) id,
        ],
      );
    }
    return ApiException(
      'HTTP_ERROR',
      'The server answered with an error ($status).',
      status: status,
    );
  }
}
