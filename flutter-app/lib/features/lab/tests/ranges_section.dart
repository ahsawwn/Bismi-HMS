import 'package:material_ui/material_ui.dart';

import '../../../shared/theme/app_theme.dart';
import '../../../shared/widgets/app_card.dart';
import '../../consult/consult_draft.dart';
import 'range_sheet.dart';

/// "Male · 18–60 y" for a range's who-it-applies-to.
String rangeAudience(Json r) {
  final gender = switch (r['gender']) {
    'male' => 'Male',
    'female' => 'Female',
    'other' => 'Other',
    _ => 'Anyone',
  };
  String years(Object? m) => m is num ? _n(m / 12) : '';
  final (from, to) = (r['ageMinMonths'], r['ageMaxMonths']);
  final age = from == null && to == null
      ? ''
      : ' · ${years(from).isEmpty ? '0' : years(from)}–${years(to).isEmpty ? '∞' : years(to)} y';
  return '$gender$age';
}

/// "13–17 g/dL", "< 200", "Negative / Positive".
String rangeValues(Json r) {
  final unit = blankToNull(r['unit']) == null ? '' : ' ${r['unit']}';
  final (min, max) = (r['minValue'] as num?, r['maxValue'] as num?);
  if (min != null && max != null) return '${_n(min)}–${_n(max)}$unit';
  if (max != null) return '< ${_n(max)}$unit';
  if (min != null) return '> ${_n(min)}$unit';
  return (r['textRange'] as String? ?? '').split('|').join(' / ');
}

String _n(num v) => v == v.roundToDouble() ? v.toStringAsFixed(0) : '$v';

/// The test's reference ranges: tap to edit, bin to remove, + to add.
class RangesSection extends StatelessWidget {
  const RangesSection({
    super.key,
    required this.ranges,
    required this.onChanged,
  });

  final List<Json> ranges;
  final ValueChanged<List<Json>> onChanged;

  Future<void> _edit(BuildContext context, int? index) async {
    final result = await showRangeSheet(
      context,
      range: index == null ? null : ranges[index],
    );
    if (result == null) return;
    final next = [...ranges];
    index == null ? next.add(result) : next[index] = result;
    onChanged([
      for (final (i, r) in next.indexed) {...r, 'sortOrder': i},
    ]);
  }

  @override
  Widget build(BuildContext context) {
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        SectionHeader(
          'Reference ranges',
          count: ranges.length,
          trailing: TextButton.icon(
            onPressed: ranges.length >= 30 ? null : () => _edit(context, null),
            icon: const Icon(Icons.add),
            label: const Text('Add'),
          ),
        ),
        if (ranges.isEmpty)
          Padding(
            padding: const EdgeInsets.symmetric(vertical: AppSpace.sm),
            child: Text(
              'No ranges: results are printed without a reference.',
              style: TextStyle(
                color: Theme.of(context).colorScheme.onSurfaceVariant,
              ),
            ),
          ),
        for (final (i, range) in ranges.indexed)
          ListTile(
            contentPadding: EdgeInsets.zero,
            title: Text(rangeValues(range)),
            subtitle: Text(rangeAudience(range)),
            onTap: () => _edit(context, i),
            trailing: IconButton(
              tooltip: 'Remove range',
              icon: const Icon(Icons.delete_outline),
              onPressed: () => onChanged([...ranges]..removeAt(i)),
            ),
          ),
      ],
    );
  }
}
