import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/models/user.dart';
import '../../shared/theme/app_theme.dart';
import '../../shared/widgets/top_bar.dart';
import '../queue/queue_api.dart';

/// Large initials, name and role at the top of the page.
class ProfileIdentity extends StatelessWidget {
  const ProfileIdentity(this.user, {super.key});

  final User user;

  @override
  Widget build(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
    return Padding(
      padding: const EdgeInsets.only(bottom: AppSpace.xl),
      child: Column(
        spacing: AppSpace.xs,
        children: [
          CircleAvatar(
            radius: 40,
            backgroundColor: scheme.secondaryContainer,
            foregroundColor: scheme.primary,
            child: Text(
              ProfileAvatar.initials(user.fullName),
              style: AppText.title.copyWith(fontSize: 26),
            ),
          ),
          const SizedBox(height: AppSpace.sm),
          Text(
            user.fullName,
            textAlign: TextAlign.center,
            style: Theme.of(context).textTheme.titleLarge,
          ),
          Text(
            user.roleLabel,
            style: AppText.body.copyWith(color: scheme.onSurfaceVariant),
          ),
        ],
      ),
    );
  }
}

class AccountCard extends ConsumerWidget {
  const AccountCard(this.user, {super.key});

  final User user;

  @override
  Widget build(BuildContext context, WidgetRef ref) => Card(
    child: Column(
      children: [
        ListTile(
          leading: const Icon(Icons.person_outline),
          title: const Text('Username'),
          subtitle: Text(user.username),
        ),
        if (user.doctorId != null)
          ListTile(
            leading: const Icon(Icons.medical_services_outlined),
            title: const Text('Doctor profile'),
            // The queue names its doctor; the doctor list would carry fees.
            subtitle: Text(
              ref.watch(doctorQueueProvider).value?.doctorName ?? 'Linked',
            ),
          ),
        ListTile(
          leading: const Icon(Icons.badge_outlined),
          title: const Text('Staff record'),
          subtitle: Text(
            user.staffId == null
                ? 'Not linked — no duty roster notifications'
                : 'Linked (#${user.staffId})',
          ),
        ),
      ],
    ),
  );
}
