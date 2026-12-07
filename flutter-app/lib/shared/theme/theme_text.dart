import 'package:flutter/services.dart';
import 'package:material_ui/material_ui.dart';

import 'app_theme.dart';

/// [AppText] mapped onto Material's text slots, coloured for [c].
TextTheme buildTextTheme(TextTheme base, AppColors c) {
  TextStyle? tone(TextStyle? slot, TextStyle style, [Color? color]) =>
      slot?.merge(style).copyWith(color: color ?? c.foreground);
  return base.copyWith(
    displaySmall: tone(base.displaySmall, AppText.display),
    headlineSmall: tone(base.headlineSmall, AppText.title),
    titleLarge: tone(base.titleLarge, AppText.title),
    titleMedium: tone(base.titleMedium, AppText.heading),
    titleSmall: tone(base.titleSmall, AppText.subtitle),
    bodyLarge: tone(base.bodyLarge, const TextStyle(fontSize: 16)),
    bodyMedium: tone(base.bodyMedium, AppText.body),
    bodySmall: tone(base.bodySmall, AppText.caption, c.mutedForeground),
    labelLarge: tone(
      base.labelLarge,
      const TextStyle(fontSize: 14, fontWeight: FontWeight.w600),
    ),
    labelMedium: tone(base.labelMedium, AppText.label),
    labelSmall: tone(base.labelSmall, AppText.caption, c.mutedForeground),
  );
}

/// Status and navigation bar icons that read on the app's own background.
/// The bars themselves are transparent (Android 15 draws edge to edge).
SystemUiOverlayStyle overlayStyle(AppColors c) {
  final dark = c.brightness == Brightness.dark;
  return SystemUiOverlayStyle(
    statusBarColor: Colors.transparent,
    statusBarIconBrightness: dark ? Brightness.light : Brightness.dark,
    statusBarBrightness: c.brightness,
    systemNavigationBarColor: c.card,
    systemNavigationBarDividerColor: c.border,
    systemNavigationBarIconBrightness: dark
        ? Brightness.light
        : Brightness.dark,
  );
}
