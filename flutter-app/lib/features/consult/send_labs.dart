import 'consult_api.dart';
import 'consult_draft.dart';
import 'order_attempt.dart';

/// Lab tests and profiles as one order.
Future<void> sendLabs(
  ConsultApi api,
  ConsultDraft draft,
  int visitId,
  Future<void> Function() persist,
) async {
  final orders = await api.labOrders(visitId);
  if (draft.labAttempt case final attempt?) {
    final expected = (attempt['expected'] as List).toSet();
    final arrived = arrivedSince(orders, attempt).any((order) {
      final got = {
        for (final item in order['items'] as List) (item as Json)['labTestId'],
      };
      return got.length == expected.length && got.containsAll(expected);
    });
    if (arrived) _sent(draft, attempt);
    draft.labAttempt = null;
    await persist();
  }
  if (draft.tests.isEmpty && draft.profiles.isEmpty) return;

  final tests = await api.labTests();
  final profiles = await api.labProfiles();
  final expected = {
    ...draft.tests,
    for (final profile in profiles)
      if (draft.profiles.contains(profile['id']))
        ...(profile['testIds'] as List).cast<int>(),
  }.intersection(idsOf(tests));
  final attempt = draft.labAttempt = {
    'known': idsOf(orders).toList(),
    'tests': draft.tests.toList(),
    'profiles': draft.profiles.toList(),
    'expected': expected.toList(),
  };
  await persist();
  try {
    await api.createLabOrder({
      'visitId': visitId,
      'testIds': attempt['tests'],
      'profileIds': attempt['profiles'],
      'notes': null,
    });
  } catch (error) {
    if (wasRefused(error)) draft.labAttempt = null;
    rethrow;
  }
  _sent(draft, attempt);
  draft.labAttempt = null;
  await persist();
}

void _sent(ConsultDraft draft, Json attempt) {
  draft.tests.removeAll(attempt['tests'] as List);
  draft.profiles.removeAll(attempt['profiles'] as List);
}
