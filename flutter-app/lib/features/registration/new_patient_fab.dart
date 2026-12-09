import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/theme/tokens.dart';
import '../permissions/permission_gate.dart';
import '../permissions/permissions.dart';

/// Reception's "New Patient" button on the Patients tab. Hidden without
/// `edit_patients` (the server refuses `create_patient` without it anyway).
class NewPatientFab extends ConsumerWidget {
  const NewPatientFab({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    if (!ref.watch(hasPermissionProvider('edit_patients'))) {
      return const SizedBox.shrink();
    }
    return FloatingActionButton.extended(
      heroTag: null,
      icon: const Icon(Icons.person_add_alt_1),
      label: const Text('New Patient'),
      onPressed: () => context.push('/reception/patients/new'),
    );
  }
}

/// Today's shortcuts for reception with the phone in hand.
class ReceptionQuickActions extends StatelessWidget {
  const ReceptionQuickActions({super.key});

  @override
  Widget build(BuildContext context) => Row(
    spacing: AppSpace.sm,
    children: [
      Expanded(
        child: PermissionGate(
          permission: 'edit_patients',
          action: 'create patients. Ask your admin.',
          builder: (context, enabled) => SizedBox(
            height: 48,
            child: FilledButton.icon(
              icon: const Icon(Icons.person_add_alt_1),
              label: const Text('Register Patient'),
              onPressed: enabled
                  ? () => context.push('/reception/patients/new')
                  : null,
            ),
          ),
        ),
      ),
      Expanded(
        child: SizedBox(
          height: 48,
          child: FilledButton.tonalIcon(
            icon: const Icon(Icons.add_task),
            label: const Text('New Visit'),
            onPressed: () => context.push('/reception/visit/pick'),
          ),
        ),
      ),
    ],
  );
}
