import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/api/api_exception.dart';
import '../../shared/widgets/app_messages.dart';
import '../../shared/widgets/confirm.dart';
import '../../shared/widgets/empty_state.dart';
import '../../shared/widgets/sticky_action_bar.dart';
import '../consult/consult_draft.dart';
import '../patients/patients_api.dart';
import '../today/today_api.dart';
import 'new_visit_form.dart';
import 'registration_api.dart';
import 'registration_logic.dart';
import 'token_success_view.dart';

/// Reception creates a visit + token for a patient from the phone. The token
/// is live in the doctor's queue at once; the slip is printed at the desk.
class NewVisitScreen extends ConsumerStatefulWidget {
  const NewVisitScreen({super.key, required this.patientId});

  final int patientId;

  @override
  ConsumerState<NewVisitScreen> createState() => _NewVisitScreenState();
}

class _NewVisitScreenState extends ConsumerState<NewVisitScreen> {
  final _notes = TextEditingController();
  Json? _doctor;
  String _relation = 'self';
  bool _saving = false;
  Json? _result;

  @override
  void dispose() {
    _notes.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final result = _result;
    if (result != null) {
      final total = (result['visit'] as Json)['totalPaise'] as int? ?? 0;
      return Scaffold(
        appBar: AppBar(title: const Text('Token issued')),
        body: TokenSuccessView(
          result: result,
          feePaise: total > 0
              ? total
              : _doctor?['defaultFeePaise'] as int? ?? 0,
        ),
      );
    }
    final patient = ref.watch(patientLookupProvider(widget.patientId)).value;
    final shift = ref.watch(myShiftProvider);
    final blocker = shift.hasValue ? shiftBlocker(shift.value) : null;
    return Scaffold(
      appBar: AppBar(title: const Text('Create visit')),
      body: switch (shift) {
        AsyncValue(:final error?) when !shift.hasValue => EmptyState(
          icon: Icons.cloud_off_outlined,
          message: registrationErrorText(error),
          action: TextButton(
            onPressed: () => ref.invalidate(myShiftProvider),
            child: const Text('Retry'),
          ),
        ),
        _ when !shift.hasValue => const Center(
          child: CircularProgressIndicator(),
        ),
        _ when blocker != null => EmptyState(
          icon: Icons.desktop_windows_outlined,
          message: blocker,
          action: TextButton(
            onPressed: () => ref.invalidate(myShiftProvider),
            child: const Text('Check again'),
          ),
        ),
        _ => Column(
          children: [
            Expanded(
              child: NewVisitForm(
                patient: patient?['patient'] as Json?,
                doctor: _doctor,
                onDoctor: (d) => setState(() => _doctor = d),
                relation: _relation,
                onRelation: (r) => setState(() => _relation = r),
                notes: _notes,
              ),
            ),
            StickyActionBar(
              child: SizedBox(
                height: 48,
                width: double.infinity,
                child: FilledButton(
                  onPressed: _saving || _doctor == null ? null : _save,
                  child: Text(_saving ? 'Creating…' : 'Create visit + token'),
                ),
              ),
            ),
          ],
        ),
      },
    );
  }

  Future<void> _save({bool allowSecond = false}) async {
    setState(() => _saving = true);
    try {
      final result = await ref
          .read(registrationApiProvider)
          .createVisit(
            patientId: widget.patientId,
            doctorId: _doctor!['id'] as int,
            notes: _notes.text,
            relation: _relation,
            allowSecondVisit: allowSecond,
          );
      ref
        ..invalidate(patientLookupProvider(widget.patientId))
        ..invalidate(patientVisitsProvider(widget.patientId))
        ..invalidate(todaySummaryProvider);
      if (mounted) setState(() => _result = result);
    } on ApiException catch (error) {
      if (error.code == 'VISIT_ALREADY_OPEN' && !allowSecond && mounted) {
        setState(() => _saving = false);
        final again = await confirm(
          context,
          title: 'Visit already open',
          message: error.message,
          action: 'Create another visit',
        );
        if (again && mounted) await _save(allowSecond: true);
        return;
      }
      showMessage(registrationErrorText(error));
    } catch (error) {
      showMessage(registrationErrorText(error));
    } finally {
      if (mounted) setState(() => _saving = false);
    }
  }
}
