import 'package:material_ui/material_ui.dart';

import '../../shared/money.dart';
import '../consult/consult_draft.dart';
import 'lab_catalog_logic.dart';

const _tabular = TextStyle(fontFeatures: [FontFeature.tabularFigures()]);

/// One test: name, code, price and a one-tap add (tap again to remove).
class LabTestTile extends StatelessWidget {
  const LabTestTile({
    super.key,
    required this.test,
    required this.selected,
    required this.covered,
    required this.showPrices,
    this.onToggle,
    this.hint,
  });

  final Json test;
  final bool selected;
  final bool covered;
  final bool showPrices;
  final ValueChanged<bool>? onToggle;
  final String? hint;

  @override
  Widget build(BuildContext context) {
    final price = test['pricePaise'] as int?;
    final details = [
      ?blankToNull(test['code']),
      ?blankToNull(test['sampleType']),
      ?hint,
    ];
    return ListTile(
      dense: true,
      title: Text(test['name'] as String),
      subtitle: details.isEmpty ? null : Text(details.join(' · ')),
      trailing: Row(
        mainAxisSize: MainAxisSize.min,
        spacing: 8,
        children: [
          if (showPrices && price != null)
            Text(formatMoney(price), style: _tabular),
          if (covered)
            const Text('In profile')
          else if (onToggle != null)
            selected
                ? IconButton.filled(
                    tooltip: 'Remove',
                    icon: const Icon(Icons.check),
                    onPressed: () => onToggle!(false),
                  )
                : IconButton.outlined(
                    tooltip: 'Add',
                    icon: const Icon(Icons.add),
                    onPressed: () => onToggle!(true),
                  ),
        ],
      ),
      onTap: covered || onToggle == null ? null : () => onToggle!(!selected),
    );
  }
}

/// A profile as one item: test count, bundle price and what it saves.
class LabProfileCard extends StatelessWidget {
  const LabProfileCard({
    super.key,
    required this.profile,
    required this.testsById,
    required this.selected,
    required this.showPrices,
    this.onToggle,
  });

  final Json profile;
  final Map<int, Json> testsById;
  final bool selected;
  final bool showPrices;
  final ValueChanged<bool>? onToggle;

  @override
  Widget build(BuildContext context) {
    final (sum, bundle, saved) = profileSavings(profile, testsById);
    final scheme = Theme.of(context).colorScheme;
    final money = showPrices && profile['pricePaise'] != null;
    return Card(
      shape: selected
          ? RoundedRectangleBorder(
              borderRadius: BorderRadius.circular(12),
              side: BorderSide(color: scheme.primary, width: 1.5),
            )
          : null,
      child: ListTile(
        title: Text(profile['name'] as String),
        subtitle: Text(
          [
            '${profile['testCount']} tests',
            if (money) formatMoney(bundle),
            if (money && saved > 0)
              'saves ${formatMoney(saved)} of ${formatMoney(sum)}',
          ].join(' · '),
        ),
        trailing: onToggle == null
            ? null
            : Icon(
                selected ? Icons.check_circle : Icons.add_circle_outline,
                color: selected ? scheme.primary : null,
              ),
        onTap: onToggle == null ? null : () => onToggle!(!selected),
      ),
    );
  }
}
