import 'package:bismi_staff/features/lab_catalog/lab_catalog_logic.dart';
import 'package:bismi_staff/features/today/today_cards.dart';
import 'package:bismi_staff/shared/money.dart';
import 'package:flutter_test/flutter_test.dart';

Map<String, dynamic> test_(int id, String name, String? category, int price) =>
    {
      'id': id,
      'name': name,
      'code': name.toUpperCase(),
      'category': category,
      'pricePaise': price,
      'active': true,
    };

void main() {
  test('money is formatted like the desktop', () {
    expect(formatMoney(0), 'Rs 0.00');
    expect(formatMoney(123456), 'Rs 1,234.56');
    expect(formatMoney(-50000), '-Rs 500.00');
    expect(formatMoney(1234567890), 'Rs 12,345,678.90');
  });

  test('tests group by canonical category in the fixed order', () {
    final groups = groupTests([
      test_(1, 'Urine RE', 'urinalysis', 300),
      test_(2, 'Hb', 'hematology', 200),
      test_(3, 'LFT', 'Biochemistry', 900),
      test_(4, 'Misc', null, 100),
      {...test_(5, 'Old', 'Hematology', 1), 'active': false},
    ], '');
    expect(groups.map((g) => g.$1), [
      'Hematology',
      'Biochemistry',
      'Urine',
      'Other',
    ]);
    expect(groupTests([test_(2, 'Hb', 'hematology', 200)], 'lft'), isEmpty);
    expect(
      groupTests([
        test_(3, 'LFT', 'Biochemistry', 900),
      ], 'lf').single.$2.single['id'],
      3,
    );
  });

  test(
    'totals: priced profile is one bundle, covered tests are not charged twice',
    () {
      final tests = [
        test_(1, 'A', null, 1000),
        test_(2, 'B', null, 2000),
        test_(3, 'C', null, 500),
      ];
      final profiles = [
        {
          'id': 10,
          'name': 'AB',
          'testIds': [1, 2],
          'pricePaise': 2500,
          'active': true,
        },
        {
          'id': 11,
          'name': 'BC',
          'testIds': [2, 3],
          'pricePaise': 0,
          'active': true,
        },
      ];
      expect(orderTotals(tests, profiles, {1, 3}, {10}), (500, 2500));
      expect(orderTotals(tests, profiles, {}, {11}), (0, 2500));
      final byId = {for (final t in tests) t['id'] as int: t};
      expect(profileSavings(profiles[0], byId), (3000, 2500, 500));
    },
  );

  test('shift line names the opener and the time active', () {
    final line = shiftLine({
      'shiftType': 'morning',
      'openedBy': 'sana',
      'openedAt': '2026-12-08 08:00:00',
      'status': 'paused',
    }, now: DateTime.utc(2026, 12, 8, 11, 20));
    expect(line, 'Morning · opened by sana · 3h 20m active (paused)');
  });
}
