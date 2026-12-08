/// Attendance actions a scan or a typed station code can perform.
enum AttendanceAction {
  checkIn('check_in', 'Check in'),
  checkOut('check_out', 'Check out'),
  pause('pause', 'Pause'),
  resume('resume', 'Resume'),
  shiftClose('shift_close', 'Close shift');

  const AttendanceAction(this.wire, this.label);

  final String wire;
  final String label;

  static AttendanceAction? fromWire(Object? value) {
    for (final action in values) {
      if (action.wire == value) return action;
    }
    return null;
  }
}

/// `get_my_attendance_state`: where I stand and what a scan could do.
class AttendanceState {
  const AttendanceState({
    required this.checkedIn,
    required this.paused,
    required this.workedMinutes,
    required this.choices,
    required this.qrEnabled,
    this.checkInAt,
    this.shiftId,
    this.pendingOverride,
  });

  factory AttendanceState.fromJson(Map<String, dynamic> json) {
    final worked = json['worked'] as Map<String, dynamic>? ?? const {};
    final pending = json['pendingOverride'] as Map<String, dynamic>?;
    return AttendanceState(
      checkedIn: json['checkedIn'] == true,
      paused: json['paused'] == true,
      checkInAt: json['checkInAt'] as String?,
      shiftId: json['shiftId'] as int?,
      workedMinutes: worked['workedMinutes'] as int? ?? 0,
      choices: [
        for (final choice in json['choices'] as List? ?? const [])
          ?AttendanceAction.fromWire(choice),
      ],
      qrEnabled: json['qrEnabled'] != false,
      pendingOverride: pending == null
          ? null
          : PendingOverride(
              id: pending['id'] as int,
              action: AttendanceAction.fromWire(pending['action']),
              requestedAt: pending['requestedAt'] as String,
            ),
    );
  }

  final bool checkedIn;
  final bool paused;
  final String? checkInAt;
  final int? shiftId;
  final int workedMinutes;
  final List<AttendanceAction> choices;
  final bool qrEnabled;
  final PendingOverride? pendingOverride;

  bool get hasShift => shiftId != null;
}

class PendingOverride {
  const PendingOverride({
    required this.id,
    required this.action,
    required this.requestedAt,
  });

  final int id;
  final AttendanceAction? action;
  final String requestedAt;
}

/// "8h 12m".
String workedText(int minutes) => '${minutes ~/ 60}h ${minutes % 60}m';
