import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../app/providers.dart';

const serverUrlKey = 'server_url';
const defaultServerPort = 3777;

/// "192.168.1.10" or "192.168.1.10:3777" becomes an origin with a scheme and
/// the default port. Anything that is not a plain http(s) origin is null.
String? serverUrlFromInput(String input) {
  final trimmed = input.trim().replaceFirst(RegExp(r'/+$'), '');
  if (trimmed.isEmpty) return null;
  final hasScheme = RegExp('^https?://', caseSensitive: false);
  final uri = Uri.tryParse(
    hasScheme.hasMatch(trimmed) ? trimmed : 'http://$trimmed',
  );
  if (uri == null || !(uri.isScheme('http') || uri.isScheme('https'))) {
    return null;
  }
  if (uri.host.isEmpty || uri.path.isNotEmpty || uri.userInfo.isNotEmpty) {
    return null;
  }
  if (uri.hasQuery || uri.hasFragment) return null;
  if (!RegExp(r'^[A-Za-z0-9.\-:\[\]]+$').hasMatch(uri.host)) return null;
  final port = uri.hasPort
      ? uri.port
      : (uri.isScheme('http') ? defaultServerPort : null);
  return Uri(scheme: uri.scheme, host: uri.host, port: port).toString();
}

class ServerUrlNotifier extends Notifier<String?> {
  @override
  String? build() =>
      ref.watch(sharedPreferencesProvider).getString(serverUrlKey);

  Future<void> save(String url) async {
    await ref.read(sharedPreferencesProvider).setString(serverUrlKey, url);
    state = url;
  }

  Future<void> clear() async {
    await ref.read(sharedPreferencesProvider).remove(serverUrlKey);
    state = null;
  }
}

final serverUrlProvider = NotifierProvider<ServerUrlNotifier, String?>(
  ServerUrlNotifier.new,
);
