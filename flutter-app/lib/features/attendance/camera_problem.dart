import 'package:material_ui/material_ui.dart';
import 'package:mobile_scanner/mobile_scanner.dart';
import 'package:permission_handler/permission_handler.dart';

/// Why the camera is not showing a preview.
class CameraFailure {
  const CameraFailure._(
    this.title,
    this.body, {
    this.settings = false,
    this.isPermission = false,
    this.canRetry = true,
  });

  static const denied = CameraFailure._(
    'Camera access is off',
    'Bismi needs the camera to scan the attendance QR. Tap Retry and allow '
        'it, or type the 6-digit code shown under the QR.',
    isPermission: true,
  );
  static const blocked = CameraFailure._(
    'Camera access is blocked',
    'Allow the camera in Settings → Apps → Bismi → Permissions, then come '
        'back — or type the 6-digit code shown under the QR.',
    settings: true,
    isPermission: true,
  );
  static const timeout = CameraFailure._(
    "The camera didn't start",
    'It took too long to open. Tap Retry, or type the 6-digit code instead.',
  );
  static const unsupported = CameraFailure._(
    'No camera on this phone',
    'Type the 6-digit code shown under the QR on the reception screen.',
    canRetry: false,
  );

  factory CameraFailure.other(String detail) => CameraFailure._(
    "The camera didn't start",
    'Camera error: $detail\nTap Retry, or type the 6-digit code instead.',
  );

  factory CameraFailure.fromScanner(MobileScannerException error) =>
      switch (error.errorCode) {
        MobileScannerErrorCode.permissionDenied => blocked,
        MobileScannerErrorCode.unsupported => unsupported,
        _ => CameraFailure.other(error.errorCode.name),
      };

  final String title;
  final String body;
  final bool settings;
  final bool isPermission;
  final bool canRetry;
}

/// Full-screen camera error: the reason, Enter code manually, Retry and
/// (when blocked) Open Settings.
class CameraProblem extends StatelessWidget {
  const CameraProblem({
    super.key,
    required this.failure,
    required this.onRetry,
    required this.onManualEntry,
  });

  final CameraFailure failure;
  final VoidCallback onRetry;
  final VoidCallback onManualEntry;

  @override
  Widget build(BuildContext context) {
    return ColoredBox(
      color: Theme.of(context).colorScheme.surface,
      child: SafeArea(
        child: Stack(
          children: [
            IconButton(
              tooltip: 'Cancel',
              onPressed: () => Navigator.maybePop(context),
              icon: const Icon(Icons.close),
            ),
            Center(
              child: Padding(
                padding: const EdgeInsets.all(24),
                child: Column(
                  mainAxisSize: MainAxisSize.min,
                  children: [
                    const Icon(Icons.no_photography_outlined, size: 48),
                    const SizedBox(height: 12),
                    Text(
                      failure.title,
                      style: Theme.of(context).textTheme.titleMedium,
                    ),
                    const SizedBox(height: 8),
                    Text(failure.body, textAlign: TextAlign.center),
                    const SizedBox(height: 20),
                    FilledButton(
                      onPressed: onManualEntry,
                      child: const Text('Enter code manually'),
                    ),
                    if (failure.canRetry)
                      OutlinedButton(
                        onPressed: onRetry,
                        child: const Text('Retry'),
                      ),
                    if (failure.settings)
                      TextButton(
                        onPressed: openAppSettings,
                        child: const Text('Open Settings'),
                      ),
                  ],
                ),
              ),
            ),
          ],
        ),
      ),
    );
  }
}
