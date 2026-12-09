import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/api/api_exception.dart';
import '../../shared/theme/tokens.dart';
import '../../shared/widgets/app_messages.dart';
import '../../shared/widgets/sticky_action_bar.dart';
import '../consult/consult_draft.dart';
import '../registration/new_patient_draft.dart';
import '../registration/new_patient_fields.dart';
import '../registration/registration_logic.dart';
import 'lab_walkin_actions.dart';
import 'lab_walkin_api.dart';
import 'lab_walkin_success.dart';
import 'lab_walkin_tests.dart';
import 'shared_phone_dialog.dart';

/// Lab counter walk-in: patient, then tests. No prices and no money on the
/// phone — reception collects from its billing inbox and prints the receipt.
/// Online only, like every registration.
class LabWalkinScreen extends ConsumerStatefulWidget {
  const LabWalkinScreen({super.key});

  @override
  ConsumerState<LabWalkinScreen> createState() => _LabWalkinScreenState();
}

class _LabWalkinScreenState extends ConsumerState<LabWalkinScreen> {
  NewPatientDraft _draft = NewPatientDraft();
  final _tests = <int>{};
  final _profiles = <int>{};
  bool _onTests = false;
  bool _saving = false;
  Json? _sent;

  @override
  void dispose() {
    _draft.dispose();
    super.dispose();
  }

  String get _title => _sent != null
      ? 'Sent to reception'
      : (_onTests ? 'Walk-in · Tests' : 'Walk-in · Patient');

  @override
  Widget build(BuildContext context) {
    final sent = _sent;
    return Scaffold(
      appBar: AppBar(title: Text(_title)),
      body: sent != null
          ? LabWalkinSuccess(result: sent, onAnother: _restart)
          : Column(
              children: [
                Expanded(child: _onTests ? _testList() : _patientForm()),
                StickyActionBar(
                  child: LabWalkinActions(
                    onTests: _onTests,
                    saving: _saving,
                    count: _tests.length + _profiles.length,
                    onBack: () => setState(() => _onTests = false),
                    onNext: _next,
                    onSend: _send,
                  ),
                ),
              ],
            ),
    );
  }

  Widget _patientForm() => SingleChildScrollView(
    padding: const EdgeInsets.fromLTRB(
      AppSpace.lg,
      AppSpace.lg,
      AppSpace.lg,
      80,
    ),
    child: NewPatientFields(_draft),
  );

  Widget _testList() => LabWalkinTests(
    tests: _tests,
    profiles: _profiles,
    onChanged: () => setState(() {}),
  );

  void _next() {
    final problem = _draft.problem;
    if (problem != null) {
      showMessage(problem);
      return;
    }
    FocusScope.of(context).unfocus();
    setState(() => _onTests = true);
  }

  Future<void> _send({int? existingId, bool shared = false}) async {
    if (_tests.isEmpty && _profiles.isEmpty) {
      showMessage('Add at least one test');
      return;
    }
    setState(() => _saving = true);
    try {
      final input = intakeInput(
        patient: _draft.input(),
        tests: _tests,
        profiles: _profiles,
        existingPatientId: existingId,
        allowSharedPhone: shared,
      );
      final result = await ref.read(labWalkinApiProvider).createIntake(input);
      if (mounted) setState(() => _sent = result);
    } on ApiException catch (error) {
      if (error.code != 'PHONE_IN_USE' || error.patientIds.isEmpty) {
        showMessage(registrationErrorText(error));
      } else if (mounted) {
        await _askAboutPhone(error);
      }
    } catch (error) {
      showMessage(registrationErrorText(error));
    } finally {
      if (mounted) setState(() => _saving = false);
    }
  }

  /// The server never guesses: same person reuses the record, different
  /// registers anew with a "Shared phone" note.
  Future<void> _askAboutPhone(ApiException error) async {
    if (!mounted) return;
    setState(() => _saving = false);
    final answer = await askSharedPhone(context, error.message);
    switch (answer) {
      case SharedPhoneAnswer.samePerson:
        await _send(existingId: error.patientIds.first);
      case SharedPhoneAnswer.differentPerson:
        await _send(shared: true);
      case null:
        break;
    }
  }

  void _restart() => setState(() {
    _draft.dispose();
    _draft = NewPatientDraft();
    _tests.clear();
    _profiles.clear();
    _onTests = false;
    _sent = null;
  });
}
