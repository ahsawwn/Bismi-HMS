import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../app/providers.dart';
import '../../shared/api/polling.dart';
import '../../shared/time.dart';
import '../consult/consult_draft.dart';

/// A doctor's or lab technician's own share, accrued on the day the service
/// was billed (`get_my_earnings`). Base salary is monthly and shown apart.
class MyEarnings {
  const MyEarnings(this.json);

  final Json json;

  bool get show => json['show'] == true;
  bool get isDoctor => json['kind'] == 'doctor';
  int get totalShare => (json['totalSharePaise'] as num?)?.toInt() ?? 0;
  int get baseMonthly => (json['baseSalaryMonthlyPaise'] as num?)?.toInt() ?? 0;
  List<Json> get days =>
      ((json['days'] as List?) ?? const []).cast<Json>().reversed.toList();

  int sum(String key) =>
      days.fold(0, (total, day) => total + ((day[key] as num?)?.toInt() ?? 0));
}

typedef EarningsRange = ({String from, String to});

Future<MyEarnings> _read(Ref ref, EarningsRange range) async {
  final json = await ref
      .watch(apiClientProvider)
      .get<Json>(
        '/get_my_earnings',
        query: {'from': range.from, 'to': range.to},
      );
  return MyEarnings(json);
}

final myEarningsProvider = FutureProvider.autoDispose
    .family<MyEarnings, EarningsRange>(_read);

/// Today's share for the home card, refreshed while the screen is visible.
final todayEarningsProvider = FutureProvider.autoDispose<MyEarnings>((ref) {
  pollWhileVisible(ref, const Duration(seconds: 60));
  final today = isoDate(DateTime.now());
  return _read(ref, (from: today, to: today));
});

/// The visits behind one day's share.
final myEarningsVisitsProvider = FutureProvider.autoDispose
    .family<List<Json>, String>((ref, date) async {
      final rows = await ref
          .watch(apiClientProvider)
          .get<List<dynamic>>('/get_my_earnings_visits', query: {'date': date});
      return rows.cast<Json>();
    });
