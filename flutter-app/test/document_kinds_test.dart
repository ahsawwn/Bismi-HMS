import 'package:bismi_staff/features/documents/document_kinds.dart';
import 'package:flutter_test/flutter_test.dart';

void main() {
  test('kind labels match the desktop and fall back to the raw kind', () {
    expect(kindLabel('lab_report'), 'Lab report');
    expect(kindLabel('us_report'), 'Ultrasound report');
    expect(kindLabel('something_new'), 'something_new');
  });

  test('sizes read as KB below a megabyte, MB above', () {
    expect(sizeText(1), '1 KB');
    expect(sizeText(150 * 1024), '150 KB');
    expect(sizeText(3 * 1024 * 1024 + 512 * 1024), '3.5 MB');
  });
}
