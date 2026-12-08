import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../app/providers.dart';
import '../../shared/api/api_client.dart';
import '../../shared/api/polling.dart';
import '../consult/consult_draft.dart';

/// Staff tasks. Accept is first-come: the server runs one conditional UPDATE,
/// and a loser gets `TASK_ALREADY_TAKEN` (409).
class TaskApi {
  const TaskApi(this._client);

  final ApiClient _client;

  /// `{open, mine, created}`: offered to me, assigned to me, created by me.
  Future<MyTasks> myTasks() async =>
      MyTasks.fromJson(await _client.get<Json>('/list_my_tasks'));

  Future<Json> accept(int taskId) =>
      _client.post<Json>('/accept_task', {'taskId': taskId});

  Future<Json> start(int taskId) =>
      _client.post<Json>('/start_task', {'taskId': taskId});

  Future<Json> complete(int taskId, String? notes) =>
      _client.post<Json>('/complete_task', {'taskId': taskId, 'notes': notes});
}

class MyTasks {
  const MyTasks({
    required this.open,
    required this.mine,
    required this.created,
  });

  factory MyTasks.fromJson(Json json) {
    List<Json> rows(String key) =>
        (json[key] as List<dynamic>? ?? const []).cast<Json>();
    return MyTasks(
      open: rows('open'),
      mine: rows('mine'),
      created: rows('created'),
    );
  }

  final List<Json> open;
  final List<Json> mine;
  final List<Json> created;
}

final taskApiProvider = Provider<TaskApi>(
  (ref) => TaskApi(ref.watch(apiClientProvider)),
);

const _taskPoll = Duration(seconds: 20);

/// Refreshed every 20s while visible and on every SSE event.
final myTasksProvider = FutureProvider.autoDispose<MyTasks>((ref) {
  pollWhileVisible(ref, _taskPoll);
  return ref.watch(taskApiProvider).myTasks();
});

/// Badge on the Tasks tab: open offers plus my unfinished tasks.
final taskBadgeProvider = Provider.autoDispose<int>((ref) {
  final tasks = ref.watch(myTasksProvider).value;
  return tasks == null ? 0 : tasks.open.length + tasks.mine.length;
});
