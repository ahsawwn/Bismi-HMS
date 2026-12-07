import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/api/api_exception.dart';
import '../../shared/widgets/empty_state.dart';
import '../consult/consult_draft.dart';
import 'ward_api.dart';
import '../../shared/widgets/skeleton.dart';

/// Ward selector: a row of chips that scrolls sideways. A nurse usually has
/// one assigned ward, so it is a single selected chip.
class WardPicker extends ConsumerWidget {
  const WardPicker({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final wards = ref.watch(nurseWardsProvider).value ?? const <Json>[];
    final current = ref.watch(currentWardIdProvider);
    return SizedBox(
      height: 56,
      child: ListView.separated(
        scrollDirection: Axis.horizontal,
        padding: const EdgeInsets.fromLTRB(16, 12, 16, 4),
        itemCount: wards.length,
        separatorBuilder: (_, _) => const SizedBox(width: 8),
        itemBuilder: (_, index) {
          final ward = wards[index];
          final id = ward['id'] as int;
          return ChoiceChip(
            avatar: const Icon(Icons.local_hospital_outlined, size: 18),
            label: Text(ward['name'] as String),
            selected: id == current,
            showCheckmark: false,
            // One ward: nothing to switch to, but it should not look disabled.
            onSelected: (_) {
              if (wards.length > 1) {
                ref.read(selectedWardProvider.notifier).pick(id);
              }
            },
          );
        },
      ),
    );
  }
}

/// Shown while the ward list loads, or when it cannot (no ward assigned).
class WardGate extends StatelessWidget {
  const WardGate({super.key, required this.wards, required this.onRetry});

  final AsyncValue<List<Json>> wards;
  final VoidCallback onRetry;

  @override
  Widget build(BuildContext context) => switch (wards) {
    AsyncValue(:final error?) => Column(
      mainAxisAlignment: MainAxisAlignment.center,
      children: [
        EmptyState(
          icon: Icons.no_meeting_room_outlined,
          message: errorText(error),
        ),
        TextButton(onPressed: onRetry, child: const Text('Retry')),
      ],
    ),
    AsyncValue(:final value?) when value.isEmpty => const EmptyState(
      icon: Icons.no_meeting_room_outlined,
      message: 'No active ward is assigned to you. Ask the admin.',
    ),
    _ => const SkeletonList(count: 3),
  };
}
