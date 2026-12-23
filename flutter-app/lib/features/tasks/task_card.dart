import 'dart:async';

import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/theme/app_theme.dart';
import '../../shared/time.dart';
import '../../shared/widgets/app_card.dart';
import '../../shared/widgets/status_badge.dart';
import '../consult/consult_draft.dart';
import '../ward/ward_api.dart';
import 'task_actions.dart';

enum TaskList { open, mine, created }

/// "Bed 12 · Ward A · Patient: Fatima", or null.
String? taskContext(Json task) {
  final bed = task['bedNumber'] as String?;
  final ward = task['wardName'] as String?;
  final patient = task['patientName'] as String?;
  final parts = [
    if (bed != null && ward != null) 'Bed $bed · $ward',
    if (patient != null) 'Patient: $patient',
  ];
  return parts.isEmpty ? null : parts.join(' · ');
}

const _statusLabels = {
  'open': 'Open',
  'assigned': 'Accepted',
  'in_progress': 'In progress',
  'completed': 'Completed',
  'cancelled': 'Cancelled',
  'expired': 'Expired',
};

class TaskCard extends ConsumerWidget {
  const TaskCard(
    this.task, {
    super.key,
    required this.list,
    this.isNurse = false,
  });

  final Json task;
  final TaskList list;

  /// Nurses can jump from a bed-linked task to that bed on the Beds tab.
  final bool isNurse;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final scheme = Theme.of(context).colorScheme;
    final id = task['id'] as int;
    final urgent = task['priority'] == 'urgent';
    final status = task['status'] as String;
    final context0 = taskContext(task);
    final bedId = task['targetBedId'] as int?;
    final description = task['description'] as String?;
    final canOpenBed = isNurse && bedId != null;
    final visitId = task['targetVisitId'] as int?;
    final isHomeVisit = visitId != null && (task['title'] as String).startsWith('Home visit');
    return AppCard(
      borderColor: urgent ? StatusTone.danger : null,
      borderWidth: urgent ? 1.5 : 1,
      padding: const EdgeInsets.all(AppSpace.lg),
      onTap: canOpenBed
          ? () {
              final wardId = task['wardId'] as int?;
              if (wardId != null) {
                ref.read(selectedWardProvider.notifier).pick(wardId);
              }
              context.go('/nurse/beds?focus=$bedId');
            }
          : isHomeVisit
          ? () => context.push('/home-visit/$visitId')
          : null,
      semanticLabel: task['title'] as String,
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        spacing: AppSpace.sm,
        children: [
          Row(
            spacing: AppSpace.sm,
            children: [
              StatusBadge(
                urgent ? 'URGENT' : (task['priority'] as String).toUpperCase(),
                color: urgent ? StatusTone.danger : null,
              ),
              if (list != TaskList.open)
                StatusBadge(_statusLabels[status] ?? status),
              const Spacer(),
              if (status == 'open' && task['expiresAt'] != null)
                _Countdown(task['expiresAt'] as String)
              else
                Text(
                  waitText(task['createdAt'] as String),
                  style: AppText.caption.copyWith(
                    color: scheme.onSurfaceVariant,
                  ),
                ),
            ],
          ),
          Text(task['title'] as String, style: AppText.rowTitle),
          if (description != null)
            Text(
              description,
              maxLines: 3,
              overflow: TextOverflow.ellipsis,
              style: AppText.body,
            ),
          if (context0 != null)
            Row(
              spacing: AppSpace.xs,
              children: [
                Icon(
                  bedId != null ? Icons.bed_outlined : Icons.person_outline,
                  size: 16,
                  color: scheme.primary,
                ),
                Expanded(
                  child: Text(
                    context0,
                    style: AppText.rowSubtitle.copyWith(color: scheme.primary),
                  ),
                ),
              ],
            ),
          Text(
            _byline(),
            style: AppText.caption.copyWith(color: scheme.onSurfaceVariant),
          ),
          ..._actions(context, ref, id, status),
        ],
      ),
    );
  }

  String _byline() => switch (list) {
    TaskList.created => switch (task['assignedToName']) {
      final String name => 'Taken by $name',
      _ => 'Waiting for someone to accept',
    },
    _ => 'From ${task['createdByName']}',
  };

  List<Widget> _actions(
    BuildContext context,
    WidgetRef ref,
    int id,
    String status,
  ) {
    if (list == TaskList.open) {
      return [
        SizedBox(
          width: double.infinity,
          height: 52,
          child: FilledButton.icon(
            onPressed: () => acceptTask(ref, id),
            icon: const Icon(Icons.check_circle_outline),
            label: const Text('Accept'),
          ),
        ),
      ];
    }
    if (list != TaskList.mine) return const [];
    return [
      Row(
        spacing: AppSpace.sm,
        children: [
          if (status == 'assigned')
            Expanded(
              child: OutlinedButton(
                onPressed: () => startTask(ref, id),
                child: const Text('Start'),
              ),
            ),
          Expanded(
            child: FilledButton(
              onPressed: () => completeTask(context, ref, id),
              child: const Text('Complete'),
            ),
          ),
        ],
      ),
    ];
  }
}

/// "Expires in 12 min", red under 10 minutes; ticks every 30s.
class _Countdown extends StatefulWidget {
  const _Countdown(this.expiresAt);

  final String expiresAt;

  @override
  State<_Countdown> createState() => _CountdownState();
}

class _CountdownState extends State<_Countdown> {
  late final Timer _timer;

  @override
  void initState() {
    super.initState();
    _timer = Timer.periodic(
      const Duration(seconds: 30),
      (_) => setState(() {}),
    );
  }

  @override
  void dispose() {
    _timer.cancel();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final at = parseServerTime(widget.expiresAt);
    if (at == null) return const SizedBox.shrink();
    final minutes = at.difference(DateTime.now()).inMinutes;
    final text = minutes < 1
        ? 'Expiring'
        : minutes < 60
        ? 'Expires in $minutes min'
        : 'Expires in ${minutes ~/ 60} h ${(minutes % 60).toString().padLeft(2, '0')}';
    return Text(
      text,
      style: AppText.caption.copyWith(
        fontWeight: FontWeight.w600,
        fontFeatures: AppText.tabular,
        color: minutes < 10 ? StatusTone.danger : warningColor,
      ),
    );
  }
}
