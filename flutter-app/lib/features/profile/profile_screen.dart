import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';
import 'package:package_info_plus/package_info_plus.dart';

import '../../app/app.dart' show hospitalName;
import '../../shared/models/user.dart';
import '../../shared/theme/app_theme.dart';
import '../../shared/widgets/app_card.dart';
import '../../shared/widgets/confirm.dart';
import '../attendance/attendance_card.dart';
import '../auth/auth_controller.dart';
import '../auth/auth_state.dart';
import '../connect/change_server_button.dart';
import '../connect/server_url.dart';
import '../permissions/my_permissions_card.dart';
import '../ward/nurse_profile_card.dart';
import 'desktop_only_card.dart';
import 'notification_status_card.dart';
import 'profile_cards.dart';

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
    final scheme = Theme.of(context).colorScheme;
    return ListView(
      padding: const EdgeInsets.fromLTRB(16, 24, 16, 32),
      children: [
        ProfileIdentity(auth.user),
        const SectionHeader('Account'),
        const SizedBox(height: AppSpace.sm),
        AccountCard(auth.user),
        const SizedBox(height: AppSpace.sm),
        const MyPermissionsCard(),
        if (auth.user.role case UserRole.admin || UserRole.reception) ...[
          const SizedBox(height: AppSpace.sm),
          DesktopOnlyCard(auth.user.role),
        ],
        if (auth.user.role == UserRole.nurse) ...[
          const SizedBox(height: AppSpace.sm),
          const NurseProfileCard(),
        ],
        const SizedBox(height: AppSpace.lg),
        const SectionHeader('Attendance'),
        const SizedBox(height: AppSpace.sm),
        const AttendanceCard(),
        const SizedBox(height: AppSpace.lg),
        const SectionHeader('App'),
        const SizedBox(height: AppSpace.sm),
        const NotificationStatusCard(),
        const SizedBox(height: AppSpace.sm),
        Card(
          child: ListTile(
            leading: const Icon(Icons.dns_outlined),
            title: const Text('Server'),
            subtitle: Text(ref.watch(serverUrlProvider) ?? ''),
            trailing: const ChangeServerButton(),
          ),
        ),
        const SizedBox(height: AppSpace.lg),
        const SectionHeader('Support'),
        const SizedBox(height: AppSpace.sm),
        Card(
          child: ListTile(
            leading: const Icon(Icons.info_outline),
            title: const Text(hospitalName),
            subtitle: Text(
              version == null ? 'Staff app' : 'Staff app · Version $version',
            ),
          ),
        ),
        const SizedBox(height: AppSpace.xl),
        OutlinedButton.icon(
          style: OutlinedButton.styleFrom(
            foregroundColor: scheme.error,
            side: BorderSide(color: scheme.error.withValues(alpha: 0.5)),
          ),
          onPressed: () => _logout(context, ref),
          icon: const Icon(Icons.logout),
          label: const Text('Log out'),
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
      destructive: true,
    );
    if (yes) await auth.logout();
  }
}
