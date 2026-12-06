import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../features/auth/auth_controller.dart';
import '../../features/auth/auth_state.dart';
import '../api/connection_status.dart';
import '../theme/app_theme.dart';

/// Green online, amber reconnecting, red offline.
class ConnectionDot extends ConsumerWidget {
  const ConnectionDot({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final scheme = Theme.of(context).colorScheme;
    final dark = Theme.of(context).brightness == Brightness.dark;
    final (color, label) = switch (ref.watch(connectionStatusProvider)) {
      ConnectionStatus.online => (
        dark ? const Color(0xFF4ADE80) : successColor,
        'Connected',
      ),
      ConnectionStatus.offline => (scheme.error, 'Server unreachable'),
      ConnectionStatus.unknown => (
        dark ? const Color(0xFFFBBF24) : warningColor,
        'Reconnecting',
      ),
    };
    return Tooltip(
      message: label,
      child: SizedBox.square(
        dimension: 32,
        child: Center(
          child: Container(
            width: 10,
            height: 10,
            decoration: BoxDecoration(color: color, shape: BoxShape.circle),
            child: Semantics(label: label),
          ),
        ),
      ),
    );
  }
}

/// The signed-in user's initials; opens the Profile tab.
class ProfileAvatar extends ConsumerWidget {
  const ProfileAvatar({super.key, required this.onTap});

  final VoidCallback? onTap;

  static String initials(String name) {
    final parts = name.trim().split(RegExp(r'\s+')).where((p) => p.isNotEmpty);
    final letters = parts.take(2).map((p) => p[0].toUpperCase()).join();
    return letters.isEmpty ? '?' : letters;
  }

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final scheme = Theme.of(context).colorScheme;
    final auth = ref.watch(authProvider);
    final name = auth is SignedIn ? auth.user.fullName : '';
    return IconButton(
      tooltip: name.isEmpty ? 'Profile' : 'Profile · $name',
      onPressed: onTap,
      icon: CircleAvatar(
        radius: 16,
        backgroundColor: scheme.secondaryContainer,
        foregroundColor: scheme.onSecondaryContainer,
        child: Text(
          initials(name),
          style: const TextStyle(fontSize: 12, fontWeight: FontWeight.w600),
        ),
      ),
    );
  }
}
