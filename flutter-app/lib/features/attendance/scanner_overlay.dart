import 'package:material_ui/material_ui.dart';
import 'package:mobile_scanner/mobile_scanner.dart';

import 'scanner_parts.dart';

/// Cutout, top bar (Cancel, torch), hint and the always-visible "enter code"
/// fallback. While [starting], a small spinner sits in the window; it goes
/// away as soon as the camera runs (or the view switches to an error).
class ScannerOverlay extends StatelessWidget {
  const ScannerOverlay({
    super.key,
    required this.controller,
    required this.starting,
    required this.onManualEntry,
  });

  final MobileScannerController controller;
  final bool starting;
  final VoidCallback onManualEntry;

  @override
  Widget build(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
    return Stack(
      fit: StackFit.expand,
      children: [
        IgnorePointer(child: CustomPaint(painter: ScanCutout(scheme.primary))),
        if (starting)
          const Center(
            child: Column(
              mainAxisSize: MainAxisSize.min,
              children: [
                CircularProgressIndicator(color: Colors.white),
                SizedBox(height: 12),
                Text('Starting camera…', style: TextStyle(color: Colors.white)),
              ],
            ),
          ),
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
                    valueListenable: controller,
                    builder: (context, state, _) => IconButton(
                      tooltip: 'Torch',
                      color: Colors.white,
                      onPressed: state.isRunning
                          ? controller.toggleTorch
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
              OutlinedButton.icon(
                style: OutlinedButton.styleFrom(
                  foregroundColor: Colors.white,
                  side: const BorderSide(color: Colors.white70),
                ),
                onPressed: onManualEntry,
                icon: const Icon(Icons.dialpad),
                label: const Text('Enter code manually'),
              ),
              const SizedBox(height: 16),
            ],
          ),
        ),
      ],
    );
  }
}
