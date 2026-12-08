import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/widgets/auth_layout.dart';
import 'auth_controller.dart';

class UnsupportedRoleScreen extends ConsumerWidget {
  const UnsupportedRoleScreen({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) => AuthLayout(
    title: 'Use the desktop app',
    children: [
      const Text(
        'This app is for clinical, ward, front-desk and admin staff. '
        'Please use the desktop app.',
      ),
      FilledButton(
        onPressed: () => ref.read(authProvider.notifier).logout(),
        child: const Text('Log out'),
      ),
    ],
  );
}
