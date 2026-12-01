import 'package:bismi_staff/features/lab/lab_groups.dart';
import 'package:bismi_staff/features/lab/lab_range.dart';
import 'package:bismi_staff/features/lab/result_drafts.dart';
import 'package:bismi_staff/shared/models/lab_order.dart';
import 'package:flutter_test/flutter_test.dart';

import 'lab_support.dart';

void main() {
  LabItem item(Map<String, Object?> over) =>
      LabItem.fromJson(itemJson(1, over));

  group('ranges', () {
    const range = LabRange(minValue: 13, maxValue: 17.5, unit: 'g/dL');

    test('classify against the inclusive range', () {
      expect(classifyResult('12.9', range), ResultFlag.low);
      expect(classifyResult('13', range), ResultFlag.normal);
      expect(classifyResult(' 17.5 ', range), ResultFlag.normal);
      expect(classifyResult('17.6', range), ResultFlag.high);
      expect(classifyResult('', range), isNull);
      expect(classifyResult('<13', range), isNull);
      expect(classifyResult('5', const LabRange(textRange: 'x')), isNull);
      expect(classifyResult('5', null), isNull);
    });

    test('format like the desktop app', () {
      expect(formatRange(range), '13 – 17.5 g/dL');
      expect(formatRange(const LabRange(maxValue: 200)), '< 200');
      expect(formatRange(const LabRange(minValue: 40)), '> 40');
      expect(
        formatRange(const LabRange(textRange: 'Nil|Trace')),
        'Nil / Trace',
      );
    });

    test('choices come from the text range', () {
      List<String> options(String type, [String? text]) => textOptions(
        item({
          'resultType': type,
          'referenceRange': {'textRange': text},
        }),
      );
      expect(options('positive_negative'), ['Positive', 'Negative']);
      expect(options('text', 'Nil|Trace, few'), ['Nil', 'Trace, few']);
      expect(options('text', 'Clear/Turbid'), ['Clear', 'Turbid']);
      expect(options('text'), isEmpty);
      expect(options('numeric', 'a|b'), isEmpty);
    });
  });

  group('settled', () {
    test('needs a value or a refusal', () {
      expect(isSettled(item({})), isFalse);
      expect(isSettled(item({'resultValue': '5'})), isTrue);
      expect(isSettled(item({}), value: '5'), isTrue);
      expect(isSettled(item({'resultValue': '5'}), value: ' '), isFalse);
      expect(isSettled(item({'refusedAt': 'x'})), isTrue);
      // The server stamps completedAt even when a result was cleared.
      expect(isSettled(item({'completedAt': 'x'})), isFalse);
    });

    test('a calculated value with a missing input does not count', () {
      final calculated = {'isCalculated': true, 'resultValue': '5'};
      expect(isSettled(item(calculated)), isTrue);
      expect(
        isSettled(
          item({
            ...calculated,
            'pendingInputs': ['HDL'],
          }),
        ),
        isFalse,
      );
    });

    test('a recorded result cannot be refused', () {
      expect(canRefuse(item({})), isTrue);
      expect(canRefuse(item({'completedAt': 'x'})), isFalse);
      expect(canRefuse(item({'refusedAt': 'x'})), isFalse);
    });
  });

  test('completed today uses the server local date', () {
    LabOrderSummary done(int id, String at) => LabOrderSummary(
      id: id,
      visitId: 1,
      status: LabStatus.completed,
      orderedAt: '2026-11-30 22:00:00',
      testCount: 1,
      completedAt: at,
    );
    final rows = completedOn([
      done(1, '2026-12-01 00:10:00'),
      done(2, '2026-11-30 23:50:00'),
      done(3, '2026-12-01 09:00:00'),
    ], DateTime(2026, 12, 1, 12));
    expect(rows.map((row) => row.id), [3, 1]);
    expect(localClock(rows.first.completedAt), '09:00');
  });

  group('drafts', () {
    late List<String> saved;
    Future<void> Function()? gate;
    late ResultDrafts drafts;

    setUp(() {
      saved = [];
      gate = null;
      drafts = ResultDrafts(
        save: (id, value) async {
          await gate?.call();
          saved.add('$id=$value');
        },
      );
    });
    tearDown(() => drafts.dispose());

    testWidgets('save one second after leaving the field', (tester) async {
      drafts
        ..edit(1, '12', saved: '')
        ..left(1);
      await tester.pump(const Duration(milliseconds: 900));
      expect(saved, isEmpty);
      drafts.focused(1);
      await tester.pump(const Duration(seconds: 2));
      expect(saved, isEmpty);
      drafts.left(1);
      await tester.pump(const Duration(seconds: 1));
      await tester.pump();
      expect(saved, ['1=12']);
      expect(drafts.hasUnsaved, isFalse);
    });

    testWidgets('typing the saved value again is no draft', (tester) async {
      drafts.edit(1, '12', saved: '');
      drafts.edit(1, '', saved: '');
      expect(drafts.hasUnsaved, isFalse);
    });

    testWidgets('an edit made during a save is saved after it', (tester) async {
      gate = () => Future.delayed(const Duration(seconds: 1));
      drafts.edit(1, '12', saved: '');
      final done = drafts.flush();
      await tester.pump(const Duration(milliseconds: 500));
      drafts.edit(1, '13', saved: '');
      await tester.pump(const Duration(seconds: 1));
      await tester.pump(const Duration(seconds: 1));
      expect(await done, isTrue);
      expect(saved, ['1=12', '1=13']);
    });

    testWidgets('a failure keeps the text and can be retried', (tester) async {
      gate = () => throw Exception('offline');
      drafts.edit(1, '12', saved: '');
      expect(await drafts.flush(), isFalse);
      expect(drafts.textOf(1), '12');
      expect(drafts.errorOf(1), isNotNull);
      gate = null;
      expect(await drafts.flush(), isTrue);
      expect(saved, ['1=12']);
    });

    testWidgets('a test being refused is not autosaved', (tester) async {
      drafts
        ..edit(1, '12', saved: '')
        ..left(1)
        ..hold(1)
        ..left(1);
      await tester.pump(const Duration(seconds: 3));
      expect(saved, isEmpty);
      drafts.release(1, discard: true);
      await tester.pump(const Duration(seconds: 3));
      expect(saved, isEmpty);
      expect(drafts.hasUnsaved, isFalse);
    });
  });
}
