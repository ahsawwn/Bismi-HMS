import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/api/api_exception.dart';
import '../../shared/widgets/empty_state.dart';
import '../consult/consult_draft.dart';
import 'ward_api.dart';
import '../../shared/widgets/skeleton.dart';

/// Ward selector. A nurse has one assigned ward, so it is shown but disabled.
class WardPicker extends ConsumerWidget {
  const WardPicker({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final wards = ref.watch(nurseWardsProvider).value ?? const <Json>[];
    final current = ref.watch(currentWardIdProvider);
    return Padding(
      padding: const EdgeInsets.fromLTRB(12, 12, 12, 0),
      child: DropdownButtonFormField<int>(
        initialValue: current,
        decoration: const InputDecoration(
          labelText: 'Ward',
          prefixIcon: Icon(Icons.local_hospital_outlined),
        ),
        items: [
          for (final ward in wards)
            DropdownMenuItem(
              value: ward['id'] as int,
              child: Text(ward['name'] as String),
            ),
        ],
        onChanged: wards.length < 2
            ? null
            : (id) {
                if (id != null) {
                  ref.read(selectedWardProvider.notifier).pick(id);
                }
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
