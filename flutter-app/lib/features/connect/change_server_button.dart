import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../auth/auth_controller.dart';
import '../auth/auth_state.dart';

/// Forgets the server and, because a token belongs to one server, the session.
class ChangeServerButton extends ConsumerWidget {
  const ChangeServerButton({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) => TextButton(
    onPressed: () => _confirm(context, ref),
    child: const Text('Change server'),
  );

  Future<void> _confirm(BuildContext context, WidgetRef ref) async {
    final auth = ref.read(authProvider.notifier);
    if (ref.read(authProvider) is SignedIn) {
      final yes = await showDialog<bool>(
        context: context,
        builder: (context) => AlertDialog(
          title: const Text('Change server?'),
          content: const Text('You will be signed out.'),
          actions: [
            TextButton(
              onPressed: () => Navigator.pop(context, false),
              child: const Text('Cancel'),
            ),
            TextButton(
              onPressed: () => Navigator.pop(context, true),
              child: const Text('Change server'),
            ),
          ],
        ),
      );
      if (yes != true) return;
    }
    await auth.changeServer();
  }
}
