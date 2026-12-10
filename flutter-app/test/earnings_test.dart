import 'package:bismi_staff/features/earnings/earnings_api.dart';
import 'package:bismi_staff/features/earnings/earnings_card.dart';
import 'package:bismi_staff/features/lab_catalog/lab_catalog_logic.dart';
import 'package:flutter_test/flutter_test.dart';

void main() {
  test('doctor breakdown sums the days and shows base per month', () {
    const earnings = MyEarnings({
      'kind': 'doctor',
      'show': true,
      'totalSharePaise': 107000,
      'baseSalaryMonthlyPaise': 8000000,
      'days': [
        {
          'date': '2026-12-10',
          'consultationSharePaise': 15000,
          'labSharePaise': 12000,
          'homeVisitSharePaise': 80000,
          'totalSharePaise': 107000,
        },
      ],
    });
    expect(
      breakdownLine(earnings),
      'Consult Rs 150.00 · Lab Rs 120.00 · Home visits Rs 800.00 · '
      'Base Rs 80,000.00/month',
    );
  });

  test('staff breakdown only has the lab share', () {
    const earnings = MyEarnings({
      'kind': 'staff',
      'show': true,
      'baseSalaryMonthlyPaise': 0,
      'days': [
        {'labSharePaise': 6000},
      ],
    });
    expect(breakdownLine(earnings), 'Lab Rs 60.00');
  });

  test('lab-only tests stay out of the order browser', () {
    final groups = groupTests([
      {'id': 1, 'name': 'CBC', 'category': 'hematology'},
      {
        'id': 2,
        'name': 'TSH',
        'category': 'biochemistry',
        'visibility': 'lab_only',
      },
    ], '');
    expect(groups.expand((g) => g.$2).map((t) => t['id']), [1]);
  });
}
