import 'dart:async';

import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/theme/app_theme.dart';
import '../../shared/widgets/app_card.dart';
import '../lab/lab_api.dart';
import '../lab/lab_groups.dart';
import 'referral_api.dart';

/// Who the referral is for: a visit on today's lab queue, or a patient found
/// by name, CNIC or phone (joins their open visit, else a walk-in lab visit).
typedef ReferralPatient = ({
  int? visitId,
  int? patientId,
  String name,
  String detail,
});

class ReferralPatientPicker extends ConsumerStatefulWidget {
  const ReferralPatientPicker({super.key, required this.onPick});

  final ValueChanged<ReferralPatient> onPick;

  @override
  ConsumerState<ReferralPatientPicker> createState() => _PickerState();
}

class _PickerState extends ConsumerState<ReferralPatientPicker> {
  Timer? _debounce;
  String _query = '';
  Future<List<Map<String, dynamic>>>? _results;

  @override
  void dispose() {
    _debounce?.cancel();
    super.dispose();
  }

  void _search(String text) {
    _debounce?.cancel();
    _debounce = Timer(const Duration(milliseconds: 300), () {
      setState(() {
        _query = text.trim();
        _results = _query.length < 2
            ? null
            : ref.read(referralApiProvider).search(_query);
      });
    });
  }

  @override
  Widget build(BuildContext context) {
    final queue = ref.watch(labOrdersProvider).value ?? const [];
    final groups = pendingByVisit(queue);
    return ListView(
      padding: const EdgeInsets.all(AppSpace.lg),
      children: [
        TextField(
          autofocus: false,
          onChanged: _search,
          decoration: const InputDecoration(
            prefixIcon: Icon(Icons.search),
            hintText: 'Search patient by name, CNIC or phone',
          ),
        ),
        const SizedBox(height: AppSpace.sm),
        if (_results != null)
          FutureBuilder(
            future: _results,
            builder: (context, snapshot) {
              if (snapshot.hasError) return Text('${snapshot.error}');
              final rows = snapshot.data;
              if (rows == null) return const LinearProgressIndicator();
              if (rows.isEmpty) return const Text('No patient found.');
              return Column(
                children: [
                  for (final row in rows)
                    _row((
                      visitId: null,
                      patientId: row['id'] as int,
                      name: '${row['name']}',
                      detail: [
                        ?row['cnic'] as String?,
                        ?row['phone'] as String?,
                      ].join(' · '),
                    )),
                ],
              );
            },
          )
        else ...[
          SectionHeader("Today's lab queue", count: groups.length),
          if (groups.isEmpty)
            const Padding(
              padding: EdgeInsets.all(AppSpace.md),
              child: Text('No pending lab orders. Search for the patient.'),
            ),
          for (final group in groups)
            _row((
              visitId: group.visitId,
              patientId: null,
              name: group.patientName,
              detail: group.visitText,
            )),
        ],
      ],
    );
  }

  Widget _row(ReferralPatient patient) => Padding(
    padding: const EdgeInsets.only(top: AppSpace.sm),
    child: AppCard(
      onTap: () => widget.onPick(patient),
      child: ListTile(
        title: Text(patient.name, style: AppText.rowTitle),
        subtitle: patient.detail.isEmpty ? null : Text(patient.detail),
        trailing: const Icon(Icons.chevron_right),
      ),
    ),
  );
}
