import 'package:material_ui/material_ui.dart';

import 'app_theme.dart';
import 'page_transition.dart';
import 'theme_text.dart';

/// Component themes matching the desktop shadcn look. Material 3 stays on
/// (turning it off brings back the deprecated M2 widgets), but its generic
/// defaults are replaced: no surface tint, no colour shift under a scrolled
/// app bar, plain ripples, flat bordered cards and filled borderless inputs.
ThemeData buildComponentTheme(AppColors c) {
  final scheme = c.scheme.copyWith(surfaceTint: Colors.transparent);
  final control = BorderRadius.circular(radiusInput);
  final button = RoundedRectangleBorder(borderRadius: control);
  final base = ThemeData(colorScheme: scheme, brightness: c.brightness);
  final text = buildTextTheme(base.textTheme, c);
  // Component styles start from the body style, so they keep its font family.
  TextStyle font(TextStyle style) => text.bodyMedium!.merge(style);
  OutlineInputBorder line(Color color, [double width = 1]) =>
      OutlineInputBorder(
        borderRadius: control,
        borderSide: BorderSide(color: color, width: width),
      );
  const transitions = FadeSlidePageTransitionsBuilder();
  return base.copyWith(
    scaffoldBackgroundColor: c.background,
    splashFactory: InkRipple.splashFactory,
    materialTapTargetSize: MaterialTapTargetSize.padded,
    textTheme: text,
    pageTransitionsTheme: const PageTransitionsTheme(
      builders: {
        TargetPlatform.android: transitions,
        TargetPlatform.iOS: transitions,
      },
    ),
    appBarTheme: AppBarTheme(
      toolbarHeight: 56,
      backgroundColor: c.background,
      foregroundColor: c.foreground,
      elevation: 0,
      scrolledUnderElevation: 0,
      surfaceTintColor: Colors.transparent,
      centerTitle: false,
      systemOverlayStyle: overlayStyle(c),
      shape: Border(bottom: BorderSide(color: c.border)),
      titleTextStyle: font(AppText.appBar).copyWith(color: c.foreground),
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
      minLeadingWidth: 24,
      contentPadding: const EdgeInsets.symmetric(horizontal: AppSpace.lg),
      shape: RoundedRectangleBorder(
        borderRadius: BorderRadius.circular(radiusCard),
      ),
      titleTextStyle: font(AppText.rowTitle).copyWith(color: c.foreground),
      subtitleTextStyle: font(AppText.rowSubtitle)
          .copyWith(color: c.mutedForeground),
      iconColor: c.mutedForeground,
    ),
    dividerTheme: DividerThemeData(
      color: c.foreground.withValues(alpha: 0.08),
      thickness: 1,
      space: 1,
    ),
    inputDecorationTheme: InputDecorationThemeData(
      filled: true,
      fillColor: c.muted,
      isDense: false,
      contentPadding: const EdgeInsets.symmetric(horizontal: 14, vertical: 16),
      constraints: const BoxConstraints(minHeight: 52),
      border: line(Colors.transparent),
      enabledBorder: line(Colors.transparent),
      focusedBorder: line(c.primary, 1.5),
      errorBorder: line(c.destructive),
      focusedErrorBorder: line(c.destructive, 1.5),
      labelStyle: font(AppText.label).copyWith(color: c.mutedForeground),
      floatingLabelStyle: font(AppText.label).copyWith(color: c.foreground),
      hintStyle: font(AppText.body).copyWith(color: c.mutedForeground),
      errorStyle: font(AppText.caption).copyWith(color: c.destructive),
      helperStyle: font(AppText.caption).copyWith(color: c.mutedForeground),
    ),
    filledButtonTheme: FilledButtonThemeData(
      style: FilledButton.styleFrom(
        shape: button,
        minimumSize: const Size.fromHeight(48),
        textStyle: text.labelLarge,
      ),
    ),
    outlinedButtonTheme: OutlinedButtonThemeData(
      style: OutlinedButton.styleFrom(
        shape: button,
        minimumSize: const Size.fromHeight(48),
        side: BorderSide(color: c.border),
        textStyle: text.labelLarge,
      ),
    ),
    textButtonTheme: TextButtonThemeData(
      style: TextButton.styleFrom(
        shape: button,
        minimumSize: const Size(minTapTarget, 48),
      ),
    ),
    iconButtonTheme: IconButtonThemeData(
      style: IconButton.styleFrom(minimumSize: const Size(48, 48)),
    ),
    floatingActionButtonTheme: FloatingActionButtonThemeData(
      elevation: 2,
      highlightElevation: 2,
      backgroundColor: c.primary,
      foregroundColor: c.onPrimary,
      shape: RoundedRectangleBorder(
        borderRadius: BorderRadius.circular(radiusCard),
      ),
    ),
    dialogTheme: DialogThemeData(
      backgroundColor: c.card,
      surfaceTintColor: Colors.transparent,
      titleTextStyle: font(AppText.heading)
          .copyWith(fontSize: 17, color: c.foreground),
      contentTextStyle: font(AppText.body).copyWith(color: c.mutedForeground),
      shape: RoundedRectangleBorder(
        borderRadius: BorderRadius.circular(radiusCard),
      ),
    ),
    bottomSheetTheme: BottomSheetThemeData(
      backgroundColor: c.card,
      surfaceTintColor: Colors.transparent,
      showDragHandle: true,
      dragHandleColor: c.mutedForeground.withValues(alpha: 0.4),
      dragHandleSize: const Size(36, 4),
      shape: const RoundedRectangleBorder(
        borderRadius: BorderRadius.vertical(top: Radius.circular(radiusSheet)),
      ),
    ),
    chipTheme: ChipThemeData(
      shape: RoundedRectangleBorder(
        borderRadius: BorderRadius.circular(radiusSmall),
      ),
      side: BorderSide(color: c.border),
      labelStyle: font(AppText.label).copyWith(color: c.foreground),
    ),
    tabBarTheme: TabBarThemeData(
      labelColor: c.primary,
      unselectedLabelColor: c.mutedForeground,
      indicatorColor: c.primary,
      dividerColor: c.border,
      labelStyle: font(AppText.label).copyWith(fontWeight: FontWeight.w600),
      unselectedLabelStyle: font(AppText.label),
    ),
    snackBarTheme: SnackBarThemeData(
      behavior: SnackBarBehavior.floating,
      shape: RoundedRectangleBorder(borderRadius: control),
    ),
  );
}
