import 'package:flutter_riverpod/flutter_riverpod.dart';

enum ConnectionStatus { unknown, online, offline }

/// Set by the API client after every call: any HTTP answer means online.
class ConnectionStatusNotifier extends Notifier<ConnectionStatus> {
  @override
  ConnectionStatus build() => ConnectionStatus.unknown;

  void report(bool reachable) {
    state = reachable ? ConnectionStatus.online : ConnectionStatus.offline;
  }
}

final connectionStatusProvider =
    NotifierProvider<ConnectionStatusNotifier, ConnectionStatus>(
      ConnectionStatusNotifier.new,
    );
