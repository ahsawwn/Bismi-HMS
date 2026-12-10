import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/api/api_exception.dart';
import '../../shared/theme/app_theme.dart';
import '../../shared/widgets/app_messages.dart';
import '../../shared/widgets/sticky_action_bar.dart';
import '../consult/consult_draft.dart';
import '../lab/lab_api.dart';
import 'referral_api.dart';
import 'referral_patient_picker.dart';
import 'referral_share_view.dart';

/// Lab: order send-out tests for IDC. Patient → "Lab only" tests → saved as a
/// referral order (its charge goes on the visit; reception collects), then
/// shared with IDC on WhatsApp. No prices on the phone.
class ReferralTestsScreen extends ConsumerStatefulWidget {
  const ReferralTestsScreen({super.key});

  @override
  ConsumerState<ReferralTestsScreen> createState() => _ScreenState();
}

class _ScreenState extends ConsumerState<ReferralTestsScreen> {
  ReferralPatient? _patient;
  final _tests = <int>{};
  bool _sampleCollected = true;
  bool _saving = false;
  Json? _result;

  Future<void> _save() async {
    final patient = _patient!;
    setState(() => _saving = true);
    try {
      final result = await ref.read(referralApiProvider).create({
        'visitId': ?patient.visitId,
        'patientId': ?patient.patientId,
        'testIds': _tests.toList()..sort(),
        'sampleCollected': _sampleCollected,
      });
      ref.invalidate(labOrdersProvider);
      if (mounted) setState(() => _result = result);
    } catch (error) {
      showFailure(error);
    } finally {
      if (mounted) setState(() => _saving = false);
    }
  }

  @override
  Widget build(BuildContext context) {
    final result = _result;
    final patient = _patient;
    return Scaffold(
      appBar: AppBar(
        title: Text(
          result != null
              ? 'Referral saved'
              : (patient == null ? 'Referral · Patient' : 'Referral · Tests'),
        ),
      ),
      body: result != null
          ? ReferralShareView(result: result)
          : patient == null
          ? ReferralPatientPicker(
              onPick: (picked) => setState(() => _patient = picked),
            )
          : Column(
              children: [
                Expanded(child: _testList(patient)),
                StickyActionBar(
                  child: Row(
                    spacing: AppSpace.sm,
                    children: [
                      OutlinedButton(
                        onPressed: _saving
                            ? null
                            : () => setState(() => _patient = null),
                        child: const Text('Back'),
                      ),
                      Expanded(
                        child: FilledButton(
                          onPressed: _tests.isEmpty || _saving ? null : _save,
                          child: Text(
                            _saving
                                ? 'Saving…'
                                : 'Order ${_tests.length} referral test(s)',
                          ),
                        ),
                      ),
                    ],
                  ),
                ),
              ],
            ),
    );
  }

  Widget _testList(ReferralPatient patient) {
    final tests = ref.watch(referralTestsProvider);
    return tests.when(
      loading: () => const Center(child: CircularProgressIndicator()),
      error: (error, _) => Center(child: Text(errorText(error))),
      data: (rows) => ListView(
        padding: const EdgeInsets.fromLTRB(
          AppSpace.lg,
          AppSpace.md,
          AppSpace.lg,
          80,
        ),
        children: [
          Text(patient.name, style: AppText.heading),
          if (patient.detail.isNotEmpty)
            Text(patient.detail, style: AppText.caption),
          const SizedBox(height: AppSpace.sm),
          SwitchListTile(
            contentPadding: EdgeInsets.zero,
            title: const Text('Sample already collected'),
            subtitle: Text(
              _sampleCollected
                  ? 'IDC is told the sample is ready'
                  : 'IDC is told the sample is still to be collected',
            ),
            value: _sampleCollected,
            onChanged: (on) => setState(() => _sampleCollected = on),
          ),
          if (rows.isEmpty)
            const Text(
              'No tests are marked "Lab only". Set Visibility on a test in the '
              'catalogue first.',
            ),
          for (final test in rows)
            CheckboxListTile(
              contentPadding: EdgeInsets.zero,
              value: _tests.contains(test['id']),
              title: Text('${test['name']}'),
              subtitle: Text(
                [
                  ?test['code'] as String?,
                  ?test['sampleType'] as String?,
                ].join(' · '),
              ),
              onChanged: (on) => setState(
                () => on == true
                    ? _tests.add(test['id'] as int)
                    : _tests.remove(test['id']),
              ),
            ),
        ],
      ),
    );
  }
}
