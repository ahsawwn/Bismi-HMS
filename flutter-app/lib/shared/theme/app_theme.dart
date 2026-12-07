import 'package:material_ui/material_ui.dart';

import 'theme_components.dart';

export 'tokens.dart';

/// Cards, sheets' inner panels, grouped rows (desktop `rounded-xl`).
const radiusCard = 12.0;

/// Inputs and buttons (desktop `rounded-lg`).
const radiusInput = 8.0;

/// Chips, badges, token labels (desktop `rounded-md`).
const radiusSmall = 6.0;

/// Top corners of bottom sheets.
const radiusSheet = 16.0;

/// Amber text for "due soon" states (vitals 2-4 h old, borderline readings).
/// Text-safe on light cards; [StatusTone.warning] is the bright fill.
const warningColor = Color(0xFFB45309);

/// Green text for "online" and other healthy states.
const successColor = Color(0xFF047857);

/// Bright status tones for dots, borders and fills (Tailwind 500/600 steps,
/// the same ones the desktop badges use). Too light for body text on white:
/// use [warningColor]/[successColor] there.
abstract final class StatusTone {
  static const success = Color(0xFF10B981);
  static const warning = Color(0xFFF59E0B);
  static const danger = Color(0xFFDC2626);
}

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
    background: Color(0xFFFAFAF9), // oklch(0.985 0.002 90)
    foreground: Color(0xFF1D1A16), // oklch(0.22 0.008 80)
    card: Color(0xFFFFFFFF),
    primary: Color(0xFF067D6E), // oklch(0.53 0.095 180)
    onPrimary: Color(0xFFFCFCFC),
    muted: Color(0xFFF4F3F0),
    mutedForeground: Color(0xFF6F6B65),
    accent: Color(0xFFE5F0ED),
    accentForeground: Color(0xFF172522),
    destructive: Color(0xFFD33A3C), // oklch(0.58 0.19 25)
    border: Color(0xFFE1DFDC),
  );

  static const dark = AppColors(
    brightness: Brightness.dark,
    background: Color(0xFF151411), // oklch(0.19 0.005 80)
    foreground: Color(0xFFF5F5F4),
    card: Color(0xFF22201D), // oklch(0.245 0.006 80)
    primary: Color(0xFF55BCAA), // oklch(0.73 0.1 180)
    onPrimary: Color(0xFF070D0B),
    muted: Color(0xFF262421),
    mutedForeground: Color(0xFFA6A49F),
    accent: Color(0xFF22322E),
    accentForeground: Color(0xFFF5F5F4),
    destructive: Color(0xFFEA6A64),
    border: Color(0x1CFFFFFF), // white 11%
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

ThemeData buildTheme(AppColors colors) => buildComponentTheme(colors);
