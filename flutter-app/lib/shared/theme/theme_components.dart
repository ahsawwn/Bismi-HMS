import 'package:material_ui/material_ui.dart';

import 'app_theme.dart';

/// Component themes matching the desktop shadcn look. Material 3 stays on
/// (turning it off brings back the deprecated M2 widgets), but its generic
/// defaults are replaced: no surface tint, no colour shift under a scrolled
/// app bar, plain ripples, flat bordered cards and filled borderless inputs.
ThemeData buildComponentTheme(AppColors c) {
  final scheme = c.scheme.copyWith(surfaceTint: Colors.transparent);
  final small = BorderRadius.circular(radiusInput);
  final button = RoundedRectangleBorder(borderRadius: small);
  final base = ThemeData(colorScheme: scheme, brightness: c.brightness);
  final text = base.textTheme.copyWith(
    titleMedium: base.textTheme.titleMedium?.copyWith(
      fontSize: 16,
      fontWeight: FontWeight.w600,
    ),
    labelMedium: base.textTheme.labelMedium?.copyWith(
      fontSize: 13,
      fontWeight: FontWeight.w500,
    ),
  );
  OutlineInputBorder line(Color color, [double width = 1]) =>
      OutlineInputBorder(
        borderRadius: small,
        borderSide: BorderSide(color: color, width: width),
      );
  return base.copyWith(
    scaffoldBackgroundColor: c.background,
    splashFactory: InkRipple.splashFactory,
    materialTapTargetSize: MaterialTapTargetSize.padded,
    textTheme: text,
    appBarTheme: AppBarTheme(
      toolbarHeight: 56,
      backgroundColor: c.card,
      foregroundColor: c.foreground,
      elevation: 0,
      scrolledUnderElevation: 0,
      surfaceTintColor: Colors.transparent,
      shape: Border(bottom: BorderSide(color: c.border)),
      titleTextStyle: text.titleMedium?.copyWith(color: c.foreground),
    ),
    navigationBarTheme: NavigationBarThemeData(
      height: 64,
      backgroundColor: c.card,
      surfaceTintColor: Colors.transparent,
      elevation: 0,
      indicatorColor: c.accent,
      indicatorShape: RoundedRectangleBorder(
        borderRadius: BorderRadius.circular(radiusCard),
      ),
      labelBehavior: NavigationDestinationLabelBehavior.alwaysShow,
      iconTheme: WidgetStateProperty.resolveWith(
        (states) => IconThemeData(
          size: 24,
          color: states.contains(WidgetState.selected)
              ? c.primary
              : c.mutedForeground,
        ),
      ),
      labelTextStyle: WidgetStateProperty.resolveWith(
        (states) => TextStyle(
          fontSize: 11,
          fontWeight: states.contains(WidgetState.selected)
              ? FontWeight.w600
              : FontWeight.w500,
          color: states.contains(WidgetState.selected)
              ? c.primary
              : c.mutedForeground,
        ),
      ),
    ),
    cardTheme: CardThemeData(
      color: c.card,
      elevation: 0,
      margin: EdgeInsets.zero,
      clipBehavior: Clip.antiAlias,
      shape: RoundedRectangleBorder(
        borderRadius: BorderRadius.circular(radiusCard),
        side: BorderSide(color: c.border),
      ),
    ),
    listTileTheme: ListTileThemeData(
      minTileHeight: 72,
      contentPadding: const EdgeInsets.symmetric(horizontal: 16),
      titleTextStyle: TextStyle(
        fontSize: 15,
        fontWeight: FontWeight.w600,
        color: c.foreground,
      ),
      subtitleTextStyle: TextStyle(fontSize: 13, color: c.mutedForeground),
      iconColor: c.mutedForeground,
    ),
    dividerTheme: DividerThemeData(
      color: c.mutedForeground.withValues(alpha: 0.2),
      thickness: 1,
      space: 1,
    ),
    inputDecorationTheme: InputDecorationThemeData(
      filled: true,
      fillColor: c.muted,
      isDense: false,
      contentPadding: const EdgeInsets.symmetric(horizontal: 12, vertical: 14),
      constraints: const BoxConstraints(minHeight: 48),
      border: line(Colors.transparent),
      enabledBorder: line(Colors.transparent),
      focusedBorder: line(c.primary, 1.5),
      errorBorder: line(c.destructive),
      focusedErrorBorder: line(c.destructive, 1.5),
      labelStyle: TextStyle(
        fontSize: 13,
        fontWeight: FontWeight.w500,
        color: c.mutedForeground,
      ),
      floatingLabelStyle: TextStyle(
        fontSize: 13,
        fontWeight: FontWeight.w500,
        color: c.foreground,
      ),
      errorStyle: TextStyle(fontSize: 12, color: c.destructive),
      helperStyle: TextStyle(fontSize: 12, color: c.mutedForeground),
    ),
    filledButtonTheme: FilledButtonThemeData(
      style: FilledButton.styleFrom(
        shape: button,
        minimumSize: const Size.fromHeight(48),
      ),
    ),
    outlinedButtonTheme: OutlinedButtonThemeData(
      style: OutlinedButton.styleFrom(
        shape: button,
        minimumSize: const Size.fromHeight(48),
        side: BorderSide(color: c.border),
      ),
    ),
    textButtonTheme: TextButtonThemeData(
      style: TextButton.styleFrom(
        shape: button,
        minimumSize: const Size(48, 48),
      ),
    ),
    iconButtonTheme: IconButtonThemeData(
      style: IconButton.styleFrom(minimumSize: const Size(48, 48)),
    ),
    dialogTheme: DialogThemeData(
      backgroundColor: c.card,
      surfaceTintColor: Colors.transparent,
      shape: RoundedRectangleBorder(
        borderRadius: BorderRadius.circular(radiusCard),
      ),
    ),
    bottomSheetTheme: BottomSheetThemeData(
      backgroundColor: c.card,
      surfaceTintColor: Colors.transparent,
      showDragHandle: true,
      shape: const RoundedRectangleBorder(
        borderRadius: BorderRadius.vertical(top: Radius.circular(radiusCard)),
      ),
    ),
    chipTheme: ChipThemeData(
      shape: RoundedRectangleBorder(
        borderRadius: BorderRadius.circular(radiusSmall),
      ),
      side: BorderSide(color: c.border),
    ),
    snackBarTheme: SnackBarThemeData(
      behavior: SnackBarBehavior.floating,
      shape: RoundedRectangleBorder(borderRadius: small),
    ),
  );
}
