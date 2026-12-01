import '../../shared/models/lab_order.dart';

enum ResultFlag { low, normal, high }

/// Null when the value or the range is not comparable.
ResultFlag? classifyResult(String value, LabRange? range) {
  final number = double.tryParse(value.trim());
  if (number == null || !number.isFinite || range == null) return null;
  final (min, max) = (range.minValue, range.maxValue);
  if (min == null && max == null) return null;
  if (min != null && number < min) return ResultFlag.low;
  if (max != null && number > max) return ResultFlag.high;
  return ResultFlag.normal;
}

/// "13 – 17 g/dL", "< 200 mg/dL", "Negative / Positive".
String? formatRange(LabRange? range) {
  if (range == null) return null;
  final unit = range.unit == null ? '' : ' ${range.unit}';
  final text = range.textRange?.trim() ?? '';
  return switch ((range.minValue, range.maxValue)) {
    (final min?, final max?) => '${_number(min)} – ${_number(max)}$unit',
    (null, final max?) => '< ${_number(max)}$unit',
    (final min?, null) => '> ${_number(min)}$unit',
    _ => text.isEmpty ? null : text.split('|').join(' / '),
  };
}

/// Choices for a text or positive/negative result; empty means free text.
List<String> textOptions(LabItem item) {
  if (item.resultType == LabResultType.numeric) return const [];
  final raw = item.referenceRange?.textRange?.trim() ?? '';
  final separator = ['|', ',', '/'].firstWhere(raw.contains, orElse: () => '/');
  final options = [
    for (final part in raw.split(separator))
      if (part.trim().isNotEmpty) part.trim(),
  ];
  if (options.isNotEmpty) return options;
  return item.resultType == LabResultType.positiveNegative
      ? const ['Positive', 'Negative']
      : const [];
}

String _number(double value) =>
    value == value.roundToDouble() ? value.toStringAsFixed(0) : '$value';
