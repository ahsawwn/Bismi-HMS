import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../queue/queue_api.dart';
import 'call_context.dart';
import 'call_sheet.dart';

export 'call_sheet.dart' show showCallSheet;

/// Opens the call sheet. Without a [callContext] it names the token in
/// consult, if any, or makes a general call.
class CallStaffFab extends ConsumerWidget {
  const CallStaffFab({super.key, this.callContext});

  final CallContext? callContext;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final token = callContext == null
        ? ref.watch(doctorQueueProvider).value?.inConsult
        : null;
    final about =
        callContext ??
        (token == null
            ? const CallContext.general()
            : CallContext.queue(token.tokenLabel, token.visitId));
    return FloatingActionButton.extended(
      // Several tabs keep one alive at once; a shared hero tag would clash.
      heroTag: null,
      icon: const Icon(Icons.campaign_outlined),
      label: const Text('Call staff'),
      onPressed: () => showCallSheet(context, about),
    );
  }
}
