import 'dart:convert';

import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:shared_preferences/shared_preferences.dart';

import '../../app/providers.dart';
import '../../shared/api/api_client.dart';
import '../../shared/widgets/app_messages.dart';
import '../auth/auth_controller.dart';
import '../auth/auth_state.dart';
import 'call_context.dart';

const recentCallLimit = 5;

typedef RecentCall = ({CallTarget target, String message, int? visitId});

class CallStaffApi {
  const CallStaffApi(this._client);

  final ApiClient _client;

  /// Active colleagues, without the caller.
  Future<List<PersonTarget>> people() async => [
    for (final row in await _client.get<List<dynamic>>('/list_call_targets'))
      PersonTarget(
        row['id'] as int,
        '${row['fullName']} (${row['roleLabel']})',
      ),
  ];

  Future<void> send(CallTarget target, String message, {int? visitId}) =>
      switch (target) {
        PersonTarget(:final id) => _client.post<Object?>('/call_staff', {
          'input': {
            'targetUserId': id,
            'message': message,
            'visitId': visitId,
            'urgent': false,
          },
        }),
        RoleTarget(:final role, :final urgent) => _client.post<Object?>(
          '/call_role',
          {
            'input': {
              'role': role,
              'message': message,
              'visitId': visitId,
              'urgent': urgent,
            },
          },
        ),
      };
}

final callStaffApiProvider = Provider<CallStaffApi>(
  (ref) => CallStaffApi(ref.watch(apiClientProvider)),
);

final callPeopleProvider = FutureProvider.autoDispose<List<PersonTarget>>(
  (ref) => ref.watch(callStaffApiProvider).people(),
);

/// The last calls this login made on this phone, newest first.
class RecentCalls extends Notifier<List<RecentCall>> {
  SharedPreferences get _prefs => ref.read(sharedPreferencesProvider);

  String? get _key => switch (ref.read(authProvider)) {
    SignedIn(:final user) => 'call_staff.recent.${user.id}',
    _ => null,
  };

  @override
  List<RecentCall> build() {
    ref.watch(authProvider);
    final key = _key;
    final raw = key == null ? null : _prefs.getString(key);
    if (raw == null) return const [];
    try {
      return [
        for (final row in (jsonDecode(raw) as List).cast<Map>())
          if (CallTarget.fromJson(row['target']) case final target?)
            (
              target: target,
              message: row['message'] as String,
              visitId: row['visitId'] as int?,
            ),
      ];
    } on Object {
      return const [];
    }
  }

  Future<void> add(RecentCall call) async {
    final calls = [
      call,
      for (final old in state)
        if (old.target != call.target || old.message != call.message) old,
    ].take(recentCallLimit).toList(growable: false);
    state = calls;
    final key = _key;
    if (key == null) return;
    await _prefs.setString(
      key,
      jsonEncode([
        for (final call in calls)
          {
            'target': call.target.toJson(),
            'message': call.message,
            'visitId': call.visitId,
          },
      ]),
    );
  }
}

final recentCallsProvider = NotifierProvider<RecentCalls, List<RecentCall>>(
  RecentCalls.new,
);

/// Sends one call and remembers it for one-tap re-sending.
Future<bool> sendCall(WidgetRef ref, RecentCall call) async {
  try {
    await ref
        .read(callStaffApiProvider)
        .send(call.target, call.message, visitId: call.visitId);
  } catch (error) {
    showFailure(error);
    return false;
  }
  await ref.read(recentCallsProvider.notifier).add(call);
  showMessage(
    call.target.urgent
        ? 'Emergency call sent'
        : 'Call sent to ${call.target.label}',
  );
  return true;
}
