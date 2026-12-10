import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/money.dart';
import '../../shared/theme/app_theme.dart';
import '../../shared/time.dart';
import '../../shared/widgets/app_card.dart';
import '../../shared/widgets/async_list.dart';
import 'earnings_api.dart';
import 'earnings_card.dart';
import 'earnings_visits_sheet.dart';

/// My earnings over a date range (doctors and lab technicians): one row per
/// day with a share, tap a day for its visits. Base salary is monthly.
class MyEarningsScreen extends ConsumerStatefulWidget {
  const MyEarningsScreen({super.key});

  @override
  ConsumerState<MyEarningsScreen> createState() => _MyEarningsScreenState();
}

class _MyEarningsScreenState extends ConsumerState<MyEarningsScreen> {
  late DateTimeRange _range = _lastDays(7);

  static DateTimeRange _lastDays(int days) {
    final today = DateUtils.dateOnly(DateTime.now());
    return DateTimeRange(
      start: today.subtract(Duration(days: days - 1)),
      end: today,
    );
  }

  EarningsRange get _key =>
      (from: isoDate(_range.start), to: isoDate(_range.end));

  Future<void> _pick() async {
    final today = DateUtils.dateOnly(DateTime.now());
    final picked = await showDateRangePicker(
      context: context,
      firstDate: today.subtract(const Duration(days: 365)),
      lastDate: today,
      initialDateRange: _range,
    );
    if (picked == null || !mounted) return;
    if (picked.duration.inDays > 91) {
      showDialog<void>(
        context: context,
        builder: (_) =>
            const AlertDialog(content: Text('Pick at most 92 days at a time.')),
      );
      return;
    }
    setState(() => _range = picked);
  }

  @override
  Widget build(BuildContext context) {
    final value = ref.watch(myEarningsProvider(_key));
    return Scaffold(
      appBar: AppBar(title: const Text('My Earnings')),
      body: AsyncList<MyEarnings>(
        value: value,
        onRefresh: () => ref.refresh(myEarningsProvider(_key).future),
        empty: (_) => 'No earnings in this period.',
        emptyIcon: Icons.payments_outlined,
        header: (earnings) => _Summary(
          earnings: earnings,
          rangeText: '${_key.from} → ${_key.to}',
          onPick: _pick,
        ),
        items: (earnings) => [
          for (final day in earnings.days)
            if (((day['totalSharePaise'] as num?) ?? 0) != 0)
              _DayRow(day, key: ValueKey(day['date'])),
        ],
      ),
    );
  }
}

class _Summary extends StatelessWidget {
  const _Summary({
    required this.earnings,
    required this.rangeText,
    required this.onPick,
  });

  final MyEarnings earnings;
  final String rangeText;
  final VoidCallback onPick;

  @override
  Widget build(BuildContext context) {
    final muted = Theme.of(context).colorScheme.onSurfaceVariant;
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      spacing: AppSpace.sm,
      children: [
        OutlinedButton.icon(
          onPressed: onPick,
          icon: const Icon(Icons.date_range_outlined),
          label: Text(rangeText),
        ),
        AppCard(
          padding: const EdgeInsets.all(AppSpace.md),
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            spacing: 2,
            children: [
              Text(
                'Total share',
                style: AppText.caption.copyWith(color: muted),
              ),
              Text(
                formatMoney(earnings.totalShare),
                style: AppText.title.copyWith(fontFeatures: AppText.tabular),
              ),
              Text(
                breakdownLine(earnings),
                style: AppText.caption.copyWith(
                  color: muted,
                  fontFeatures: AppText.tabular,
                ),
              ),
            ],
          ),
        ),
      ],
    );
  }
}

class _DayRow extends StatelessWidget {
  const _DayRow(this.day, {super.key});

  final Map<String, dynamic> day;

  @override
  Widget build(BuildContext context) {
    final date = day['date'] as String;
    return AppCard(
      onTap: () => showEarningsVisits(context, date),
      child: ListTile(
        title: Text(date, style: AppText.rowTitle),
        trailing: Text(
          formatMoney((day['totalSharePaise'] as num).toInt()),
          style: AppText.label.copyWith(fontFeatures: AppText.tabular),
        ),
      ),
    );
  }
}
