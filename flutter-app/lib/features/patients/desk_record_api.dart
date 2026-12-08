import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../app/providers.dart';
import '../consult/consult_draft.dart';

/// Extra record tabs for admin and reception phones (read-only).
final patientChargesProvider = FutureProvider.autoDispose
    .family<List<Json>, int>((ref, patientId) async {
      final rows = await ref.watch(apiClientProvider).post<List<dynamic>>(
        '/list_patient_charges',
        {
          'patientId': patientId,
          'input': {
            'status': 'all',
            'from': null,
            'to': null,
            'includeVoided': false,
          },
        },
      );
      return rows.cast<Json>().reversed.toList();
    });

final patientPregnanciesProvider = FutureProvider.autoDispose
    .family<List<Json>, int>((ref, patientId) async {
      final rows = await ref
          .watch(apiClientProvider)
          .get<List<dynamic>>(
            '/list_pregnancies',
            query: {'patientId': patientId},
          );
      return rows.cast<Json>();
    });

final patientUltrasoundsProvider = FutureProvider.autoDispose
    .family<List<Json>, int>((ref, patientId) async {
      final rows = await ref
          .watch(apiClientProvider)
          .get<List<dynamic>>(
            '/list_ultrasounds',
            query: {'patientId': patientId},
          );
      return rows.cast<Json>();
    });
