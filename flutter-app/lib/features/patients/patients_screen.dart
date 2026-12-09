import 'dart:async';

import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/time.dart';
import '../../shared/widgets/async_list.dart';
import '../call_staff/call_fab.dart';
import '../consult/consult_draft.dart';
import '../registration/new_patient_fab.dart';
import 'patients_api.dart';

/// Server-side search waits this long after the last keystroke.
const searchDebounce = Duration(milliseconds: 300);

/// Search any patient by CNIC, phone or name; blank shows recent patients.
class PatientsScreen extends ConsumerStatefulWidget {
  const PatientsScreen({super.key, this.role = 'doctor'});

  /// `doctor`, `admin` or `reception`: where a tapped patient opens.
  final String role;

  @override
  ConsumerState<PatientsScreen> createState() => _PatientsScreenState();
}

class _PatientsScreenState extends ConsumerState<PatientsScreen> {
  String _query = '';
  Timer? _debounce;

  @override
  void dispose() {
    _debounce?.cancel();
    super.dispose();
  }

  void _changed(String text) {
    _debounce?.cancel();
    _debounce = Timer(searchDebounce, () {
      if (mounted) setState(() => _query = text.trim());
    });
  }

  @override
  Widget build(BuildContext context) {
    final results = ref.watch(patientSearchProvider(_query));
    return Scaffold(
      floatingActionButton: switch (widget.role) {
        'doctor' => const CallStaffFab(),
        'reception' => const NewPatientFab(),
        _ => null,
      },
      body: Column(
        children: [
          Padding(
            padding: const EdgeInsets.fromLTRB(16, 12, 16, 0),
            child: TextField(
              decoration: const InputDecoration(
                prefixIcon: Icon(Icons.search),
                hintText: 'Search by CNIC, phone, or name',
              ),
              textInputAction: TextInputAction.search,
              onChanged: _changed,
              onSubmitted: (text) {
                _debounce?.cancel();
                setState(() => _query = text.trim());
              },
            ),
          ),
          if (_query.isEmpty)
            Padding(
              padding: const EdgeInsets.fromLTRB(16, 12, 16, 0),
              child: Align(
                alignment: Alignment.centerLeft,
                child: Text(
                  'Recent patients',
                  style: Theme.of(context).textTheme.titleSmall,
                ),
              ),
            ),
          Expanded(
            child: AsyncList<List<Json>>(
              value: results,
              onRefresh: () =>
                  ref.refresh(patientSearchProvider(_query).future),
              empty: (_) => _query.isEmpty
                  ? (widget.role == 'doctor'
                        ? 'Patients you consult appear here.'
                        : 'Recently seen patients appear here.')
                  : 'No patient matches "$_query".',
              items: (cards) => [
                for (final card in cards)
                  PatientCardTile(
                    card,
                    role: widget.role,
                    key: ValueKey(card['patient']['id']),
                  ),
              ],
            ),
          ),
        ],
      ),
    );
  }
}

class PatientCardTile extends StatelessWidget {
  const PatientCardTile(
    this.card, {
    super.key,
    this.role = 'doctor',
    this.onTap,
  });

  final Json card;
  final String role;

  /// Replaces opening the record (the new-visit flow picks a patient).
  final VoidCallback? onTap;

  @override
  Widget build(BuildContext context) {
    final patient = card['patient'] as Json;
    final lastAt = card['lastVisitAt'] as String?;
    final lines = [
      [
        ?blankToNull(patient['cnic']),
        ?blankToNull(patient['phone']),
      ].join(' · '),
      if (lastAt != null) 'Last visit ${_date(lastAt)}',
      ?blankToNull(card['lastDiagnosis']),
      if (blankToNull(card['lastDoctorName']) case final doctor?)
        'Seen by $doctor',
    ].where((line) => line.isNotEmpty);
    return Card(
      child: ListTile(
        title: Text(patient['name'] as String),
        subtitle: Text(lines.join('\n')),
        isThreeLine: lines.length > 1,
        trailing: const Icon(Icons.chevron_right),
        onTap: onTap ?? () => context.push('/$role/patient/${patient['id']}'),
      ),
    );
  }
}

String _date(String stamp) {
  final at = parseServerTime(stamp);
  return at == null ? stamp : isoDate(at);
}
