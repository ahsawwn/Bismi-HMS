import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';
import 'package:material_ui/material_ui.dart';

import '../../shared/theme/app_theme.dart';
import '../../shared/widgets/app_card.dart';
import '../../shared/widgets/empty_state.dart';
import '../consult/consult_draft.dart';
import 'vitals_badge.dart';
import 'ward_api.dart';
import 'ward_picker.dart';
import '../../shared/widgets/error_card.dart';
import '../../shared/widgets/skeleton.dart';

/// The ward's beds as a grid: empty, occupied (tap → patient) or maintenance.
class BedsScreen extends ConsumerWidget {
  const BedsScreen({super.key});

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
        const WardPicker(),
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
              AsyncValue(:final value?) => LayoutBuilder(
                builder: (context, box) => GridView.builder(
                  padding: const EdgeInsets.fromLTRB(16, 12, 16, 24),
                  physics: const AlwaysScrollableScrollPhysics(),
                  // Two columns on a phone, three on a tablet.
                  gridDelegate: SliverGridDelegateWithFixedCrossAxisCount(
                    crossAxisCount: box.maxWidth >= 600 ? 3 : 2,
                    mainAxisExtent: 128,
                    crossAxisSpacing: 12,
                    mainAxisSpacing: 12,
                  ),
                  itemCount: value.length,
                  itemBuilder: (_, index) => _BedCard(value[index]),
                ),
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

class _BedCard extends StatelessWidget {
  const _BedCard(this.bed);

  final Json bed;

  @override
  Widget build(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
    final admissionId = bed['admissionId'] as int?;
    final status = bed['status'] as String;
    final occupied = admissionId != null;
    final maintenance = !occupied && status == 'maintenance';
    // The border says the state at a glance: teal occupied, amber out of use.
    final edge = occupied
        ? scheme.primary
        : maintenance
        ? StatusTone.warning
        : null;
    final muted = scheme.onSurfaceVariant;
    return AppCard(
      borderColor: edge,
      borderWidth: edge == null ? 1 : 1.5,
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
