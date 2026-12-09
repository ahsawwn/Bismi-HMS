import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/theme/tokens.dart';
import '../../shared/widgets/app_messages.dart';
import '../../shared/widgets/empty_state.dart';
import '../../shared/widgets/error_card.dart';
import '../../shared/widgets/sticky_action_bar.dart';
import '../patients/patients_api.dart';
import '../permissions/permissions.dart';
import 'identity_dialog.dart';
import 'new_patient_draft.dart';
import 'new_patient_fields.dart';
import 'registration_api.dart';
import 'registration_logic.dart';

/// Reception registers a patient from the phone. Online only: the server
/// checks CNIC/phone owners and saves; a new patient goes straight on to
/// the visit form.
class NewPatientScreen extends ConsumerStatefulWidget {
  const NewPatientScreen({super.key});

  @override
  ConsumerState<NewPatientScreen> createState() => _NewPatientScreenState();
}

class _NewPatientScreenState extends ConsumerState<NewPatientScreen> {
  final _draft = NewPatientDraft();
  bool _saving = false;

  @override
  void dispose() {
    _draft.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final permissions = ref.watch(myPermissionsProvider);
    final allowed = permissions.value?.has('edit_patients');
    return Scaffold(
      appBar: AppBar(title: const Text('New patient')),
      body: switch (allowed) {
        null when permissions.hasError => ErrorView(
          permissions.error!,
          onRetry: () => ref.invalidate(myPermissionsProvider),
        ),
        null => const Center(child: CircularProgressIndicator()),
        false => const EmptyState(
          icon: Icons.lock_outline,
          message: noPatientPermissionText,
        ),
        true => Column(
          children: [
            Expanded(
              child: SingleChildScrollView(
                padding: const EdgeInsets.fromLTRB(
                  AppSpace.lg,
                  AppSpace.lg,
                  AppSpace.lg,
                  80,
                ),
                child: NewPatientFields(_draft),
              ),
            ),
            StickyActionBar(
              child: SizedBox(
                height: 48,
                width: double.infinity,
                child: FilledButton(
                  onPressed: _saving ? null : _save,
                  child: Text(_saving ? 'Saving…' : 'Save patient'),
                ),
              ),
            ),
          ],
        ),
      },
    );
  }

  Future<void> _save() async {
    final problem = _draft.problem;
    if (problem != null) {
      showMessage(problem);
      return;
    }
    FocusScope.of(context).unfocus();
    setState(() => _saving = true);
    try {
      await _checkThenCreate();
    } catch (error) {
      showMessage(registrationErrorText(error));
    } finally {
      if (mounted) setState(() => _saving = false);
    }
  }

  Future<void> _checkThenCreate() async {
    final api = ref.read(registrationApiProvider);
    final matches = await api.checkIdentity(
      cnic: _draft.cnicOrNull,
      phone: _draft.phone.text,
    );
    if (!mounted) return;
    var sharedPhone = false;
    final hasMatch =
        matches['cnicMatch'] != null ||
        (matches['phoneMatches'] as List? ?? const []).isNotEmpty;
    if (hasMatch) {
      switch (await askAboutExisting(context, matches)) {
        case null:
          return;
        case UseExisting(:final patientId):
          if (mounted) context.pushReplacement('/reception/patient/$patientId');
          return;
        case CreateWithSharedPhone():
          sharedPhone = true;
      }
    }
    final patient = await api.createPatient(
      _draft.input(allowSharedPhone: sharedPhone),
    );
    ref.invalidate(patientSearchProvider);
    showMessage('Patient registered');
    if (!mounted) return;
    context.pushReplacement('/reception/visit/new/${patient['id']}');
  }
}
