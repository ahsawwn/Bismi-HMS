import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/models/user.dart';
import '../../shared/widgets/async_list.dart';
import '../auth/auth_controller.dart';
import '../auth/auth_state.dart';
import 'task_api.dart';
import 'task_card.dart';

/// Open for me (offers) · My Tasks (accepted) · Created (by me).
class TasksScreen extends ConsumerWidget {
  const TasksScreen({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final tasks = ref.watch(myTasksProvider);
    final isNurse = ref.watch(
      authProvider.select(
        (auth) => auth is SignedIn && auth.user.role == UserRole.nurse,
      ),
    );
    final counts = tasks.value;
    Widget list(TaskList which, String empty) => AsyncList<MyTasks>(
      value: tasks,
      onRefresh: () => ref.refresh(myTasksProvider.future),
      emptyIcon: Icons.task_alt_outlined,
      empty: (_) => empty,
      items: (data) => [
        for (final task in switch (which) {
          TaskList.open => data.open,
          TaskList.mine => data.mine,
          TaskList.created => data.created,
        })
          TaskCard(
            task,
            key: ValueKey(task['id']),
            list: which,
            isNurse: isNurse,
          ),
      ],
    );
    return DefaultTabController(
      length: 3,
      child: Column(
        children: [
          TabBar(
            tabs: [
              Tab(text: _label('Open for me', counts?.open.length)),
              Tab(text: _label('My Tasks', counts?.mine.length)),
              const Tab(text: 'Created'),
            ],
          ),
          Expanded(
            child: TabBarView(
              children: [
                list(TaskList.open, 'Nothing waiting. New tasks appear here.'),
                list(TaskList.mine, 'You have no tasks in hand.'),
                list(TaskList.created, 'You have not sent any tasks.'),
              ],
            ),
          ),
        ],
      ),
    );
  }

  static String _label(String text, int? count) =>
      count == null || count == 0 ? text : '$text ($count)';
}
