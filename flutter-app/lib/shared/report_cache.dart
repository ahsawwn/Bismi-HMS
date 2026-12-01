import 'dart:io';

import 'package:path_provider/path_provider.dart';

/// Earlier versions opened lab reports on the phone and kept the last one in
/// the cache. Patient reports must not outlive the session.
Future<void> clearPdfs() async {
  final folder = Directory('${(await getTemporaryDirectory()).path}/reports');
  if (await folder.exists()) await folder.delete(recursive: true);
}
