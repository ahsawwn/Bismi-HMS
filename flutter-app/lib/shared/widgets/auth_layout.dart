import 'package:material_ui/material_ui.dart';

import '../../app/app.dart' show hospitalName;

/// Centred column for the screens shown before the main navigation.
class AuthLayout extends StatelessWidget {
  const AuthLayout({
    super.key,
    required this.title,
    required this.children,
    this.subtitle,
  });

  final String title;
  final String? subtitle;
  final List<Widget> children;

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    return Scaffold(
      body: SafeArea(
        child: Center(
          child: SingleChildScrollView(
            padding: const EdgeInsets.all(24),
            child: ConstrainedBox(
              constraints: const BoxConstraints(maxWidth: 420),
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.stretch,
                spacing: 16,
                children: [
                  Text(
                    hospitalName,
                    style: theme.textTheme.titleSmall?.copyWith(
                      color: theme.colorScheme.primary,
                    ),
                  ),
                  Text(title, style: theme.textTheme.headlineSmall),
                  if (subtitle case final text?)
                    Text(text, style: theme.textTheme.bodySmall),
                  ...children,
                ],
              ),
            ),
          ),
        ),
      ),
    );
  }
}
