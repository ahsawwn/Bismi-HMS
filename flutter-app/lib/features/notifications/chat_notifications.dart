import 'dart:convert';

import 'package:flutter/foundation.dart';
import 'package:flutter_background_service/flutter_background_service.dart';
import 'package:flutter_local_notifications/flutter_local_notifications.dart';

import '../../shared/api/sse.dart';
import 'notification_channels.dart';

/// UI → listener service: the chat group open on screen (or null), whose
/// messages need no notification.
const chatFocusCommand = 'chatFocus';

const _payloadPrefix = 'chat:';

/// One notification per group (a newer message replaces it), in an id range
/// clear of server notification rows and the service's own ids.
int chatNotificationId(int groupId) => 1900000000 + groupId;

/// SSE `chat_message`: one per member except the sender. Not a notification
/// row, so it never reaches the bell or the call ringer.
class ChatEvent {
  const ChatEvent({
    required this.groupId,
    required this.groupName,
    required this.senderName,
    required this.preview,
  });

  final int groupId;
  final String groupName;
  final String senderName;
  final String preview;

  /// "Night Shift · Nadia" — the body carries the message preview.
  String get title => '$groupName · $senderName';

  static ChatEvent? fromSse(SseEvent event) {
    if (event.name != 'chat_message') return null;
    try {
      return switch (jsonDecode(event.data)) {
        {
          'groupId': final int groupId,
          'groupName': final String groupName,
          'senderName': final String senderName,
          'bodyPreview': final String preview,
        } =>
          ChatEvent(
            groupId: groupId,
            groupName: groupName,
            senderName: senderName,
            preview: preview,
          ),
        _ => null,
      };
    } on FormatException {
      return null;
    }
  }
}

/// The group a tapped chat notification names.
int? chatGroupFromPayload(String? payload) =>
    payload != null && payload.startsWith(_payloadPrefix)
    ? int.tryParse(payload.substring(_payloadPrefix.length))
    : null;

/// Normal priority on the general channel: sound per channel, never a ring.
Future<void> showChatNotification(ChatEvent event) =>
    FlutterLocalNotificationsPlugin().show(
      id: chatNotificationId(event.groupId),
      title: event.title,
      body: event.preview,
      payload: '$_payloadPrefix${event.groupId}',
      notificationDetails: NotificationDetails(
        android: AndroidNotificationDetails(
          generalChannelId,
          generalChannelName,
          category: AndroidNotificationCategory.message,
          styleInformation: BigTextStyleInformation(event.preview),
        ),
      ),
    );

Future<void> cancelChatNotification(int groupId) =>
    FlutterLocalNotificationsPlugin().cancel(id: chatNotificationId(groupId));

/// Tells the listener which thread is on screen and clears its notification.
void setChatFocus(int? groupId) {
  try {
    FlutterBackgroundService().invoke(chatFocusCommand, {'groupId': groupId});
    if (groupId != null) cancelChatNotification(groupId);
  } on Object catch (error) {
    // No service (tests, desktop): nothing to suppress.
    debugPrint('chat focus: $error');
  }
}

/// A chat group whose notification was tapped, for the router to open.
final pendingChatGroup = ValueNotifier<int?>(null);

void onNotificationTapped(NotificationResponse response) {
  final group = chatGroupFromPayload(response.payload);
  if (group != null) pendingChatGroup.value = group;
}

/// A cold start from a chat notification.
Future<void> readChatLaunch() async {
  final launch = await FlutterLocalNotificationsPlugin()
      .getNotificationAppLaunchDetails();
  if (launch?.didNotificationLaunchApp ?? false) {
    final response = launch?.notificationResponse;
    if (response != null) onNotificationTapped(response);
  }
}
