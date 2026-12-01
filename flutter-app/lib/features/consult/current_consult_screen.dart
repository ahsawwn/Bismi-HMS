import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/models/visit_token.dart';
import '../../shared/widgets/async_list.dart';
import '../../shared/widgets/token_badge.dart';
import '../queue/queue_api.dart';

/// The patient this doctor has called in, if any.
class CurrentConsultScreen extends ConsumerWidget {
  const CurrentConsultScreen({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    return AsyncList<QueueGroup?>(
      value: ref.watch(doctorQueueProvider),
      onRefresh: () => ref.refresh(doctorQueueProvider.future),
      empty: (_) => 'No patient is in consultation.',
      items: (group) => [
        if (group?.inConsult case final token?)
          Card(
            child: ListTile(
              leading: TokenBadge(token.tokenLabel),
              title: Text(token.patientName),
              subtitle: const Text('In consultation'),
              trailing: const Icon(Icons.chevron_right),
              onTap: () => context.push('/doctor/visit/${token.visitId}'),
            ),
          ),
      ],
    );
  }
}
