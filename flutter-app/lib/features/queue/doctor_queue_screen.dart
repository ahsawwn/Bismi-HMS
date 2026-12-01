import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/models/visit_token.dart';
import '../../shared/widgets/async_list.dart';
import 'call_next.dart';
import 'queue_api.dart';
import 'token_card.dart';

class DoctorQueueScreen extends ConsumerWidget {
  const DoctorQueueScreen({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final queue = ref.watch(doctorQueueProvider);
    final group = queue.value;
    return Column(
      children: [
        Expanded(
          child: AsyncList<QueueGroup?>(
            value: queue,
            onRefresh: () => ref.refresh(doctorQueueProvider.future),
            empty: (group) => group == null
                ? 'No doctor profile is linked to this login.'
                : 'No patients are waiting.',
            items: (group) => [
              for (final token in [?group?.inConsult, ...?group?.waiting])
                TokenCard(token, key: ValueKey(token.id)),
            ],
          ),
        ),
        if (group != null) CallNextButton(group: group),
      ],
    );
  }
}
