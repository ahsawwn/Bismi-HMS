import 'package:material_ui/material_ui.dart';

/// Spacing scale. Use these instead of bare numbers in new layout code.
abstract final class AppSpace {
  static const xs = 4.0;
  static const sm = 8.0;
  static const md = 12.0;
  static const lg = 16.0;
  static const xl = 24.0;
  static const xxl = 32.0;
}

/// Motion. Short, eased out, never bouncing or overshooting.
abstract final class AppMotion {
  static const page = Duration(milliseconds: 200);
  static const press = Duration(milliseconds: 100);
  static const sheet = Duration(milliseconds: 250);
  static const shimmer = Duration(milliseconds: 1200);
  static const curve = Curves.easeOutCubic;
}

/// Minimum square for anything tappable.
const minTapTarget = 44.0;

/// Type scale (system font: Roboto on Android). The theme maps these onto
/// [TextTheme]; reach for them directly only where no text-theme slot fits.
abstract final class AppText {
  static const display = TextStyle(
    fontSize: 28,
    fontWeight: FontWeight.w600,
    height: 1.15,
    letterSpacing: -0.4,
  );
  static const title = TextStyle(fontSize: 20, fontWeight: FontWeight.w600);
  static const appBar = TextStyle(fontSize: 18, fontWeight: FontWeight.w600);
  static const heading = TextStyle(fontSize: 16, fontWeight: FontWeight.w600);
  static const subtitle = TextStyle(fontSize: 16, fontWeight: FontWeight.w500);
  static const rowTitle = TextStyle(fontSize: 15, fontWeight: FontWeight.w600);
  static const body = TextStyle(fontSize: 14, fontWeight: FontWeight.w400);
  static const rowSubtitle = TextStyle(fontSize: 13);
  static const label = TextStyle(fontSize: 13, fontWeight: FontWeight.w500);
  static const caption = TextStyle(fontSize: 12, fontWeight: FontWeight.w400);

  /// Figures that line up in columns: tokens, counts, readings, money.
  static const tabular = [FontFeature.tabularFigures()];

  /// Money, when a screen ever shows it (doctors, lab and nurses never do).
  static const money = TextStyle(
    fontSize: 15,
    fontWeight: FontWeight.w600,
    fontFeatures: tabular,
  );
}
