import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/theme/app_theme.dart';
import 'permissions.dart';

const _categoryLabels = {
  'patients': 'Patients',
  'billing': 'Billing',
  'lab': 'Lab',
  'pharmacy': 'Pharmacy',
  'clinical': 'Clinical',
  'bloodbank': 'Blood bank',
  'staff': 'Staff & HR',
  'chat': 'Chat',
  'admin': 'Admin',
  'reports': 'Reports',
};

/// Profile → "My permissions": read-only, so staff can see what they can do.
class MyPermissionsCard extends ConsumerWidget {
  const MyPermissionsCard({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final mine = ref.watch(myPermissionsProvider);
    final subtitle = switch (mine) {
      AsyncData(:final value) when value.isAdmin =>
        'Administrator · every permission',
      AsyncData(:final value) =>
        '${value.effective.length} permissions'
            '${value.grants.isEmpty ? '' : ' · ${value.grants.length} extra'}',
      AsyncError() => 'Could not load — tap to retry',
      _ => 'Loading…',
    };
    return Card(
      child: ListTile(
        leading: const Icon(Icons.key_outlined),
        title: const Text('My permissions'),
        subtitle: Text(subtitle),
        trailing: const Icon(Icons.chevron_right),
        onTap: () {
          if (mine.hasError) {
            ref.invalidate(myPermissionsProvider);
            return;
          }
          final value = mine.value;
          if (value != null) _show(context, value);
        },
      ),
    );
  }

  void _show(BuildContext context, MyPermissions mine) {
    final byCategory = <String, List<PermissionInfo>>{};
    for (final p in mine.catalogue) {
      byCategory.putIfAbsent(p.category, () => []).add(p);
    }
    showModalBottomSheet<void>(
      context: context,
      isScrollControlled: true,
      showDragHandle: true,
      builder: (context) => DraggableScrollableSheet(
        expand: false,
        initialChildSize: 0.75,
        builder: (context, controller) => ListView(
          controller: controller,
          padding: const EdgeInsets.fromLTRB(16, 0, 16, 32),
          children: [
            Text(
              'My permissions',
              style: Theme.of(context).textTheme.titleLarge,
            ),
            const SizedBox(height: AppSpace.xs),
            const Text(
              'Ask an administrator if you need something that is off.',
            ),
            for (final entry in byCategory.entries) ...[
              const SizedBox(height: AppSpace.lg),
              Text(
                _categoryLabels[entry.key] ?? entry.key,
                style: AppText.heading,
              ),
              for (final p in entry.value) _PermissionRow(p, mine),
            ],
          ],
        ),
      ),
    );
  }
}

class _PermissionRow extends StatelessWidget {
  const _PermissionRow(this.permission, this.mine);

  final PermissionInfo permission;
  final MyPermissions mine;

  @override
  Widget build(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
    final allowed = mine.has(permission.name);
    final extra = mine.grants.contains(permission.name);
    return ListTile(
      dense: true,
      contentPadding: EdgeInsets.zero,
      leading: Icon(
        allowed ? Icons.check_circle : Icons.remove_circle_outline,
        color: allowed ? scheme.primary : scheme.onSurfaceVariant,
      ),
      title: Text(permission.displayName),
      trailing: extra ? const Text('Extra grant') : null,
    );
  }
}
