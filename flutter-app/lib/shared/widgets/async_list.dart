import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import 'empty_state.dart';
import 'error_card.dart';
import 'skeleton.dart';

/// A pull-to-refresh list of cards. While refreshing, or after a failed
/// refresh, the last loaded rows stay on screen.
class AsyncList<T> extends StatelessWidget {
  const AsyncList({
    super.key,
    required this.value,
    required this.onRefresh,
    required this.items,
    required this.empty,
  });

  final AsyncValue<T> value;
  final Future<Object?> Function() onRefresh;
  final List<Widget> Function(T data) items;
  final String Function(T data) empty;

  Future<void> _refresh() async {
    try {
      await onRefresh();
    } catch (_) {
      // The provider holds the error; it is shown in the list.
    }
  }

  @override
  Widget build(BuildContext context) {
    if (!value.hasValue && !value.hasError) {
      return const SkeletonList();
    }
    final rows = value.hasValue ? items(value.value as T) : const <Widget>[];
    return RefreshIndicator(
      onRefresh: _refresh,
      child: CustomScrollView(
        physics: const AlwaysScrollableScrollPhysics(),
        slivers: [
          if (value.hasError && value.hasValue)
            SliverPadding(
              padding: const EdgeInsets.fromLTRB(16, 12, 16, 0),
              sliver: SliverToBoxAdapter(
                child: ErrorCard(value.error!, onRetry: _refresh),
              ),
            ),
          if (rows.isEmpty)
            SliverFillRemaining(
              hasScrollBody: false,
              child: value.hasValue
                  ? EmptyState(
                      icon: Icons.inbox_outlined,
                      message: empty(value.value as T),
                    )
                  : Padding(
                      padding: const EdgeInsets.all(16),
                      child: Align(
                        alignment: Alignment.topCenter,
                        child: ErrorCard(value.error!, onRetry: _refresh),
                      ),
                    ),
            )
          else
            SliverPadding(
              padding: const EdgeInsets.all(16),
              sliver: SliverList.separated(
                itemCount: rows.length,
                itemBuilder: (_, index) => rows[index],
                separatorBuilder: (_, _) => const SizedBox(height: 8),
              ),
            ),
        ],
      ),
    );
  }
}
