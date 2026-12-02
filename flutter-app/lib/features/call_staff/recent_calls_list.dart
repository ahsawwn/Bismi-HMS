import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import 'call_staff_api.dart';

/// The last calls made from this phone; one tap sends one again.
class RecentCallsList extends ConsumerStatefulWidget {
  const RecentCallsList({super.key});

  @override
  ConsumerState<RecentCallsList> createState() => _RecentCallsListState();
}

class _RecentCallsListState extends ConsumerState<RecentCallsList> {
  bool _sending = false;

  Future<void> _resend(RecentCall call) async {
    setState(() => _sending = true);
    final sent = await sendCall(ref, call);
    if (!mounted) return;
    sent ? Navigator.pop(context) : setState(() => _sending = false);
  }

  @override
  Widget build(BuildContext context) {
    final calls = ref.watch(recentCallsProvider);
    if (calls.isEmpty) return const SizedBox.shrink();
    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        const Divider(),
        Text('Recent calls', style: Theme.of(context).textTheme.titleSmall),
        for (final call in calls)
          ListTile(
            contentPadding: EdgeInsets.zero,
            leading: Icon(
              call.target.urgent
                  ? Icons.emergency_outlined
                  : Icons.phone_in_talk_outlined,
            ),
            title: Text(call.target.label),
            subtitle: Text(
              call.message,
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
            ),
            trailing: IconButton(
              tooltip: 'Send again',
              icon: const Icon(Icons.replay),
              onPressed: _sending ? null : () => _resend(call),
            ),
          ),
      ],
    );
  }
}
