import 'dart:async';

import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/widgets/async_list.dart';
import '../consult/consult_draft.dart';
import '../patients/patients_api.dart';
import '../patients/patients_screen.dart';

/// "New Visit" from Today: find the patient first (same `lookup_patients`
/// search as the Patients tab), then the visit form.
class PickPatientScreen extends ConsumerStatefulWidget {
  const PickPatientScreen({super.key});

  @override
  ConsumerState<PickPatientScreen> createState() => _PickPatientScreenState();
}

class _PickPatientScreenState extends ConsumerState<PickPatientScreen> {
  String _query = '';
  Timer? _debounce;

  @override
  void dispose() {
    _debounce?.cancel();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final results = ref.watch(patientSearchProvider(_query));
    return Scaffold(
      appBar: AppBar(
        title: TextField(
          autofocus: true,
          decoration: const InputDecoration(
            hintText: 'Search by CNIC, phone, or name',
            border: InputBorder.none,
          ),
          onChanged: (text) {
            _debounce?.cancel();
            _debounce = Timer(searchDebounce, () {
              if (mounted) setState(() => _query = text.trim());
            });
          },
        ),
        actions: [
          TextButton.icon(
            icon: const Icon(Icons.person_add_alt_1),
            label: const Text('New'),
            onPressed: () => context.pushReplacement('/reception/patients/new'),
          ),
        ],
      ),
      body: AsyncList<List<Json>>(
        value: results,
        onRefresh: () => ref.refresh(patientSearchProvider(_query).future),
        empty: (_) => _query.isEmpty
            ? 'Search for the patient, or register a new one.'
            : 'No patient matches "$_query".',
        items: (cards) => [
          for (final card in cards)
            PatientCardTile(
              card,
              role: 'reception',
              key: ValueKey(card['patient']['id']),
              onTap: () => context.pushReplacement(
                '/reception/visit/new/${card['patient']['id']}',
              ),
            ),
        ],
      ),
    );
  }
}
