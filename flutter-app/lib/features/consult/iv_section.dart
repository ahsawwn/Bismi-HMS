import 'package:flutter/services.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import 'consult_api.dart';
import 'consult_controller.dart';
import 'consult_draft.dart';
import 'iv_order.dart';
import 'section_card.dart';
import 'text_section.dart';

class IvSection extends ConsumerWidget {
  const IvSection(this.consult, {super.key, required this.locked});

  final ConsultController consult;
  final bool locked;

  void _set(String key, Object? value) =>
      consult.change((draft) => draft.iv = {...?draft.iv, key: value});

  Widget _text(String key, String label, int limit) => TextFormField(
    initialValue: consult.draft.iv?[key] as String?,
    readOnly: locked,
    inputFormatters: [LengthLimitingTextInputFormatter(limit)],
    scrollPadding: fieldScrollPadding,
    decoration: InputDecoration(labelText: label),
    onChanged: (text) => _set(key, blankToNull(text)),
  );

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final iv = consult.draft.iv;
    final ordered =
        ref.watch(visitIvOrdersProvider(consult.visitId)).value ??
        const <Json>[];
    return SectionCard(
      title: 'IV order',
      summary: iv?['fluid'] == null
          ? null
          : ivInput(consult.visitId, iv!)['medicineName'] as String,
      children: [
        for (final order in ordered)
          Padding(
            padding: const EdgeInsets.only(bottom: 8),
            child: Text(
              'Ordered: ${_summary(order)}',
              style: Theme.of(context).textTheme.bodySmall,
            ),
          ),
        if (ordered.isNotEmpty || iv != null)
          Padding(
            padding: const EdgeInsets.only(bottom: 8),
            child: Text(
              'Reception prints the 80mm IV slip the patient takes to the pharmacy.',
              style: Theme.of(context).textTheme.bodySmall,
            ),
          ),
        IgnorePointer(
          ignoring: locked,
          child: Column(
            // Clearing the order rebuilds the fields empty.
            key: ValueKey(iv == null),
            crossAxisAlignment: CrossAxisAlignment.stretch,
            spacing: 8,
            children: [
              DropdownButtonFormField<String>(
                initialValue: iv?['fluid'] as String?,
                isExpanded: true,
                decoration: const InputDecoration(labelText: 'Fluid'),
                items: [
                  for (final fluid in ivFluids)
                    DropdownMenuItem(value: fluid, child: Text(fluid)),
                ],
                onTap: closeKeyboard,
                onChanged: locked ? null : (fluid) => _set('fluid', fluid),
              ),
              if (iv != null) ..._details(iv),
            ],
          ),
        ),
      ],
    );
  }

  List<Widget> _details(Json iv) => [
    Wrap(
      spacing: 8,
      children: [
        for (final volume in ivVolumes)
          ChoiceChip(
            label: Text(volume),
            selected: iv['volume'] == volume,
            onSelected: (on) => _set('volume', on ? volume : null),
          ),
      ],
    ),
    const Text('Additives'),
    Wrap(
      spacing: 8,
      children: [
        for (final additive in ivAdditives)
          FilterChip(
            label: Text(additive),
            selected: additivesOf(iv).contains(additive),
            onSelected: (on) => _set('additives', [
              ...additivesOf(iv).where((item) => item != additive),
              if (on) additive,
            ]),
          ),
      ],
    ),
    Row(
      spacing: 8,
      children: [
        Expanded(child: _text('rate', 'Rate (optional)', 35)),
        Expanded(child: _text('duration', 'Duration (optional)', 35)),
      ],
    ),
    _text('notes', 'Additive doses / notes', 300),
    TextButton(
      onPressed: () => consult.change((draft) => draft.iv = null),
      child: const Text('Clear IV order'),
    ),
  ];
}

String _summary(Json order) => [
  for (final key in ['medicineName', 'dosage', 'frequency', 'reason'])
    ?blankToNull(order[key]),
].join(' · ');
