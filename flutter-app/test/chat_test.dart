import 'package:bismi_staff/features/chat/chat_models.dart';
import 'package:bismi_staff/features/chat/chat_thread_controller.dart';
import 'package:bismi_staff/features/notifications/chat_notifications.dart';
import 'package:flutter_test/flutter_test.dart';

ChatMessage message(
  int id,
  int sender,
  String createdAt, {
  String? deletedAt,
}) => ChatMessage(
  id: id,
  groupId: 1,
  senderId: sender,
  senderName: 'User $sender',
  body: 'm$id',
  createdAt: createdAt,
  deletedAt: deletedAt,
);

void main() {
  test('sender runs break after 5 minutes, a new sender or a new day', () {
    final rows = threadRows([
      message(1, 7, '2026-12-08 08:00:00'),
      message(2, 7, '2026-12-08 08:04:00'),
      message(3, 7, '2026-12-08 08:10:00'),
      message(4, 8, '2026-12-08 08:11:00'),
    ], now: DateTime.utc(2026, 12, 8, 12).toLocal());
    expect(rows.map((r) => r.showHeader), [true, false, true, true]);
    expect(rows.first.day, 'Today');
    expect(rows.skip(1).every((r) => r.day == null), isTrue);
  });

  test('edit within 15 minutes, delete within 1, own messages only', () {
    final sent = message(1, 7, '2026-12-08 08:00:00');
    final at = DateTime.utc(2026, 12, 8, 8, 0, 30);
    expect(sent.canEdit(7, now: at), isTrue);
    expect(sent.canDelete(7, now: at), isTrue);
    expect(sent.canEdit(8, now: at), isFalse);
    final later = DateTime.utc(2026, 12, 8, 8, 5);
    expect(sent.canEdit(7, now: later), isTrue);
    expect(sent.canDelete(7, now: later), isFalse);
    expect(sent.canEdit(7, now: DateTime.utc(2026, 12, 8, 8, 16)), isFalse);
    final gone = message(
      2,
      7,
      '2026-12-08 08:00:00',
      deletedAt: '2026-12-08 08:00:20',
    );
    expect(gone.canEdit(7, now: at), isFalse);
  });

  test('merging keeps id order and takes the newer copy', () {
    final merged = mergeMessages(
      [
        message(2, 7, '2026-12-08 08:00:00'),
        message(3, 7, '2026-12-08 08:00:00'),
      ],
      [
        message(1, 7, '2026-12-08 08:00:00'),
        message(3, 7, '2026-12-08 08:00:00', deletedAt: '2026-12-08 08:00:30'),
      ],
    );
    expect(merged.map((m) => m.id), [1, 2, 3]);
    expect(merged.last.isDeleted, isTrue);
  });

  test('chat SSE events and notification payloads parse', () {
    final event = ChatEvent.fromSse((
      name: 'chat_message',
      data:
          '{"type":"chat_message","userId":3,"groupId":5,"groupName":"Night Shift",'
          '"messageId":9,"senderName":"Nadia","bodyPreview":"Bed 4 needs fluids"}',
    ));
    expect(event?.title, 'Night Shift · Nadia');
    expect(event?.preview, 'Bed 4 needs fluids');
    expect(ChatEvent.fromSse((name: 'notification', data: '{}')), isNull);
    expect(chatGroupFromPayload('chat:5'), 5);
    expect(chatGroupFromPayload('other'), isNull);
    expect(chatNotificationId(5), isNot(chatNotificationId(6)));
  });
}
