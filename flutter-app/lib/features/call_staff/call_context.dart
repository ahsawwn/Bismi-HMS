/// Where a call sheet was opened from: shown at the top and used for the
/// default message, the visit the server names in the call, and a preselected
/// person.
class CallContext {
  const CallContext({
    required this.label,
    this.message = '',
    this.visitId,
    this.userId,
  });

  const CallContext.general() : this(label: 'General call');

  /// The token in consult; the server appends "(token T-042)" itself.
  CallContext.queue(String tokenLabel, int visitId)
    : this(label: 'From queue · $tokenLabel', visitId: visitId);

  CallContext.patient(String name)
    : this(label: 'About patient $name', message: 'About patient $name');

  final String label;
  final String message;
  final int? visitId;

  /// Preselects this person instead of a group.
  final int? userId;

  CallContext withVisit(int visitId, {int? userId}) => CallContext(
    label: label,
    message: message,
    visitId: visitId,
    userId: userId ?? this.userId,
  );
}

/// Who a call goes to. Groups are resolved on the server.
sealed class CallTarget {
  const CallTarget();

  String get label;
  bool get urgent => false;

  Map<String, Object?> toJson();

  static CallTarget? fromJson(Object? json) => switch (json) {
    {'role': 'reception'} => const RoleTarget.reception(),
    {'role': 'lab'} => const RoleTarget.lab(),
    {'role': 'all'} => const RoleTarget.emergency(),
    {'userId': final int id, 'name': final String name} => PersonTarget(
      id,
      name,
    ),
    _ => null,
  };
}

class RoleTarget extends CallTarget {
  const RoleTarget.reception() : role = 'reception', label = 'Reception';
  const RoleTarget.lab() : role = 'lab', label = 'Lab';

  /// Everyone, urgent: rings their phones full screen.
  const RoleTarget.emergency() : role = 'all', label = 'Emergency';

  final String role;
  @override
  final String label;

  @override
  bool get urgent => role == 'all';

  @override
  Map<String, Object?> toJson() => {'role': role};

  @override
  bool operator ==(Object other) => other is RoleTarget && other.role == role;

  @override
  int get hashCode => role.hashCode;
}

class PersonTarget extends CallTarget {
  const PersonTarget(this.id, this.label);

  final int id;
  @override
  final String label;

  @override
  Map<String, Object?> toJson() => {'userId': id, 'name': label};

  @override
  bool operator ==(Object other) => other is PersonTarget && other.id == id;

  @override
  int get hashCode => id.hashCode;
}
