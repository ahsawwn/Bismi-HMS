import 'dart:io';

import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:open_filex/open_filex.dart';
import 'package:path_provider/path_provider.dart';

import 'api/api_exception.dart';

typedef PdfViewer = Future<void> Function(String name, List<int> bytes);

/// Opens a PDF in the phone's own viewer, which can also print or share it.
/// Tests replace it.
final pdfViewerProvider = Provider<PdfViewer>((ref) => _openPdf);

Future<Directory> _folder() async =>
    Directory('${(await getTemporaryDirectory()).path}/reports');

Future<void> _openPdf(String name, List<int> bytes) async {
  // Only the report being read stays on the phone.
  await clearPdfs();
  final folder = await (await _folder()).create(recursive: true);
  final file = File('${folder.path}/$name');
  await file.writeAsBytes(bytes, flush: true);
  final result = await OpenFilex.open(file.path, type: 'application/pdf');
  switch (result.type) {
    case ResultType.done:
      return;
    case ResultType.noAppToOpen:
      throw const ApiException(
        'NO_PDF_VIEWER',
        'Install a PDF viewer to open reports.',
      );
    default:
      throw ApiException('PDF_OPEN_FAILED', result.message);
  }
}

/// Patient reports must not outlive the session.
Future<void> clearPdfs() async {
  final folder = await _folder();
  if (await folder.exists()) await folder.delete(recursive: true);
}
