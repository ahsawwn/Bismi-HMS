import 'dart:io';

import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:open_filex/open_filex.dart';

import '../../app/providers.dart';
import '../../shared/api/api_client.dart';
import '../../shared/api/api_exception.dart';
import '../../shared/api/polling.dart';
import '../../shared/report_cache.dart';
import '../consult/consult_draft.dart';

/// Raised when a document is not cached and the server cannot be reached.
class OfflineDocumentException implements Exception {
  const OfflineDocumentException();

  @override
  String toString() => 'Not available offline — reconnect to download';
}

/// The patient document library (PDFs the desk generated and filed on the
/// server). The phone never generates PDFs; it only reads and opens them.
class DocumentsApi {
  const DocumentsApi(this._client);

  final ApiClient _client;

  Future<List<Json>> forPatient(int patientId) async =>
      (await _client.get<List<dynamic>>('/patients/$patientId/documents'))
          .cast<Json>();

  Future<List<Json>> forVisit(int visitId) async =>
      (await _client.get<List<dynamic>>('/visits/$visitId/documents'))
          .cast<Json>();

  /// Opens a copy from `cache/pdf/{id}.pdf`, downloading it first when the
  /// phone has none or an older version (a reprint replaces the file).
  Future<void> open(Json doc) async {
    final id = doc['id'] as int;
    final folder = await pdfCacheDir();
    final file = File('${folder.path}/$id.pdf');
    final fresh =
        await file.exists() && await file.length() == doc['sizeBytes'];
    if (!fresh) {
      try {
        final bytes = await _client.download('/documents/$id/download');
        await folder.create(recursive: true);
        await file.writeAsBytes(bytes, flush: true);
      } on NetworkException {
        // An older copy still beats nothing while offline.
        if (!await file.exists()) throw const OfflineDocumentException();
      }
    }
    final result = await OpenFilex.open(file.path, type: 'application/pdf');
    if (result.type != ResultType.done) {
      throw ApiException(
        'PDF_VIEWER',
        result.type == ResultType.noAppToOpen
            ? 'No PDF viewer is installed on this phone.'
            : 'Could not open the PDF.',
      );
    }
  }
}

final documentsApiProvider = Provider<DocumentsApi>(
  (ref) => DocumentsApi(ref.watch(apiClientProvider)),
);

final patientDocumentsProvider = FutureProvider.autoDispose
    .family<List<Json>, int>(
      (ref, patientId) => ref.watch(documentsApiProvider).forPatient(patientId),
    );

final visitDocumentsProvider = FutureProvider.autoDispose
    .family<List<Json>, int>(
      (ref, visitId) => ref.watch(documentsApiProvider).forVisit(visitId),
    );

/// The newest documents across patients for the home card; refreshed while
/// the home screen is visible.
final recentDocumentsProvider = FutureProvider.autoDispose<List<Json>>((
  ref,
) async {
  pollWhileVisible(ref, const Duration(minutes: 1));
  final rows = await ref
      .watch(apiClientProvider)
      .get<List<dynamic>>('/list_recent_documents', query: {'limit': 5});
  return rows.cast<Json>();
});
