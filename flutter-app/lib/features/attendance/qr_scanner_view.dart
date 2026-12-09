import 'dart:async';

import 'package:material_ui/material_ui.dart';
import 'package:mobile_scanner/mobile_scanner.dart';
import 'package:permission_handler/permission_handler.dart';

import 'scanner_overlay.dart';
import 'camera_problem.dart';
import 'camera_start.dart';

/// Fullscreen camera with a square cutout, a torch toggle, Cancel, and the
/// typed-code fallback. [onCode] gets each QR's raw text once; while it runs
/// the camera is paused, and it returns whether to keep scanning.
///
/// The camera permission is asked for explicitly, and only then is the
/// controller started (`autoStart: false`). A start that fails or never
/// finishes shows [CameraProblem] with Retry instead of an endless spinner.
class QrScannerView extends StatefulWidget {
  const QrScannerView({
    super.key,
    required this.onCode,
    required this.onManualEntry,
  });

  final Future<bool> Function(String raw) onCode;
  final VoidCallback onManualEntry;

  @override
  State<QrScannerView> createState() => _QrScannerViewState();
}

class _QrScannerViewState extends State<QrScannerView>
    with WidgetsBindingObserver {
  final _controller = MobileScannerController(
    autoStart: false,
    formats: const [BarcodeFormat.qrCode],
    detectionSpeed: DetectionSpeed.noDuplicates,
  );
  bool _busy = false;
  bool _ready = false;
  bool _starting = false;
  CameraFailure? _failure;

  @override
  void initState() {
    super.initState();
    WidgetsBinding.instance.addObserver(this);
    // After the first frame, so the MobileScanner widget is attached.
    WidgetsBinding.instance.addPostFrameCallback((_) => _initScanner());
  }

  @override
  void dispose() {
    WidgetsBinding.instance.removeObserver(this);
    unawaited(_controller.dispose());
    super.dispose();
  }

  @override
  void didChangeAppLifecycleState(AppLifecycleState state) {
    if (state == AppLifecycleState.resumed) {
      // Back from Settings: start only if the camera is now allowed. Never
      // ask again here — closing the permission dialog also resumes the app.
      if (_failure?.isPermission ?? false) {
        Permission.camera.status.then((s) {
          if (s.isGranted && !_starting) _initScanner();
        });
      }
      if (_ready && !_busy && !_controller.value.isRunning) {
        unawaited(_controller.start().catchError((_) {}));
      }
    } else if (state == AppLifecycleState.paused && _ready) {
      unawaited(_controller.stop().catchError((_) {}));
    }
  }

  Future<void> _initScanner() async {
    if (_starting || !mounted) return;
    setState(() {
      _starting = true;
      _failure = null;
    });
    final failure = await startCamera(_controller);
    if (!mounted) return;
    setState(() {
      _starting = false;
      _ready = failure == null;
      _failure = failure;
    });
  }

  Future<void> _retry() async {
    try {
      await _controller.stop();
    } catch (_) {
      // Not running: nothing to stop.
    }
    await _initScanner();
  }

  Future<void> _detected(BarcodeCapture capture) async {
    final raw = capture.barcodes.firstOrNull?.rawValue;
    if (_busy || raw == null) return;
    _busy = true;
    await _controller.stop();
    final again = await widget.onCode(raw);
    if (!mounted) return;
    _busy = false;
    if (again) await _controller.start().catchError((_) {});
  }

  @override
  Widget build(BuildContext context) {
    return Stack(
      fit: StackFit.expand,
      children: [
        MobileScanner(
          controller: _controller,
          onDetect: _detected,
          placeholderBuilder: (_) => const ColoredBox(color: Colors.black),
          errorBuilder: (_, _) => const ColoredBox(color: Colors.black),
        ),
        // A camera error after a good start (e.g. taken by another app)
        // comes through the controller, not through _initScanner.
        ValueListenableBuilder(
          valueListenable: _controller,
          builder: (context, state, _) {
            final error = state.error;
            final failure =
                _failure ??
                (error == null || _starting
                    ? null
                    : CameraFailure.fromScanner(error));
            if (failure == null) {
              return ScannerOverlay(
                controller: _controller,
                starting: !_ready,
                onManualEntry: widget.onManualEntry,
              );
            }
            return CameraProblem(
              failure: failure,
              onRetry: _retry,
              onManualEntry: widget.onManualEntry,
            );
          },
        ),
      ],
    );
  }
}
