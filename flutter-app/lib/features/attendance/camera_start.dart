import 'dart:async';

import 'package:mobile_scanner/mobile_scanner.dart';
import 'package:permission_handler/permission_handler.dart';

import 'camera_problem.dart';

/// Asks for the camera permission, and only once it is granted starts
/// [controller]. Returns null when the preview runs, else why it does not.
/// Starting before the permission is granted fails silently on some Android
/// 13+ phones and leaves the scanner on its placeholder for good.
Future<CameraFailure?> startCamera(
  MobileScannerController controller, {
  Duration timeout = const Duration(seconds: 6),
}) async {
  final status = await Permission.camera.request();
  if (!status.isGranted) {
    return status.isPermanentlyDenied
        ? CameraFailure.blocked
        : CameraFailure.denied;
  }
  try {
    await controller.start().timeout(timeout);
    final error = controller.value.error;
    return error == null ? null : CameraFailure.fromScanner(error);
  } on TimeoutException {
    return CameraFailure.timeout;
  } on MobileScannerException catch (error) {
    return CameraFailure.fromScanner(error);
  } catch (error) {
    return CameraFailure.other(error.toString());
  }
}
