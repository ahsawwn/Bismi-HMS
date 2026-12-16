import 'package:bismi_staff/features/attendance/attendance_card.dart';
import 'package:bismi_staff/features/attendance/check_in_button.dart';
import 'package:bismi_staff/features/lab/lab_order_screen.dart';
import 'package:bismi_staff/features/notifications/alerts_controller.dart';
import 'package:bismi_staff/features/notifications/notification_tile.dart';
import 'package:bismi_staff/features/notifications/notifications_screen.dart';
import 'package:bismi_staff/features/print_approvals/print_approvals_screen.dart';
import 'package:bismi_staff/shared/models/app_notification.dart';
import 'package:bismi_staff/shared/time.dart';
import 'package:dio/dio.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';

import 'lab_support.dart';
import 'support.dart';

void main() {
  late FakeServer server;
  late ProviderContainer container;

  setUp(() => server = FakeServer());

  Future<void> show(WidgetTester tester, Widget screen) async {
    container = await testContainer(
      server: server,
      store: MemorySessionStore(),
    );
    await tester.pumpWidget(
      UncontrolledProviderScope(
        container: container,
        child: MaterialApp(
          scaffoldMessengerKey: scaffoldMessengerKey,
          home: screen,
        ),
      ),
    );
    await tester.pump(const Duration(milliseconds: 100));
    await tester.pump(const Duration(milliseconds: 100));
  }

  Future<void> settle(WidgetTester tester) async {
    for (var i = 0; i < 4; i++) {
      await tester.pump(const Duration(milliseconds: 250));
    }
  }

  Future<void> stop(WidgetTester tester) async {
    await tester.pumpWidget(const SizedBox());
    container.dispose();
    await tester.pump(const Duration(seconds: 10));
  }

  Iterable<RequestOptions> sent(String path) =>
      server.requests.where((request) => request.path == path);

  void order(List<Map<String, Object?>> items, {String status = 'ordered'}) {
    server.routes['/get_lab_order'] = (200, orderJson(items, status: status));
    server.routes['/list_lab_tests'] = (
      200,
      [
        {'id': 101, 'code': 'HB'},
      ],
    );
  }

  bool canComplete(WidgetTester tester) {
    final button = find.ancestor(
      of: find.text('Complete Order'),
      matching: find.byWidgetPredicate((widget) => widget is FilledButton),
    );
    return tester.widget<FilledButton>(button).onPressed != null;
  }

  const range = {'minValue': 13, 'maxValue': 17, 'unit': 'g/dL'};

  group('lab order', () {
    testWidgets('flags a result live, saves it and keeps the notes', (
      tester,
    ) async {
      final notes = {'referenceRange': range, 'resultNotes': 'Haemolysed'};
      order([itemJson(1, notes)]);
      await show(tester, const LabOrderScreen(orderId: 5));
      expect(find.text('Test 1 (HB)'), findsOneWidget);
      expect(find.text('Reference: 13 – 17 g/dL'), findsOneWidget);
      expect(canComplete(tester), isFalse);

      await tester.enterText(find.byType(TextField), '11');
      await tester.pump();
      expect(find.text('LOW'), findsOneWidget);
      await tester.enterText(find.byType(TextField), '18');
      await tester.pump();
      expect(find.text('HIGH'), findsOneWidget);
      expect(canComplete(tester), isTrue);

      final saved = itemJson(1, {
        ...notes,
        'resultValue': '18',
        'completedAt': 'x',
      });
      server.routes['/record_lab_result'] = (200, saved);
      order([saved]);
      FocusManager.instance.primaryFocus?.unfocus();
      await tester.pump();
      await tester.pump(const Duration(seconds: 1));
      await settle(tester);
      expect(sent('/record_lab_result').single.data, {
        'id': 1,
        'input': {'resultValue': '18', 'resultNotes': 'Haemolysed'},
      });
      expect(find.text('Refuse'), findsNothing);
      await stop(tester);
    });

    testWidgets('a calculated test waits for its inputs', (tester) async {
      order([
        itemJson(1, {
          'isCalculated': true,
          'pendingInputs': ['HDL', 'TG'],
        }),
      ]);
      await show(tester, const LabOrderScreen(orderId: 5));
      expect(find.text('Auto-computed'), findsOneWidget);
      expect(find.text('Waiting for: HDL, TG'), findsOneWidget);
      expect(find.byType(TextField), findsNothing);
      // Refusing is the only way to finish once an input was refused.
      expect(find.text('Refuse'), findsOneWidget);
      await stop(tester);
    });

    testWidgets('refusing needs a reason of five characters', (tester) async {
      order([itemJson(1)]);
      server.routes['/refuse_lab_item'] = (200, itemJson(1));
      await show(tester, const LabOrderScreen(orderId: 5));
      await tester.tap(find.text('Refuse'));
      await settle(tester);
      final action = find.widgetWithText(FilledButton, 'Refuse').last;
      await tester.enterText(find.byType(TextField).last, 'no  ');
      await tester.pump();
      expect(tester.widget<FilledButton>(action).onPressed, isNull);
      await tester.enterText(find.byType(TextField).last, 'Declined');
      await tester.pump();
      order([
        itemJson(1, {'refusedAt': 'x', 'refusedReason': 'Declined'}),
      ]);
      await tester.tap(action);
      await settle(tester);
      expect(sent('/refuse_lab_item').single.data, {
        'id': 1,
        'input': {'reason': 'Declined'},
      });
      expect(find.text('Refused: Declined'), findsOneWidget);
      expect(
        find.text('Test refused — charge voided if unpaid'),
        findsOneWidget,
      );
      expect(canComplete(tester), isTrue);
      await stop(tester);
    });

    testWidgets('completing a cancelled order is stopped', (tester) async {
      final done = [
        itemJson(1, {'resultValue': '5', 'completedAt': 'x'}),
      ];
      order(done);
      server.routes['/set_lab_order_status'] = (200, orderJson(done));
      await show(tester, const LabOrderScreen(orderId: 5));
      order(done, status: 'cancelled');
      await tester.tap(find.text('Complete Order'));
      await settle(tester);
      expect(find.text('This order is already cancelled.'), findsOneWidget);
      expect(sent('/set_lab_order_status'), isEmpty);
      await stop(tester);
    });

    testWidgets('a completed order is read-only', (tester) async {
      order([
        itemJson(1, {'resultValue': '5', 'completedAt': 'x'}),
      ], status: 'completed');
      server.routes['/request_print'] = (200, <String, Object?>{});
      await show(tester, const LabOrderScreen(orderId: 5));
      expect(find.byType(TextField), findsNothing);
      expect(find.text('Print Report'), findsNothing);
      await tester.tap(find.text('Send to reception'));
      await settle(tester);
      expect(sent('/request_print').single.data, {
        'input': {'visitId': 12, 'labOrderId': 5, 'kind': 'lab_report'},
      });
      await stop(tester);
    });

    testWidgets('a result that cannot be saved stays on screen', (
      tester,
    ) async {
      order([itemJson(1)]);
      await show(tester, const LabOrderScreen(orderId: 5));
      await tester.enterText(find.byType(TextField), '7');
      FocusManager.instance.primaryFocus?.unfocus();
      await tester.pump();
      await tester.pump(const Duration(seconds: 1));
      await settle(tester);
      expect(find.textContaining('Not saved.'), findsOneWidget);
      expect(find.text('7'), findsOneWidget);
      await stop(tester);
    });
  });

  testWidgets('hiding the keyboard saves the result', (tester) async {
    order([itemJson(1)]);
    server.routes['/record_lab_result'] = (200, itemJson(1));
    await show(tester, const LabOrderScreen(orderId: 5));
    await tester.enterText(find.byType(TextField), '7');
    tester.view.viewInsets = const FakeViewPadding(bottom: 600);
    addTearDown(tester.view.reset);
    await tester.pump();
    tester.view.viewInsets = FakeViewPadding.zero;
    await tester.pump();
    await tester.pump(const Duration(seconds: 1));
    await settle(tester);
    expect(sent('/record_lab_result'), hasLength(1));
    await stop(tester);
  });

  testWidgets('a print request is rejected with a reason', (tester) async {
    server.routes['/list_pending_print_requests'] = (
      200,
      [
        {
          'id': 3,
          'visitId': 12,
          'kind': 'packet',
          'requestedBy': 'desk',
          'createdAt': '2026-11-30 10:00:00',
          'patientName': 'Print Patient',
        },
      ],
    );
    server.routes['/reject_print_request'] = (200, <String, Object?>{});
    await show(tester, const Scaffold(body: PrintApprovalsScreen()));
    expect(find.text('Full Packet'), findsOneWidget);
    await tester.tap(find.text('Reject'));
    await settle(tester);
    await tester.enterText(find.byType(TextField), 'Recheck results');
    await tester.pump();
    await tester.tap(find.widgetWithText(FilledButton, 'Reject'));
    await settle(tester);
    expect(sent('/reject_print_request').single.data, {
      'id': 3,
      'input': {'reason': 'Recheck results'},
    });
    await stop(tester);
  });

  group('attendance', () {
    final record = {
      'id': 1,
      'userId': 1,
      'businessDate': '2026-12-01',
      'checkInAt': '2026-12-01 04:14:00',
      'checkOutAt': null,
    };
    Map<String, Object?> state({
      required bool checkedIn,
      bool qr = false,
      bool paused = false,
      int worked = 0,
      List<String> choices = const ['check_in'],
    }) => {
      'checkedIn': checkedIn,
      'paused': paused,
      'checkInAt': checkedIn ? '2026-12-01 04:14:00' : null,
      'shiftId': null,
      'shiftState': null,
      'worked': {'workedMinutes': worked, 'isCheckedIn': checkedIn},
      'choices': choices,
      'pendingOverride': null,
      'qrEnabled': qr,
    };

    testWidgets('QR off: check in, then on duty', (tester) async {
      server.routes['/get_my_attendance_state'] = (
        200,
        state(checkedIn: false),
      );
      server.routes['/check_in'] = (200, record);
      await show(tester, const Scaffold(body: CheckInButton()));
      server.routes['/get_my_attendance_state'] = (
        200,
        state(checkedIn: true, choices: ['pause', 'check_out']),
      );
      await tester.tap(find.text('Check In'));
      await settle(tester);
      expect(sent('/check_in'), hasLength(1));
      final since = clockText('2026-12-01 04:14:00');
      expect(find.text('On duty since\n$since'), findsOneWidget);
      await stop(tester);
    });

    testWidgets('QR on: worked time and scan actions on the card', (
      tester,
    ) async {
      server.routes['/get_my_attendance_state'] = (
        200,
        state(
          checkedIn: true,
          qr: true,
          worked: 492,
          choices: ['pause', 'check_out'],
        ),
      );
      await show(tester, const Scaffold(body: AttendanceCard()));
      expect(find.textContaining('Worked today: 8h 12m'), findsOneWidget);
      expect(find.text('Pause'), findsOneWidget);
      expect(find.text('End Shift'), findsOneWidget);
      expect(sent('/check_in'), isEmpty);
      await stop(tester);
    });

    testWidgets('QR off: a wrong OTP can be retried', (tester) async {
      server.routes['/get_my_attendance_state'] = (
        200,
        state(checkedIn: true, choices: ['pause', 'check_out']),
      );
      server.routes['/check_out'] = (
        400,
        {'code': 'OTP_INVALID', 'message': 'That code is wrong.'},
      );
      await show(tester, const Scaffold(body: AttendanceCard()));
      await tester.tap(find.text('End Shift'));
      await settle(tester);
      final submit = find.widgetWithText(TextButton, 'End shift');
      expect(tester.widget<TextButton>(submit).onPressed, isNull);
      await tester.enterText(find.byType(TextField), '123456');
      await tester.pump();
      await tester.tap(submit);
      await settle(tester);
      expect(find.text('That code is wrong.'), findsOneWidget);

      server.routes['/check_out'] = (
        409,
        {'code': 'NOT_CHECKED_IN', 'message': 'x'},
      );
      await tester.tap(submit);
      await settle(tester);
      expect(find.text("You haven't checked in today"), findsOneWidget);

      server.routes['/check_out'] = (200, record);
      await tester.tap(submit);
      await settle(tester);
      expect(find.byType(AlertDialog), findsNothing);
      expect(sent('/check_out').last.data, {
        'input': {'otpCode': '123456'},
      });
      await stop(tester);
    });
  });

  testWidgets('notifications: one is read by a tap, the rest together', (
    tester,
  ) async {
    Map<String, Object?> row(int id, String kind, String? readAt) => {
      'id': id,
      'kind': kind,
      'title': 'Title $id',
      'body': 'Body $id',
      'scheduledFor': '2026-12-01 04:00:00',
      'readAt': readAt,
    };
    server.routes['/notifications'] = (
      200,
      [
        row(9, 'staff_call', null),
        row(8, 'roster', null),
        row(7, 'roster', '2026-12-01 05:00:00'),
      ],
    );
    server.routes['/notifications/unread-count'] = (200, 2);
    server.routes['/notifications/9/read'] = (200, true);
    server.routes['/notifications/8/read'] = (200, true);
    await show(tester, const Scaffold(body: NotificationsScreen()));
    expect(find.text('2 unread'), findsOneWidget);
    expect(find.byIcon(Icons.circle), findsNWidgets(2));
    await tester.tap(find.text('Title 9'));
    await settle(tester);
    expect(find.byType(AlertDialog), findsOneWidget);
    expect(sent('/notifications/9/read'), hasLength(1));
    await tester.tap(find.text('Close'));
    await settle(tester);
    await tester.tap(find.text('Mark all as read'));
    await settle(tester);
    expect(sent('/notifications/8/read'), hasLength(1));
    expect(sent('/notifications/7/read'), isEmpty);
    await stop(tester);
  });

  test('a lab hand-off opens its order or the approvals', () {
    String? route(String kind, [Map<String, Object?>? payload]) =>
        notificationRoute(
          AppNotification.fromJson({
            'id': 1,
            'kind': kind,
            'title': 'T',
            'body': 'B',
            'scheduledFor': '2026-12-01 04:00:00',
            'payload': payload,
          }),
        );
    expect(route('lab_order_new', {'lab_order_id': 7}), '/lab/order/7');
    expect(route('print_request_pending'), '/lab/print-approvals');
    expect(route('lab_order_new'), isNull);
    expect(route('staff_call', {'lab_order_id': 7}), isNull);
    expect(
      route('lab_result_ready_for_doctor', {
        'visit_id': 3,
        'lab_order_id': 7,
        'patient_id': 12,
      }),
      '/doctor/patient/12?tab=labs',
    );
    expect(route('lab_result_ready_for_doctor', {'visit_id': 3}), isNull);
    expect(
      route('lab_critical_value', {
        'visit_id': 3,
        'lab_order_id': 7,
        'patient_id': 12,
        'lab_order_item_id': 99,
        'test_name': 'Potassium',
      }),
      '/doctor/patient/12?tab=labs',
    );
    expect(route('lab_critical_value', {'visit_id': 3}), isNull);
  });
}
