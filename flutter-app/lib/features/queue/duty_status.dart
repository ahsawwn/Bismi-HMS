import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../app/providers.dart';
import '../../shared/api/api_client.dart';
import '../../shared/theme/app_theme.dart';
import '../auth/auth_controller.dart';
import '../auth/auth_state.dart';

/// Plain (non-generated) model: just the duty fields off `/list_doctors`.
class DoctorDutyStatus {
  const DoctorDutyStatus({
    required this.onDuty,
    required this.offDutyReason,
  });

  final bool onDuty;
  final String? offDutyReason;

  factory DoctorDutyStatus.fromJson(Map<String, dynamic> json) =>
      DoctorDutyStatus(
        onDuty: json['onDuty'] as bool? ?? false,
        offDutyReason: json['offDutyReason'] as String?,
      );
}

class DutyApi {
  const DutyApi(this._client);

  final ApiClient _client;

  Future<DoctorDutyStatus?> myStatus(int doctorId) async {
    final doctors = await _client.get<List<dynamic>>('/list_doctors');
    final mine = doctors
        .cast<Map<String, dynamic>>()
        .where((json) => json['id'] == doctorId)
        .firstOrNull;
    return mine == null ? null : DoctorDutyStatus.fromJson(mine);
  }

  /// Throws `NOT_CHECKED_IN` (via the API client's error mapping) when going
  /// on duty without today's attendance check-in.
  Future<DoctorDutyStatus> setDuty(int doctorId, bool onDuty, [String? reason]) async {
    final json = await _client.post<Map<String, dynamic>>('/set_doctor_duty', {
      'id': doctorId,
      'onDuty': onDuty,
      'reason': reason,
    });
    return DoctorDutyStatus.fromJson(json);
  }
}

final dutyApiProvider = Provider<DutyApi>(
  (ref) => DutyApi(ref.watch(apiClientProvider)),
);

final doctorDutyProvider = FutureProvider.autoDispose<DoctorDutyStatus?>((ref) {
  final doctorId = ref.watch(
    authProvider.select((auth) => auth is SignedIn ? auth.user.doctorId : null),
  );
  if (doctorId == null) return null;
  return ref.watch(dutyApiProvider).myStatus(doctorId);
});

const _offDutyReasons = ['Lunch', 'Break', 'Meeting', 'Home visit', 'Other'];

/// Top-bar chip: green "On duty" or amber "Off duty · reason". Tap opens a
/// bottom sheet to change it — one tap to go back on duty, a reason picker
/// to go off duty.
class DutyStatusChip extends ConsumerWidget {
  const DutyStatusChip({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final doctorId = ref.watch(
      authProvider.select((auth) => auth is SignedIn ? auth.user.doctorId : null),
    );
    final status = ref.watch(doctorDutyProvider).value;
    if (doctorId == null || status == null) return const SizedBox.shrink();
    final onDuty = status.onDuty;
    return ActionChip(
      avatar: Icon(
        Icons.circle,
        size: 10,
        color: onDuty ? StatusTone.success : StatusTone.warning,
      ),
      label: Text(
        onDuty ? 'On duty' : 'Off duty${status.offDutyReason != null ? ' · ${status.offDutyReason}' : ''}',
      ),
      onPressed: () => _openSheet(context, ref, doctorId, onDuty),
    );
  }

  Future<void> _openSheet(
    BuildContext context,
    WidgetRef ref,
    int doctorId,
    bool onDuty,
  ) async {
    final api = ref.read(dutyApiProvider);
    Future<void> apply(bool next, [String? reason]) async {
      Navigator.of(context).pop();
      try {
        await api.setDuty(doctorId, next, reason);
        ref.invalidate(doctorDutyProvider);
      } catch (error) {
        if (context.mounted) {
          ScaffoldMessenger.of(context).showSnackBar(
            SnackBar(content: Text('$error')),
          );
        }
      }
    }

    if (onDuty) {
      await showModalBottomSheet<void>(
        context: context,
        builder: (sheetContext) => SafeArea(
          child: Column(
            mainAxisSize: MainAxisSize.min,
            children: [
              const ListTile(title: Text('Going off duty')),
              for (final reason in _offDutyReasons)
                ListTile(title: Text(reason), onTap: () => apply(false, reason)),
            ],
          ),
        ),
      );
    } else {
      await apply(true);
    }
  }
}
