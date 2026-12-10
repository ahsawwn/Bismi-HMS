import '../consult/consult_draft.dart';

/// The catalog's fixed categories, matched loosely like the desktop
/// (`lab-catalog.ts`): "hematology" → Hematology, "urinalysis" → Urine.
const labCategories = [
  'Hematology',
  'Biochemistry',
  'Serology',
  'Microbiology',
  'Pathology',
  'Urine',
];
const otherCategory = 'Other';

String categoryOf(Object? raw) {
  final value = (raw as String?)?.trim().toLowerCase() ?? '';
  if (value.startsWith('urin')) return 'Urine';
  if (value.startsWith('haem') || value.startsWith('hem')) return 'Hematology';
  for (final category in labCategories) {
    if (category.toLowerCase() == value) return category;
  }
  return otherCategory;
}

bool _matches(String query, List<Object?> fields) {
  final q = query.trim().toLowerCase();
  return q.isEmpty ||
      fields.any(
        (field) => (field as String?)?.toLowerCase().contains(q) ?? false,
      );
}

bool testMatches(Json test, String query) =>
    _matches(query, [test['name'], test['code'], test['category']]);

/// Active tests matching [query], grouped in the fixed category order.
List<(String, List<Json>)> groupTests(List<Json> tests, String query) {
  final groups = <String, List<Json>>{};
  for (final test in tests) {
    // Referral ("Lab only") tests go through the lab's referral flow.
    if (test['active'] == false || test['visibility'] == 'lab_only') continue;
    if (!testMatches(test, query)) continue;
    groups.putIfAbsent(categoryOf(test['category']), () => []).add(test);
  }
  return [
    for (final category in [...labCategories, otherCategory])
      if (groups[category] case final rows?)
        (
          category,
          rows..sort(
            (a, b) => (a['name'] as String).compareTo(b['name'] as String),
          ),
        ),
  ];
}

List<Json> filterProfiles(List<Json> profiles, String query) => [
  for (final profile in profiles)
    if (profile['active'] != false &&
        _matches(query, [
          profile['name'],
          profile['code'],
          profile['description'],
        ]))
      profile,
]..sort((a, b) => (a['name'] as String).compareTo(b['name'] as String));

/// Tests the selected profiles already include.
Set<int> coveredTests(List<Json> profiles, Set<int> selected) => {
  for (final profile in profiles)
    if (selected.contains(profile['id']))
      ...(profile['testIds'] as List).cast<int>(),
};

int _price(Json? row) => (row?['pricePaise'] as int?) ?? 0;

/// `(sum of its tests, bundle price, saved)` in paise.
(int, int, int) profileSavings(Json profile, Map<int, Json> testsById) {
  final sum = (profile['testIds'] as List).cast<int>().fold<int>(
    0,
    (total, id) => total + _price(testsById[id]),
  );
  final price = _price(profile);
  if (price <= 0) return (sum, sum, 0);
  return (sum, price, sum > price ? sum - price : 0);
}

/// `(tests, profiles)` subtotals, mirroring the server's charge rules: a
/// priced profile is one bundle, an unpriced one charges its tests, and a
/// test inside a selected profile is never charged twice.
(int, int) orderTotals(
  List<Json> tests,
  List<Json> profiles,
  Set<int> testIds,
  Set<int> profileIds,
) {
  final byId = {for (final t in tests) t['id'] as int: t};
  final covered = <int>{};
  var profilesPaise = 0;
  for (final profile in profiles) {
    if (!profileIds.contains(profile['id'])) continue;
    final bundle = _price(profile);
    if (bundle > 0) profilesPaise += bundle;
    for (final id in (profile['testIds'] as List).cast<int>()) {
      if (covered.add(id) && bundle <= 0) profilesPaise += _price(byId[id]);
    }
  }
  final testsPaise = testIds
      .where((id) => !covered.contains(id))
      .fold<int>(0, (total, id) => total + _price(byId[id]));
  return (testsPaise, profilesPaise);
}
