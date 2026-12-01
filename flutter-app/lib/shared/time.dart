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

/// "09:14" on this phone's clock.
String clockText(String stamp) {
  final at = parseServerTime(stamp);
  if (at == null) return '';
  return '${at.hour.toString().padLeft(2, '0')}:'
      '${at.minute.toString().padLeft(2, '0')}';
}

const _months = [
  'Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', //
  'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec',
];

/// "09:14" for today, "30 Nov, 09:14" before that.
String dateClockText(String stamp, {DateTime? now}) {
  final at = parseServerTime(stamp);
  if (at == null) return '';
  final clock = clockText(stamp);
  if (isoDate(at) == isoDate(now ?? DateTime.now())) return clock;
  return '${at.day} ${_months[at.month - 1]}, $clock';
}
