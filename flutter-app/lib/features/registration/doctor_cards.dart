import 'package:material_ui/material_ui.dart';

import '../../shared/money.dart';
import '../../shared/theme/tokens.dart';
import '../consult/consult_draft.dart';

/// On-duty doctors as a horizontal row of cards: avatar, name, specialty,
/// fee. Reception only, so the fee is shown.
class DoctorCards extends StatelessWidget {
  const DoctorCards({
    super.key,
    required this.doctors,
    required this.selectedId,
    required this.onSelect,
  });

  final List<Json> doctors;
  final int? selectedId;
  final ValueChanged<Json> onSelect;

  @override
  Widget build(BuildContext context) => SizedBox(
    height: 184,
    child: ListView.separated(
      scrollDirection: Axis.horizontal,
      padding: const EdgeInsets.symmetric(horizontal: AppSpace.lg),
      itemCount: doctors.length,
      separatorBuilder: (_, _) => const SizedBox(width: AppSpace.sm),
      itemBuilder: (context, i) => _DoctorCard(
        doctors[i],
        selected: doctors[i]['id'] == selectedId,
        onTap: () => onSelect(doctors[i]),
      ),
    ),
  );
}

class _DoctorCard extends StatelessWidget {
  const _DoctorCard(this.doctor, {required this.selected, required this.onTap});

  final Json doctor;
  final bool selected;
  final VoidCallback onTap;

  @override
  Widget build(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
    final name = doctor['name'] as String;
    final specialty =
        doctor['specialtyDetail'] as String? ?? doctor['specialty'] as String?;
    return SizedBox(
      width: 148,
      child: Card(
        margin: EdgeInsets.zero,
        color: selected ? scheme.primaryContainer : null,
        shape: RoundedRectangleBorder(
          borderRadius: BorderRadius.circular(12),
          side: BorderSide(
            color: selected ? scheme.primary : scheme.outlineVariant,
            width: selected ? 2 : 1,
          ),
        ),
        child: InkWell(
          borderRadius: BorderRadius.circular(12),
          onTap: onTap,
          child: Padding(
            padding: const EdgeInsets.all(AppSpace.md),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                CircleAvatar(child: Text(_initials(name))),
                const SizedBox(height: AppSpace.sm),
                Text(
                  name,
                  maxLines: 2,
                  overflow: TextOverflow.ellipsis,
                  style: Theme.of(context).textTheme.titleSmall,
                ),
                if (specialty != null)
                  Text(
                    specialty,
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                    style: AppText.caption.copyWith(
                      color: scheme.onSurfaceVariant,
                    ),
                  ),
                const Spacer(),
                Text(
                  formatMoney(doctor['defaultFeePaise'] as num? ?? 0),
                  style: const TextStyle(
                    fontFeatures: [FontFeature.tabularFigures()],
                  ),
                ),
              ],
            ),
          ),
        ),
      ),
    );
  }
}

String _initials(String name) {
  final words = name
      .replaceFirst(RegExp(r'^Dr\.?\s+', caseSensitive: false), '')
      .split(RegExp(r'\s+'))
      .where((w) => w.isNotEmpty);
  return words.take(2).map((w) => w[0].toUpperCase()).join();
}
