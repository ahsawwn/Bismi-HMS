import 'package:material_ui/material_ui.dart';

import '../../shared/theme/app_theme.dart';
import '../consult/consult_draft.dart';

/// Last 10 BP readings as a two-line sparkline (systolic + diastolic),
/// oldest to newest. No external chart package — this is the only chart
/// on the phone, so a small `CustomPainter` is simpler than a dependency.
class VitalsSparkline extends StatelessWidget {
  const VitalsSparkline({super.key, required this.readings});

  final List<Json> readings;

  @override
  Widget build(BuildContext context) {
    final withBp = readings
        .where((r) => r['bpSystolic'] != null && r['bpDiastolic'] != null)
        .toList();
    if (withBp.isEmpty) return const SizedBox.shrink();
    // Readings arrive newest first; the chart reads left-to-right in time.
    final last10 = withBp.take(10).toList().reversed.toList();
    final systolic = [for (final r in last10) (r['bpSystolic'] as num).toDouble()];
    final diastolic = [for (final r in last10) (r['bpDiastolic'] as num).toDouble()];
    final colors = Theme.of(context).colorScheme;
    return Card(
      child: Padding(
        padding: const EdgeInsets.all(12),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          spacing: 8,
          children: [
            Row(
              spacing: 16,
              children: [
                Text('Blood pressure trend', style: Theme.of(context).textTheme.titleSmall),
                _Legend(color: colors.primary, label: 'Systolic'),
                _Legend(color: StatusTone.warning, label: 'Diastolic'),
              ],
            ),
            SizedBox(
              height: 80,
              width: double.infinity,
              child: CustomPaint(
                painter: _SparklinePainter(
                  systolic: systolic,
                  diastolic: diastolic,
                  systolicColor: colors.primary,
                  diastolicColor: StatusTone.warning,
                ),
              ),
            ),
          ],
        ),
      ),
    );
  }
}

class _Legend extends StatelessWidget {
  const _Legend({required this.color, required this.label});

  final Color color;
  final String label;

  @override
  Widget build(BuildContext context) => Row(
    mainAxisSize: MainAxisSize.min,
    spacing: 4,
    children: [
      Container(width: 10, height: 10, decoration: BoxDecoration(color: color, shape: BoxShape.circle)),
      Text(label, style: Theme.of(context).textTheme.bodySmall),
    ],
  );
}

class _SparklinePainter extends CustomPainter {
  _SparklinePainter({
    required this.systolic,
    required this.diastolic,
    required this.systolicColor,
    required this.diastolicColor,
  });

  final List<double> systolic;
  final List<double> diastolic;
  final Color systolicColor;
  final Color diastolicColor;

  @override
  void paint(Canvas canvas, Size size) {
    final all = [...systolic, ...diastolic];
    final min = all.reduce((a, b) => a < b ? a : b) - 5;
    final max = all.reduce((a, b) => a > b ? a : b) + 5;
    final range = (max - min).clamp(1, double.infinity);

    double y(double value) => size.height - ((value - min) / range) * size.height;
    double x(int index, int count) =>
        count <= 1 ? 0 : size.width * index / (count - 1);

    void drawLine(List<double> values, Color color) {
      final paint = Paint()
        ..color = color
        ..strokeWidth = 2
        ..style = PaintingStyle.stroke
        ..strokeCap = StrokeCap.round;
      final path = Path();
      for (var i = 0; i < values.length; i++) {
        final point = Offset(x(i, values.length), y(values[i]));
        if (i == 0) {
          path.moveTo(point.dx, point.dy);
        } else {
          path.lineTo(point.dx, point.dy);
        }
        canvas.drawCircle(point, 2.5, Paint()..color = color);
      }
      canvas.drawPath(path, paint);
    }

    drawLine(systolic, systolicColor);
    drawLine(diastolic, diastolicColor);
  }

  @override
  bool shouldRepaint(_SparklinePainter oldDelegate) =>
      oldDelegate.systolic != systolic || oldDelegate.diastolic != diastolic;
}
