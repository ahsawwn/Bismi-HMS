import 'package:material_ui/material_ui.dart';
import 'package:mobile_scanner/mobile_scanner.dart';
import 'package:permission_handler/permission_handler.dart';

/// Dark scrim with a rounded square window in the middle.
class ScanCutout extends CustomPainter {
  const ScanCutout(this.frame);

  final Color frame;

  @override
  void paint(Canvas canvas, Size size) {
    final side = size.shortestSide * 0.68;
    final window = RRect.fromRectAndRadius(
      Rect.fromCenter(
        center: size.center(Offset.zero),
        width: side,
        height: side,
      ),
      const Radius.circular(16),
    );
    final scrim = Path.combine(
      PathOperation.difference,
      Path()..addRect(Offset.zero & size),
      Path()..addRRect(window),
    );
    canvas.drawPath(
      scrim,
      Paint()..color = Colors.black.withValues(alpha: 0.55),
    );
    canvas.drawRRect(
      window,
      Paint()
        ..color = frame
        ..style = PaintingStyle.stroke
        ..strokeWidth = 3,
    );
  }

  @override
  bool shouldRepaint(ScanCutout old) => old.frame != frame;
}

class CameraProblem extends StatelessWidget {
  const CameraProblem({
    super.key,
    required this.error,
    required this.onManualEntry,
  });

  final MobileScannerException error;
  final VoidCallback onManualEntry;

  @override
  Widget build(BuildContext context) {
    final (title, body, settings) = switch (error.errorCode) {
      MobileScannerErrorCode.permissionDenied => (
        'Camera access is off',
        'Allow the camera for Bismi in Settings → Apps → Bismi → Permissions, '
            'or type the 6-digit code shown under the QR.',
        true,
      ),
      MobileScannerErrorCode.unsupported => (
        'No camera on this phone',
        'Type the 6-digit code shown under the QR on the reception screen.',
        false,
      ),
      _ => (
        "The camera didn't start",
        'Close this screen and try again, or type the 6-digit code instead.',
        false,
      ),
    };
    return ColoredBox(
      color: Theme.of(context).colorScheme.surface,
      child: Center(
        child: Padding(
          padding: const EdgeInsets.all(24),
          child: Column(
            mainAxisSize: MainAxisSize.min,
            children: [
              const Icon(Icons.no_photography_outlined, size: 48),
              const SizedBox(height: 12),
              Text(title, style: Theme.of(context).textTheme.titleMedium),
              const SizedBox(height: 8),
              Text(body, textAlign: TextAlign.center),
              const SizedBox(height: 20),
              FilledButton(
                onPressed: onManualEntry,
                child: const Text('Enter 6-digit code'),
              ),
              if (settings)
                TextButton(
                  onPressed: openAppSettings,
                  child: const Text('Open Settings'),
                ),
            ],
          ),
        ),
      ),
    );
  }
}
