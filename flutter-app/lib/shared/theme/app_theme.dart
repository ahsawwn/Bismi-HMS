import 'package:material_ui/material_ui.dart';

const radiusCard = 8.0;
const radiusInput = 6.0;
const radiusSmall = 4.0;

/// Amber for "due soon" states (vitals 2-4 h old, borderline readings).
const warningColor = Color(0xFFB45309);

/// sRGB values of the oklch tokens in `src/styles/globals.css`.
class AppColors {
  const AppColors({
    required this.brightness,
    required this.background,
    required this.foreground,
    required this.card,
    required this.primary,
    required this.onPrimary,
    required this.muted,
    required this.mutedForeground,
    required this.accent,
    required this.accentForeground,
    required this.destructive,
    required this.border,
  });

  final Brightness brightness;
  final Color background, foreground, card, primary, onPrimary, muted;
  final Color mutedForeground, accent, accentForeground, destructive, border;

  static const light = AppColors(
    brightness: Brightness.light,
    background: Color(0xFFFAFAF9),
    foreground: Color(0xFF1D1A16),
    card: Color(0xFFFFFFFF),
    primary: Color(0xFF067D6E),
    onPrimary: Color(0xFFFCFCFC),
    muted: Color(0xFFF4F3F0),
    mutedForeground: Color(0xFF6F6B65),
    accent: Color(0xFFE5F0ED),
    accentForeground: Color(0xFF172522),
    destructive: Color(0xFFD33A3C),
    border: Color(0xFFE1DFDC),
  );

  static const dark = AppColors(
    brightness: Brightness.dark,
    background: Color(0xFF151411),
    foreground: Color(0xFFF5F5F4),
    card: Color(0xFF22201D),
    primary: Color(0xFF55BCAA),
    onPrimary: Color(0xFF070D0B),
    muted: Color(0xFF262421),
    mutedForeground: Color(0xFFA6A49F),
    accent: Color(0xFF22322E),
    accentForeground: Color(0xFFF5F5F4),
    destructive: Color(0xFFEA6A64),
    border: Color(0x1CFFFFFF),
  );

  ColorScheme get scheme =>
      ColorScheme.fromSeed(seedColor: primary, brightness: brightness).copyWith(
        primary: primary,
        onPrimary: onPrimary,
        secondaryContainer: accent,
        onSecondaryContainer: accentForeground,
        error: destructive,
        surface: background,
        onSurface: foreground,
        onSurfaceVariant: mutedForeground,
        surfaceContainer: card,
        surfaceContainerLow: card,
        surfaceContainerHighest: muted,
        outline: border,
        outlineVariant: border,
      );
}

ThemeData buildTheme(AppColors colors) {
  final button = RoundedRectangleBorder(
    borderRadius: BorderRadius.circular(radiusInput),
  );
  return ThemeData(
    colorScheme: colors.scheme,
    scaffoldBackgroundColor: colors.background,
    cardTheme: CardThemeData(
      color: colors.card,
      elevation: 0,
      margin: EdgeInsets.zero,
      clipBehavior: Clip.antiAlias,
      shape: RoundedRectangleBorder(
        borderRadius: BorderRadius.circular(radiusCard),
        side: BorderSide(color: colors.border),
      ),
    ),
    inputDecorationTheme: InputDecorationThemeData(
      border: OutlineInputBorder(
        borderRadius: BorderRadius.circular(radiusInput),
      ),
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
      ),
    ),
  );
}
