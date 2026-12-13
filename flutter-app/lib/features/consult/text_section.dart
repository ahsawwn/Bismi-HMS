import 'package:material_ui/material_ui.dart';

import 'consult_controller.dart';
import 'consult_draft.dart';
import 'section_card.dart';
import 'suggestion_chips.dart';

/// Keeps a focused field clear of the sticky action bar.
const fieldScrollPadding = EdgeInsets.fromLTRB(20, 20, 20, 120);

/// One of the consultation's text areas; leaving it schedules an autosave.
/// Library phrases for the field show under it while it is editable.
class TextSection extends StatefulWidget {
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
  State<TextSection> createState() => _TextSectionState();
}

class _TextSectionState extends State<TextSection> {
  late final _controller = TextEditingController(
    text: widget.consult.draft.text[widget.field] ?? '',
  );

  @override
  void dispose() {
    _controller.dispose();
    super.dispose();
  }

  void _store(String value) => widget.consult.change(
    (draft) => draft.text[widget.field] = blankToNull(value),
  );

  @override
  Widget build(BuildContext context) {
    final (label, limit) = textFields[widget.field]!;
    final category = suggestionCategories[widget.field];
    return SectionCard(
      title: label,
      children: [
        Focus(
          canRequestFocus: false,
          skipTraversal: true,
          onFocusChange: (focused) {
            if (!focused && !widget.locked) widget.consult.scheduleAutosave();
          },
          child: TextFormField(
            key: ValueKey(widget.field),
            controller: _controller,
            readOnly: widget.locked,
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
            onChanged: _store,
          ),
        ),
        if (category != null && !widget.locked)
          SuggestionChips(
            category: category,
            controller: _controller,
            onPicked: (value) {
              _store(value);
              widget.consult.scheduleAutosave();
            },
          ),
      ],
    );
  }
}
