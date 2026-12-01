import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/api/api_exception.dart';
import '../../shared/widgets/auth_layout.dart';
import 'auth_controller.dart';

/// The server requires a new password first, as it does in the web app.
class PasswordChangeScreen extends ConsumerWidget {
  const PasswordChangeScreen({super.key});

  Future<void> _recheck(BuildContext context, WidgetRef ref) async {
    final messenger = ScaffoldMessenger.of(context);
    try {
      await ref.read(authProvider.notifier).recheck();
    } catch (error) {
      messenger.showSnackBar(SnackBar(content: Text(errorText(error))));
    }
  }

  @override
  Widget build(BuildContext context, WidgetRef ref) => AuthLayout(
    title: 'Set your own password',
    children: [
      const Text(
        'Sign in to the web or desktop app once and choose a new password, '
        'then come back here.',
      ),
      FilledButton(
        onPressed: () => _recheck(context, ref),
        child: const Text('I have changed it'),
      ),
      OutlinedButton(
        onPressed: () => ref.read(authProvider.notifier).logout(),
        child: const Text('Log out'),
      ),
    ],
  );
}
