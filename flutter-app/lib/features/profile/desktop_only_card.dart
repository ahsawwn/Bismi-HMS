import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';
import 'package:url_launcher/url_launcher.dart';

import '../../shared/models/user.dart';
import '../../shared/widgets/app_messages.dart';
import '../connect/server_url.dart';

/// Admin and reception phones only read. This says where the rest lives and
/// opens the hospital system in the phone's browser (same LAN server).
class DesktopOnlyCard extends ConsumerWidget {
  const DesktopOnlyCard(this.role, {super.key});

  final UserRole role;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final server = ref.watch(serverUrlProvider);
    final admin = role == UserRole.admin;
    return Card(
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          ListTile(
            leading: const Icon(Icons.desktop_windows_outlined),
            title: Text(
              admin
                  ? 'Admin actions are desktop-only'
                  : 'Workstation-only actions',
            ),
            subtitle: Text(
              admin
                  ? 'Backups, restore, users, settings, payments, voids and '
                        'dispensing are done on the desktop app.'
                  : 'Registering patients and visits, taking payments and '
                        'printing are done at the reception desk.',
            ),
          ),
          if (server != null)
            ListTile(
              leading: const Icon(Icons.open_in_browser),
              title: const Text('Open the desktop web app'),
              subtitle: Text(server),
              onTap: () async {
                final opened = await launchUrl(
                  Uri.parse(server),
                  mode: LaunchMode.externalApplication,
                );
                if (!opened) showMessage('Could not open a browser');
              },
            ),
        ],
      ),
    );
  }
}
