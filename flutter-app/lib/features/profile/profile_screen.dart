import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';
import 'package:package_info_plus/package_info_plus.dart';

import '../../app/app.dart' show hospitalName;
import '../../shared/models/user.dart';
import '../../shared/widgets/confirm.dart';
import '../attendance/attendance_card.dart';
import '../auth/auth_controller.dart';
import '../auth/auth_state.dart';
import '../connect/change_server_button.dart';
import '../connect/server_url.dart';
import '../queue/queue_api.dart';
import '../ward/nurse_profile_card.dart';
import 'notification_status_card.dart';

final appVersionProvider = FutureProvider<String>((ref) async {
  final info = await PackageInfo.fromPlatform();
  return '${info.version} (${info.buildNumber})';
});

class ProfileScreen extends ConsumerWidget {
  const ProfileScreen({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final auth = ref.watch(authProvider);
    if (auth is! SignedIn) return const SizedBox.shrink();
    final version = ref.watch(appVersionProvider).value;
    return ListView(
      padding: const EdgeInsets.all(16),
      children: [
        _UserCard(auth.user),
        const SizedBox(height: 8),
        if (auth.user.role == UserRole.nurse) ...[
          const NurseProfileCard(),
          const SizedBox(height: 8),
        ],
        const AttendanceCard(),
        const SizedBox(height: 8),
        const NotificationStatusCard(),
        const SizedBox(height: 8),
        Card(
          child: ListTile(
            leading: const Icon(Icons.dns_outlined),
            title: const Text('Server'),
            subtitle: Text(ref.watch(serverUrlProvider) ?? ''),
            trailing: const ChangeServerButton(),
          ),
        ),
        const SizedBox(height: 16),
        OutlinedButton.icon(
          onPressed: () => _logout(context, ref),
          icon: const Icon(Icons.logout),
          label: const Text('Log out'),
        ),
        const SizedBox(height: 16),
        Text(
          [hospitalName, if (version != null) 'Version $version'].join('\n'),
          textAlign: TextAlign.center,
          style: Theme.of(context).textTheme.bodySmall,
        ),
      ],
    );
  }

  /// Signing out clears the session, stops the call listener and returns to
  /// the login screen; the listener and the router follow the auth state.
  Future<void> _logout(BuildContext context, WidgetRef ref) async {
    final auth = ref.read(authProvider.notifier);
    final yes = await confirm(
      context,
      title: 'Log out?',
      message: 'This phone stops receiving staff calls until you sign in.',
      action: 'Log out',
    );
    if (yes) await auth.logout();
  }
}

class _UserCard extends ConsumerWidget {
  const _UserCard(this.user);

  final User user;

  @override
  Widget build(BuildContext context, WidgetRef ref) => Card(
    child: Column(
      children: [
        ListTile(
          leading: const Icon(Icons.person_outline),
          title: Text(user.fullName),
          subtitle: Text('${user.roleLabel} · ${user.username}'),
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
