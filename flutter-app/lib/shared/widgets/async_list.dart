import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../api/api_exception.dart';
import 'empty_state.dart';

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
      return const Center(child: CircularProgressIndicator());
    }
    final rows = value.hasValue ? items(value.value as T) : const <Widget>[];
    return RefreshIndicator(
      onRefresh: _refresh,
      child: CustomScrollView(
        physics: const AlwaysScrollableScrollPhysics(),
        slivers: [
          if (value.hasError && value.hasValue)
            SliverToBoxAdapter(child: _ErrorText(value.error!)),
          if (rows.isEmpty)
            SliverFillRemaining(
              hasScrollBody: false,
              child: value.hasValue
                  ? EmptyState(
                      icon: Icons.inbox_outlined,
                      message: empty(value.value as T),
                    )
                  : EmptyState(
                      icon: Icons.error_outline,
                      message: errorText(value.error!),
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

class _ErrorText extends StatelessWidget {
  const _ErrorText(this.error);

  final Object error;

  @override
  Widget build(BuildContext context) => Padding(
    padding: const EdgeInsets.fromLTRB(16, 12, 16, 0),
    child: Text(
      errorText(error),
      style: TextStyle(color: Theme.of(context).colorScheme.error),
    ),
  );
}
