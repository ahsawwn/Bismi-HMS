import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../app/providers.dart';
import '../auth/auth_controller.dart';
import '../auth/auth_state.dart';

typedef PermissionJson = Map<String, dynamic>;

/// One catalogue entry (`list_permissions`), used for labels on the phone.
class PermissionInfo {
  const PermissionInfo(this.name, this.displayName, this.category);

  final String name;
  final String displayName;
  final String category;
}

/// The signed-in user's effective permissions: role defaults + user grants.
/// Admins hold every permission. Kept in memory only, never persisted; the
/// server checks role AND permission on every wired command regardless.
class MyPermissions {
  const MyPermissions({
    required this.isAdmin,
    required this.effective,
    required this.grants,
    required this.catalogue,
  });

  static const none = MyPermissions(
    isAdmin: false,
    effective: {},
    grants: {},
    catalogue: [],
  );

  final bool isAdmin;
  final Set<String> effective;

  /// Permissions added to this user on top of their role.
  final Set<String> grants;
  final List<PermissionInfo> catalogue;

  bool has(String permission) => isAdmin || effective.contains(permission);

  factory MyPermissions.fromJson(PermissionJson mine, List<dynamic> groups) {
    final catalogue = [
      for (final group in groups.cast<PermissionJson>())
        for (final p
            in (group['permissions'] as List<dynamic>).cast<PermissionJson>())
          PermissionInfo(
            p['name'] as String,
            p['displayName'] as String,
            p['category'] as String,
          ),
    ];
    return MyPermissions(
      isAdmin: mine['isAdmin'] as bool? ?? false,
      effective: {...(mine['effective'] as List<dynamic>).cast<String>()},
      grants: {
        for (final g
            in (mine['userGrants'] as List<dynamic>).cast<PermissionJson>())
          g['permission'] as String,
      },
      catalogue: catalogue,
    );
  }
}

/// Fetched once per sign-in (it follows the auth state, so logout drops it).
/// `ref.invalidate(myPermissionsProvider)` refreshes it.
final myPermissionsProvider = FutureProvider<MyPermissions>((ref) async {
  final auth = ref.watch(authProvider);
  if (auth is! SignedIn) return MyPermissions.none;
  final client = ref.watch(apiClientProvider);
  final mine = await client.get<PermissionJson>(
    '/get_user_permissions',
    query: {'userId': auth.user.id},
  );
  final groups = await client.get<List<dynamic>>('/list_permissions');
  return MyPermissions.fromJson(mine, groups);
});

/// `ref.watch(hasPermissionProvider('record_payment'))` — false while loading.
final hasPermissionProvider = Provider.family<bool, String>((ref, permission) {
  return ref.watch(myPermissionsProvider).value?.has(permission) ?? false;
});
