import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/models/visit_token.dart';
import '../../shared/time.dart';
import '../../shared/widgets/async_list.dart';
import '../../shared/widgets/token_badge.dart';
import 'queue_api.dart';

class DoctorQueueScreen extends ConsumerWidget {
  const DoctorQueueScreen({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    return AsyncList<QueueGroup?>(
      value: ref.watch(doctorQueueProvider),
      onRefresh: () => ref.refresh(doctorQueueProvider.future),
      empty: (group) => group == null
          ? 'No doctor profile is linked to this login.'
          : 'No patients are waiting.',
      items: (group) => [
        for (final token in group?.waiting ?? const <VisitToken>[])
          _TokenCard(token),
      ],
    );
  }
}

class _TokenCard extends StatelessWidget {
  const _TokenCard(this.token);

  final VisitToken token;

  @override
  Widget build(BuildContext context) => Card(
    child: ListTile(
      leading: TokenBadge(token.tokenLabel),
      title: Text(token.patientName),
      subtitle: Text('Waiting ${waitText(token.createdAt).toLowerCase()}'),
      trailing: const Icon(Icons.chevron_right),
      onTap: () => context.push('/doctor/visit/${token.visitId}'),
    ),
  );
}
