/// Server stamps are either RFC 3339 or SQLite's zone-less `datetime('now')`,
/// which is UTC.
DateTime? parseServerTime(String value) {
  final text = value.trim().replaceFirst(' ', 'T');
  final hasZone = RegExp(r'(Z|[+-]\d\d:?\d\d)$').hasMatch(text);
  return DateTime.tryParse(hasZone ? text : '${text}Z')?.toLocal();
}

/// "Just now", "12 min", "1 h 05 min".
String waitText(String since, {DateTime? now}) {
  final start = parseServerTime(since);
  if (start == null) return '';
  final minutes = (now ?? DateTime.now()).difference(start).inMinutes;
  if (minutes < 1) return 'Just now';
  if (minutes < 60) return '$minutes min';
  final rest = (minutes % 60).toString().padLeft(2, '0');
  return '${minutes ~/ 60} h $rest min';
}

String isoDate(DateTime date) =>
    '${date.year}-${date.month.toString().padLeft(2, '0')}-'
    '${date.day.toString().padLeft(2, '0')}';
