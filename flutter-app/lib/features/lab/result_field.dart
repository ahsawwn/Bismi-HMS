import 'package:material_ui/material_ui.dart';

import '../../shared/models/lab_order.dart';
import '../consult/section_card.dart' show closeKeyboard;
import 'lab_range.dart';
import 'result_drafts.dart';

/// The input for a test that is typed or chosen by hand.
class ResultField extends StatelessWidget {
  const ResultField({super.key, required this.item, required this.drafts});

  final LabItem item;
  final ResultDrafts drafts;

  @override
  Widget build(BuildContext context) {
    final options = textOptions(item);
    final value = drafts.textOf(item.id) ?? item.resultValue ?? '';
    if (options.isEmpty) return _TypedResult(item, drafts, value);
    return Wrap(
      spacing: 8,
      children: [
        for (final option in {...options, if (value.isNotEmpty) value})
          ChoiceChip(
            label: Text(option),
            selected: option == value,
            onSelected: (_) {
              closeKeyboard();
              drafts
                ..edit(item.id, option, saved: item.resultValue ?? '')
                ..left(item.id);
            },
          ),
      ],
    );
  }
}

class _TypedResult extends StatefulWidget {
  const _TypedResult(this.item, this.drafts, this.value);

  final LabItem item;
  final ResultDrafts drafts;

  /// What the field should hold: the draft, or else the saved result.
  final String value;

  @override
  State<_TypedResult> createState() => _TypedResultState();
}

class _TypedResultState extends State<_TypedResult> {
  late final _text = TextEditingController(text: widget.value);
  final _focus = FocusNode();

  @override
  void initState() {
    super.initState();
    _focus.addListener(_onFocus);
  }

  @override
  void didUpdateWidget(_TypedResult old) {
    super.didUpdateWidget(old);
    // The draft follows the field; this is a result saved elsewhere.
    if (!_focus.hasFocus && _text.text != widget.value) {
      _text.text = widget.value;
    }
  }

  @override
  void dispose() {
    _focus.dispose();
    _text.dispose();
    super.dispose();
  }

  void _onFocus() => _focus.hasFocus
      ? widget.drafts.focused(widget.item.id)
      : widget.drafts.left(widget.item.id);

  @override
  Widget build(BuildContext context) {
    final numeric = widget.item.resultType == LabResultType.numeric;
    return TextField(
      controller: _text,
      focusNode: _focus,
      maxLength: numeric ? null : 1000,
      keyboardType: numeric
          ? const TextInputType.numberWithOptions(decimal: true, signed: true)
          : TextInputType.text,
      textInputAction: TextInputAction.done,
      decoration: InputDecoration(
        labelText: 'Result',
        counterText: '',
        suffixText: numeric ? widget.item.referenceRange?.unit : null,
      ),
      onChanged: (text) => widget.drafts.edit(
        widget.item.id,
        text,
        saved: widget.item.resultValue ?? '',
      ),
    );
  }
}
