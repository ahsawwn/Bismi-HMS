import '../../shared/time.dart';

/// One message. A deleted one keeps its place with an empty body.
class ChatMessage {
  const ChatMessage({
    required this.id,
    required this.groupId,
    required this.senderId,
    required this.senderName,
    required this.body,
    required this.createdAt,
    this.replyToId,
    this.replyToSenderName,
    this.replyToBody,
    this.replyToDeleted = false,
    this.editedAt,
    this.deletedAt,
  });

  factory ChatMessage.fromJson(Map<String, dynamic> json) => ChatMessage(
    id: json['id'] as int,
    groupId: json['groupId'] as int,
    senderId: json['senderId'] as int,
    senderName: json['senderName'] as String? ?? '',
    body: json['body'] as String? ?? '',
    createdAt: json['createdAt'] as String,
    replyToId: json['replyToId'] as int?,
    replyToSenderName: json['replyToSenderName'] as String?,
    replyToBody: json['replyToBody'] as String?,
    replyToDeleted: json['replyToDeleted'] as bool? ?? false,
    editedAt: json['editedAt'] as String?,
    deletedAt: json['deletedAt'] as String?,
  );

  final int id;
  final int groupId;
  final int senderId;
  final String senderName;
  final String body;
  final String createdAt;
  final int? replyToId;
  final String? replyToSenderName;
  final String? replyToBody;
  final bool replyToDeleted;
  final String? editedAt;
  final String? deletedAt;

  bool get isDeleted => deletedAt != null;
  DateTime get sentAt => parseServerTime(createdAt) ?? DateTime.now();

  /// The server refuses an edit after 15 minutes and a delete after 1.
  bool canEdit(int? userId, {DateTime? now}) =>
      senderId == userId &&
      !isDeleted &&
      (now ?? DateTime.now()).difference(sentAt) <= const Duration(minutes: 15);

  bool canDelete(int? userId, {DateTime? now}) =>
      senderId == userId &&
      !isDeleted &&
      (now ?? DateTime.now()).difference(sentAt) <= const Duration(minutes: 1);
}

class ChatGroup {
  const ChatGroup({
    required this.id,
    required this.name,
    required this.memberCount,
    required this.unreadCount,
    this.lastMessageAt,
    this.lastMessagePreview,
    this.lastSenderName,
  });

  factory ChatGroup.fromJson(Map<String, dynamic> json) => ChatGroup(
    id: json['id'] as int,
    name: json['name'] as String? ?? '',
    memberCount: json['memberCount'] as int? ?? 0,
    unreadCount: json['unreadCount'] as int? ?? 0,
    lastMessageAt: json['lastMessageAt'] as String?,
    lastMessagePreview: json['lastMessagePreview'] as String?,
    lastSenderName: json['lastSenderName'] as String?,
  );

  final int id;
  final String name;
  final int memberCount;
  final int unreadCount;
  final String? lastMessageAt;
  final String? lastMessagePreview;
  final String? lastSenderName;
}

/// A row of the thread: a day label before the first message of a day, and
/// the sender's name on the first of a run (same sender, ≤5 min apart).
typedef ThreadRow = ({ChatMessage message, String? day, bool showHeader});

String chatDayLabel(DateTime at, {DateTime? now}) {
  final today = now ?? DateTime.now();
  final yesterday = today.subtract(const Duration(days: 1));
  if (isoDate(at) == isoDate(today)) return 'Today';
  if (isoDate(at) == isoDate(yesterday)) return 'Yesterday';
  return dateClockText(
    at.toUtc().toIso8601String(),
    now: today,
  ).split(',').first;
}

List<ThreadRow> threadRows(List<ChatMessage> messages, {DateTime? now}) {
  final rows = <ThreadRow>[];
  for (var index = 0; index < messages.length; index++) {
    final message = messages[index];
    final previous = index == 0 ? null : messages[index - 1];
    final newDay =
        previous == null || isoDate(previous.sentAt) != isoDate(message.sentAt);
    final sameRun =
        !newDay &&
        previous.senderId == message.senderId &&
        message.sentAt.difference(previous.sentAt) <=
            const Duration(minutes: 5);
    rows.add((
      message: message,
      day: newDay ? chatDayLabel(message.sentAt, now: now) : null,
      showHeader: !sameRun,
    ));
  }
  return rows;
}
