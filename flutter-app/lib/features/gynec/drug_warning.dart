import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/theme/app_theme.dart';
import 'gynec_api.dart';

/// Advisory pregnancy warning under a medicine row (red for category D/X,
/// amber for C). It never blocks the prescription; the PDF prints it too.
class DrugWarning extends ConsumerWidget {
  const DrugWarning({super.key, required this.name, required this.weeks});

  final String? name;
  final int? weeks;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final text = name?.trim() ?? '';
    if (text.length < 3) return const SizedBox.shrink();
    final safety = ref
        .watch(drugSafetyProvider((name: text, weeks: weeks)))
        .value;
    final severity = safety?['severity'];
    if (severity != 'contraindicated' && severity != 'caution') {
      return const SizedBox.shrink();
    }
    final blocked = severity == 'contraindicated';
    final color = blocked
        ? Theme.of(context).colorScheme.error
        : warningColor;
    final note = safety?['note'] as String?;
    return Container(
      padding: const EdgeInsets.all(8),
      decoration: BoxDecoration(
        color: color.withValues(alpha: 0.08),
        border: Border.all(color: color.withValues(alpha: 0.4)),
        borderRadius: BorderRadius.circular(6),
      ),
      child: Row(
        crossAxisAlignment: CrossAxisAlignment.start,
        spacing: 8,
        children: [
          Icon(
            blocked ? Icons.block : Icons.warning_amber,
            size: 18,
            color: color,
          ),
          Expanded(
            child: Text(
              [
                blocked
                    ? 'CONTRAINDICATED in pregnancy (category ${safety?['category']})'
                    : 'Use with caution in pregnancy (category ${safety?['category']})',
                ?note,
              ].join('\n'),
              style: TextStyle(color: color),
            ),
          ),
        ],
      ),
    );
  }
}
