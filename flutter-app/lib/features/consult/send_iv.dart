import 'consult_api.dart';
import 'consult_draft.dart';
import 'iv_order.dart';
import 'order_attempt.dart';

Future<void> sendIv(
  ConsultApi api,
  ConsultDraft draft,
  int visitId,
  Future<void> Function() persist,
) async {
  final staged = draft.iv;
  if (staged == null) return;
  final input = ivInput(visitId, staged);
  final orders = await api.ivOrders(visitId);
  if (draft.ivAttempt case final attempt?) {
    final earlier = attempt['input'] as Json;
    final arrived = arrivedSince(
      orders,
      attempt,
    ).any((order) => earlier.keys.every((key) => order[key] == earlier[key]));
    final edited = input.keys.any((key) => input[key] != earlier[key]);
    draft.ivAttempt = null;
    if (arrived && !edited) draft.iv = null;
    await persist();
    if (arrived && edited) {
      throw ConsultProblem(
        'An earlier IV order (${earlier['medicineName']}) was already '
        'received. Clear this one, or complete again to order both.',
      );
    }
    if (arrived) return;
  }
  draft.ivAttempt = {'known': idsOf(orders).toList(), 'input': input};
  await persist();
  try {
    await api.createIvOrder(input);
  } catch (error) {
    if (wasRefused(error)) draft.ivAttempt = null;
    rethrow;
  }
  draft
    ..iv = null
    ..ivAttempt = null;
  await persist();
}
