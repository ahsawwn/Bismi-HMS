import 'package:bismi_staff/features/notifications/notification_event.dart';
import 'package:bismi_staff/features/tasks/task_api.dart';
import 'package:bismi_staff/features/tasks/task_card.dart';
import 'package:flutter_test/flutter_test.dart';

void main() {
  test('urgent tasks ring like urgent calls; normal tasks do not', () {
    const urgent = NotificationEvent(
      id: 1,
      kind: taskUrgentKind,
      title: '[Urgent] Clean Room 3',
      body: 'Spill',
    );
    const normal = NotificationEvent(
      id: 2,
      kind: 'task_broadcast',
      title: '[Normal] Clean Room 3',
      body: 'From Admin',
    );
    expect(urgent.rings, isTrue);
    expect(urgent.callerName, '[Urgent] Clean Room 3');
    expect(normal.rings, isFalse);
  });

  test('my tasks parse into three lists', () {
    final tasks = MyTasks.fromJson({
      'open': [
        {'id': 1},
      ],
      'mine': <Object>[],
      'created': [
        {'id': 2},
        {'id': 3},
      ],
    });
    expect(
      [tasks.open.length, tasks.mine.length, tasks.created.length],
      [1, 0, 2],
    );
  });

  test('context names the bed, ward and patient', () {
    expect(
      taskContext({
        'bedNumber': '12',
        'wardName': 'Ward A',
        'patientName': 'Fatima',
      }),
      'Bed 12 · Ward A · Patient: Fatima',
    );
    expect(taskContext({'patientName': 'Fatima'}), 'Patient: Fatima');
    expect(taskContext(const {}), isNull);
  });
}
