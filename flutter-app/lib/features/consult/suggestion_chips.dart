import 'dart:async';

import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../app/providers.dart';
import '../../shared/theme/app_theme.dart';
import 'consult_draft.dart';

/// Consult text field → library category (`catalog_service::suggestions`).
const suggestionCategories = {
  'chiefComplaints': 'complaint',
  'examinationNotes': 'examination',
  'diagnosis': 'diagnosis',
  'advice': 'advice',
};

/// Library phrases matching the line being typed. A tap puts the phrase on
/// that line and counts the pick (best effort: a failed count is ignored).
class SuggestionChips extends ConsumerStatefulWidget {
  const SuggestionChips({
    super.key,
    required this.category,
    required this.controller,
    required this.onPicked,
  });

  final String category;
  final TextEditingController controller;
  final ValueChanged<String> onPicked;

  @override
  ConsumerState<SuggestionChips> createState() => _SuggestionChipsState();
}

class _SuggestionChipsState extends ConsumerState<SuggestionChips> {
  Timer? _debounce;
  String _query = '';
  List<Json> _items = const [];

  String get _line => widget.controller.text.split('\n').last.trim();

  @override
  void initState() {
    super.initState();
    widget.controller.addListener(_changed);
    _load();
  }

  @override
  void dispose() {
    _debounce?.cancel();
    widget.controller.removeListener(_changed);
    super.dispose();
  }

  void _changed() {
    if (_line == _query) return;
    _debounce?.cancel();
    _debounce = Timer(const Duration(milliseconds: 300), _load);
  }

  Future<void> _load() async {
    final query = _line;
    _query = query;
    try {
      final rows = await ref.read(apiClientProvider).get<List<dynamic>>(
        '/get_suggestions',
        query: {'category': widget.category, 'q': query, 'limit': 6},
      );
      if (mounted && query == _query) setState(() => _items = rows.cast<Json>());
    } catch (_) {
      // Suggestions are optional; the field works without them.
    }
  }

  void _pick(Json item) {
    final lines = widget.controller.text.split('\n');
    lines[lines.length - 1] = '${item['text']}';
    final next = lines.join('\n');
    widget.controller.value = TextEditingValue(
      text: next,
      selection: TextSelection.collapsed(offset: next.length),
    );
    widget.onPicked(next);
    ref.read(apiClientProvider).post<Object?>('/record_suggestion_pick', {'id': item['id']}).ignore();
  }

  @override
  Widget build(BuildContext context) {
    final typed = _line.toLowerCase();
    final shown = [
      for (final item in _items)
        if ('${item['text']}'.toLowerCase() != typed) item,
    ];
    if (shown.isEmpty) return const SizedBox.shrink();
    return Wrap(
      spacing: AppSpace.xs,
      runSpacing: AppSpace.xs,
      children: [
        for (final item in shown)
          ActionChip(label: Text('${item['text']}'), onPressed: () => _pick(item)),
      ],
    );
  }
}
