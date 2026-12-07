import 'package:material_ui/material_ui.dart';

import '../../shared/theme/app_theme.dart';
import '../../shared/widgets/status_badge.dart';
import 'lab_range.dart';

/// A recorded or calculated value: shaped like the input, but not editable.
class ReadOnlyValue extends StatelessWidget {
  const ReadOnlyValue(this.value, {super.key});

  final String value;

  @override
  Widget build(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
    return Container(
      constraints: const BoxConstraints(minHeight: 52),
      padding: const EdgeInsets.symmetric(horizontal: 14),
      alignment: Alignment.centerLeft,
      decoration: BoxDecoration(
        color: scheme.surfaceContainerHighest.withValues(alpha: 0.6),
        borderRadius: BorderRadius.circular(radiusInput),
      ),
      child: Text(
        value.isEmpty ? '—' : value,
        style: AppText.subtitle.copyWith(fontFeatures: AppText.tabular),
      ),
    );
  }
}

class FlagBadge extends StatelessWidget {
  const FlagBadge(this.flag, {super.key});

  final ResultFlag flag;

  @override
  Widget build(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
    final dark = scheme.brightness == Brightness.dark;
    return switch (flag) {
      ResultFlag.low => StatusBadge(
        'LOW',
        color: dark ? Colors.blue.shade200 : Colors.blue.shade800,
      ),
      ResultFlag.normal => StatusBadge('NORMAL', color: scheme.onSurface),
      ResultFlag.high => StatusBadge('HIGH', color: scheme.error),
    };
  }
}
