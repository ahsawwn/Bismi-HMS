import 'dart:io';

import 'package:path_provider/path_provider.dart';

/// Saved documents opened on the phone, `cache/pdf/{doc_id}.pdf`.
Future<Directory> pdfCacheDir() async =>
    Directory('${(await getTemporaryDirectory()).path}/pdf');

/// Patient reports must not outlive the session: on logout this clears the
/// document cache and the one report earlier versions kept in `reports/`.
Future<void> clearPdfs() async {
  final temp = (await getTemporaryDirectory()).path;
  for (final name in ['reports', 'pdf']) {
    final folder = Directory('$temp/$name');
    if (await folder.exists()) await folder.delete(recursive: true);
  }
}
