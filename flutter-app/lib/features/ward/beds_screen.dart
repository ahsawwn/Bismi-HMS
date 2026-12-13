import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/theme/app_theme.dart';
import '../../shared/widgets/app_card.dart';
import '../../shared/widgets/empty_state.dart';
import '../consult/consult_draft.dart';
import '../tasks/task_api.dart';
import 'home_visit_banner.dart';
import 'nurse_duty_chip.dart';
import 'vitals_badge.dart';
import 'ward_api.dart';
import 'ward_picker.dart';
import '../../shared/widgets/error_card.dart';
import '../../shared/widgets/skeleton.dart';
import '../documents/recent_documents_card.dart';

/// The ward's beds as a grid: empty, occupied (tap → patient) or maintenance.
class BedsScreen extends ConsumerWidget {
  const BedsScreen({super.key, this.focusBedId});

  /// From a bed-linked task: this bed is outlined and scrolled into view.
  final int? focusBedId;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final wardId = ref.watch(currentWardIdProvider);
    final wards = ref.watch(nurseWardsProvider);
    if (wardId == null) {
      return WardGate(
        wards: wards,
        onRetry: () => ref.invalidate(nurseWardsProvider),
      );
    }
    final beds = ref.watch(wardBedsProvider(wardId));
    return Column(
      children: [
        Padding(
          padding: const EdgeInsets.fromLTRB(16, 8, 16, 0),
          child: Row(
            children: [
              Text('Beds', style: Theme.of(context).textTheme.titleLarge),
              const Spacer(),
              const NurseDutyChip(),
            ],
          ),
        ),
        const HomeVisitBanner(),
        const WardPicker(),
        const _OpenTasksCard(),
        const _IvOrdersCard(),
        const RecentDocumentsCard(margin: EdgeInsets.fromLTRB(16, 8, 16, 0)),
        Expanded(
          child: RefreshIndicator(
            onRefresh: () => ref.refresh(wardBedsProvider(wardId).future),
            child: switch (beds) {
              AsyncValue(:final value?) when value.isEmpty => ListView(
                children: const [
                  EmptyState(
                    icon: Icons.bed_outlined,
                    message: 'No beds in this ward yet.',
                  ),
                ],
              ),
              AsyncValue(:final value?) => _BedGrid(
                value,
                focusBedId: focusBedId,
              ),
              AsyncValue(:final error?) => ErrorView(
                error,
                onRetry: () => ref.invalidate(wardBedsProvider(wardId)),
              ),
              _ => const SkeletonList(count: 4),
            },
          ),
        ),
      ],
    );
  }
}

/// Two columns on a phone, three on a tablet; jumps to [focusBedId] once.
class _BedGrid extends StatefulWidget {
  const _BedGrid(this.beds, {this.focusBedId});

  final List<Json> beds;
  final int? focusBedId;

  @override
  State<_BedGrid> createState() => _BedGridState();
}

class _BedGridState extends State<_BedGrid> {
  static const _extent = 128.0;
  static const _gap = 12.0;
  final _scroll = ScrollController();
  int? _jumpedTo;

  @override
  void dispose() {
    _scroll.dispose();
    super.dispose();
  }

  void _focus(int columns) {
    final focus = widget.focusBedId;
    if (focus == null || _jumpedTo == focus) return;
    final index = widget.beds.indexWhere((bed) => bed['bedId'] == focus);
    if (index < 0) return;
    _jumpedTo = focus;
    WidgetsBinding.instance.addPostFrameCallback((_) {
      if (!_scroll.hasClients) return;
      final offset = (index ~/ columns) * (_extent + _gap);
      _scroll.jumpTo(offset.clamp(0, _scroll.position.maxScrollExtent));
    });
  }

  @override
  Widget build(BuildContext context) => LayoutBuilder(
    builder: (context, box) {
      final columns = box.maxWidth >= 600 ? 3 : 2;
      _focus(columns);
      return GridView.builder(
        controller: _scroll,
        padding: const EdgeInsets.fromLTRB(16, 12, 16, 24),
        physics: const AlwaysScrollableScrollPhysics(),
        gridDelegate: SliverGridDelegateWithFixedCrossAxisCount(
          crossAxisCount: columns,
          mainAxisExtent: _extent,
          crossAxisSpacing: _gap,
          mainAxisSpacing: _gap,
        ),
        itemCount: widget.beds.length,
        itemBuilder: (_, index) {
          final bed = widget.beds[index];
          return _BedCard(bed, focused: bed['bedId'] == widget.focusBedId);
        },
      );
    },
  );
}

