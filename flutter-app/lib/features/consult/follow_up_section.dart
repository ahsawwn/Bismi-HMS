import 'package:material_ui/material_ui.dart';

import '../../shared/time.dart';
import 'consult_controller.dart';
import 'section_card.dart';

const _chips = {
  'Tomorrow': 1,
  'In 3 days': 3,
  'In 1 week': 7,
  'In 2 weeks': 14,
};

/// Off by default: most visits need no follow-up.
class FollowUpSection extends StatelessWidget {
  const FollowUpSection(this.consult, {super.key, required this.locked});

  final ConsultController consult;
  final bool locked;

  void _set(String? date) => consult
    ..change((draft) => draft.text['followUpOn'] = date)
    ..scheduleAutosave();

  Future<void> _custom(BuildContext context, DateTime today) async {
    final current = DateTime.tryParse(consult.draft.text['followUpOn'] ?? '');
    closeKeyboard();
    final picked = await showDatePicker(
      context: context,
      initialDate: current == null || current.isBefore(today) ? today : current,
      firstDate: today,
      lastDate: DateTime(today.year + 2, today.month, today.day),
    );
    if (picked != null) _set(isoDate(picked));
  }

  @override
  Widget build(BuildContext context) {
    final date = consult.draft.text['followUpOn'];
    final today = DateUtils.dateOnly(DateTime.now());
    String after(int days) => isoDate(DateUtils.addDaysToDate(today, days));
    final preset = _chips.values.any((days) => after(days) == date);
    return SectionCard(
      title: 'Follow-up',
      children: [
        CheckboxListTile(
          contentPadding: EdgeInsets.zero,
          controlAffinity: ListTileControlAffinity.leading,
          title: const Text('Needs follow-up'),
          value: date != null,
          onChanged: locked
              ? null
              : (checked) => _set(checked! ? after(7) : null),
        ),
        if (date != null) ...[
          Wrap(
            spacing: 8,
            children: [
              for (final MapEntry(key: label, value: days) in _chips.entries)
                ChoiceChip(
                  label: Text(label),
                  selected: after(days) == date,
                  onSelected: locked ? null : (_) => _set(after(days)),
                ),
              ChoiceChip(
                label: const Text('Custom'),
                selected: !preset,
                onSelected: locked ? null : (_) => _custom(context, today),
              ),
            ],
          ),
          const SizedBox(height: 4),
          Text('Follow-up on $date'),
        ],
      ],
    );
  }
}
