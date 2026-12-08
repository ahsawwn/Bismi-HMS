import 'package:bismi_staff/features/permissions/permissions.dart';
import 'package:flutter_test/flutter_test.dart';

void main() {
  final catalogue = [
    {
      'category': 'billing',
      'permissions': [
        {
          'name': 'record_payment',
          'displayName': 'Record payments',
          'category': 'billing',
        },
        {
          'name': 'void_charge',
          'displayName': 'Void a charge',
          'category': 'billing',
        },
      ],
    },
  ];

  test('role defaults plus grants decide has()', () {
    final mine = MyPermissions.fromJson({
      'isAdmin': false,
      'effective': ['record_payment', 'export_data'],
      'userGrants': [
        {'permission': 'export_data'},
      ],
    }, catalogue);
    expect(mine.has('record_payment'), isTrue);
    expect(mine.has('void_charge'), isFalse);
    expect(mine.grants, {'export_data'});
    expect(mine.catalogue.map((p) => p.name), [
      'record_payment',
      'void_charge',
    ]);
  });

  test('admin holds everything; signed out holds nothing', () {
    final admin = MyPermissions.fromJson({
      'isAdmin': true,
      'effective': <String>[],
      'userGrants': <dynamic>[],
    }, catalogue);
    expect(admin.has('anything'), isTrue);
    expect(MyPermissions.none.has('use_chat'), isFalse);
  });
}