class _BedCard extends StatelessWidget {
  const _BedCard(this.bed, {this.focused = false});

  final Json bed;
  final bool focused;

  @override
  Widget build(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
    final admissionId = bed['admissionId'] as int?;
    final status = bed['status'] as String;
    final occupied = admissionId != null;
    final maintenance = !occupied && status == 'maintenance';
    // The border says the state at a glance: teal occupied, amber out of use.
    final edge = focused
        ? scheme.primary
        : occupied
        ? scheme.primary
        : maintenance
        ? StatusTone.warning
        : null;
    final muted = scheme.onSurfaceVariant;
    return AppCard(
      borderColor: edge,
      borderWidth: focused ? 3 : (edge == null ? 1 : 1.5),
      color: occupied ? null : scheme.surface,
      onTap: occupied
          ? () => context.push('/nurse/admission/$admissionId')
          : null,
      semanticLabel: 'Bed ${bed['bedNumber']}',
      padding: const EdgeInsets.all(AppSpace.md),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        spacing: AppSpace.xs,
        children: [
          Row(
            spacing: 6,
            children: [
              Icon(
                maintenance ? Icons.build_outlined : Icons.bed_outlined,
                size: 20,
                color: occupied ? scheme.primary : muted,
              ),
              Expanded(
                child: Text(
                  bed['bedNumber'] as String,
                  maxLines: 1,
                  overflow: TextOverflow.ellipsis,
                  style: AppText.heading.copyWith(
                    fontWeight: FontWeight.w700,
                    fontFeatures: AppText.tabular,
                  ),
                ),
              ),
            ],
          ),
          if (occupied) ...[
            Text(
              bed['patientName'] as String? ?? '',
              maxLines: 2,
              overflow: TextOverflow.ellipsis,
              style: AppText.rowTitle.copyWith(fontSize: 14),
            ),
            const Spacer(),
            VitalsBadge(bed['lastVitalsAt'] as String?, compact: true),
          ] else
            Text(
              maintenance ? 'Maintenance' : 'Empty',
              style: AppText.rowSubtitle.copyWith(color: muted),
            ),
        ],
      ),
    );
  }
}

/// "IVs running (2)" above the beds, hidden when the ward has none.
class _IvOrdersCard extends ConsumerWidget {
  const _IvOrdersCard();

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final count = ref.watch(wardIvCountProvider);
    if (count == 0) return const SizedBox.shrink();
    final scheme = Theme.of(context).colorScheme;
    return Padding(
      padding: const EdgeInsets.fromLTRB(16, 8, 16, 0),
      child: AppCard(
        borderColor: scheme.primary,
        onTap: () => context.push('/nurse/iv-orders'),
        semanticLabel: 'IVs running ($count)',
        padding: const EdgeInsets.all(AppSpace.md),
        child: Row(
          spacing: AppSpace.sm,
          children: [
            Icon(Icons.water_drop_outlined, color: scheme.primary),
            Expanded(child: Text('IVs running ($count)', style: AppText.rowTitle)),
            Icon(Icons.chevron_right, color: scheme.onSurfaceVariant),
          ],
        ),
      ),
    );
  }
}

/// "Open tasks (2)" above the beds while tasks wait for this nurse.
class _OpenTasksCard extends ConsumerWidget {
  const _OpenTasksCard();

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final open = ref.watch(myTasksProvider).value?.open.length ?? 0;
    if (open == 0) return const SizedBox.shrink();
    final scheme = Theme.of(context).colorScheme;
    return Padding(
      padding: const EdgeInsets.fromLTRB(16, 8, 16, 0),
      child: AppCard(
        borderColor: scheme.primary,
        onTap: () => context.go('/nurse/tasks'),
        semanticLabel: 'Open tasks ($open)',
        padding: const EdgeInsets.all(AppSpace.md),
        child: Row(
          spacing: AppSpace.sm,
          children: [
            Icon(Icons.assignment_outlined, color: scheme.primary),
            Expanded(
              child: Text('Open tasks ($open)', style: AppText.rowTitle),
            ),
            Icon(Icons.chevron_right, color: scheme.onSurfaceVariant),
          ],
        ),
      ),
    );
  }
}
