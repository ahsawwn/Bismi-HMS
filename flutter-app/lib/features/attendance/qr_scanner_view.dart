import 'package:material_ui/material_ui.dart';
import 'package:mobile_scanner/mobile_scanner.dart';

import 'scanner_parts.dart';

/// Fullscreen camera with a square cutout, a torch toggle, Cancel, and the
/// typed-code fallback. [onCode] gets each QR's raw text once; while it runs
/// the camera is paused, and it returns whether to keep scanning.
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

class _QrScannerViewState extends State<QrScannerView> {
  final _controller = MobileScannerController(
    formats: const [BarcodeFormat.qrCode],
    detectionSpeed: DetectionSpeed.noDuplicates,
  );
  bool _busy = false;

  @override
  void dispose() {
    _controller.dispose();
    super.dispose();
  }

  Future<void> _detected(BarcodeCapture capture) async {
    final raw = capture.barcodes.firstOrNull?.rawValue;
    if (_busy || raw == null) return;
    _busy = true;
    await _controller.stop();
    final again = await widget.onCode(raw);
    if (!mounted) return;
    _busy = false;
    if (again) await _controller.start();
  }

  @override
  Widget build(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
    return Stack(
      fit: StackFit.expand,
      children: [
        MobileScanner(
          controller: _controller,
          onDetect: _detected,
          errorBuilder: (context, error) =>
              CameraProblem(error: error, onManualEntry: widget.onManualEntry),
        ),
        IgnorePointer(child: CustomPaint(painter: ScanCutout(scheme.primary))),
        SafeArea(
          child: Column(
            children: [
              Row(
                children: [
                  IconButton(
                    tooltip: 'Cancel',
                    color: Colors.white,
                    onPressed: () => Navigator.maybePop(context),
                    icon: const Icon(Icons.close),
                  ),
                  const Spacer(),
                  ValueListenableBuilder(
                    valueListenable: _controller,
                    builder: (context, state, _) => IconButton(
                      tooltip: 'Torch',
                      color: Colors.white,
                      onPressed: state.isRunning
                          ? _controller.toggleTorch
                          : null,
                      icon: Icon(
                        state.torchState == TorchState.on
                            ? Icons.flash_on
                            : Icons.flash_off,
                      ),
                    ),
                  ),
                ],
              ),
              const Spacer(),
              const Padding(
                padding: EdgeInsets.symmetric(horizontal: 24),
                child: Text(
                  'Point at the QR code on the reception screen',
                  textAlign: TextAlign.center,
                  style: TextStyle(color: Colors.white, fontSize: 16),
                ),
              ),
              const SizedBox(height: 12),
              TextButton(
                style: TextButton.styleFrom(foregroundColor: Colors.white),
                onPressed: widget.onManualEntry,
                child: const Text('Having trouble? Enter 6-digit code'),
              ),
              const SizedBox(height: 16),
            ],
          ),
        ),
      ],
    );
  }
}
