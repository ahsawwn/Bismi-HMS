import 'package:material_ui/material_ui.dart';

import 'consult_controller.dart';
import 'consult_draft.dart';
import 'section_card.dart';

/// Keeps a focused field clear of the sticky action bar.
const fieldScrollPadding = EdgeInsets.fromLTRB(20, 20, 20, 120);

/// One of the consultation's text areas; leaving it schedules an autosave.
class TextSection extends StatelessWidget {
  const TextSection(
    this.consult,
    this.field, {
    super.key,
    required this.locked,
  });

  final ConsultController consult;
  final String field;
  final bool locked;

  @override
  Widget build(BuildContext context) {
    final (label, limit) = textFields[field]!;
    return SectionCard(
      title: label,
      children: [
        Focus(
          canRequestFocus: false,
          skipTraversal: true,
          onFocusChange: (focused) {
            if (!focused && !locked) consult.scheduleAutosave();
          },
          child: TextFormField(
            key: ValueKey(field),
            initialValue: consult.draft.text[field],
            readOnly: locked,
            minLines: 2,
            maxLines: 8,
            maxLength: limit,
            textCapitalization: TextCapitalization.sentences,
            scrollPadding: fieldScrollPadding,
            buildCounter:
                (_, {required currentLength, required isFocused, maxLength}) =>
                    currentLength > limit - 100
                    ? Text('$currentLength / $limit')
                    : null,
            onChanged: (value) => consult.change(
              (draft) => draft.text[field] = blankToNull(value),
            ),
          ),
        ),
      ],
    );
  }
}
