import 'package:material_ui/material_ui.dart';

/// Before opening anything over the form, so that closing it doesn't bring the
/// keyboard back over what was just chosen.
void closeKeyboard() => FocusManager.instance.primaryFocus?.unfocus();

/// A collapsible part of the consult. Its fields survive being collapsed.
class SectionCard extends StatelessWidget {
  const SectionCard({
    super.key,
    required this.title,
    required this.children,
    this.summary,
  });

  final String title;

  /// Tells what a collapsed section holds.
  final String? summary;
  final List<Widget> children;

  @override
  Widget build(BuildContext context) => Card(
    clipBehavior: Clip.antiAlias,
    child: ExpansionTile(
      initiallyExpanded: true,
      maintainState: true,
      shape: const Border(),
      minTileHeight: 56,
      tilePadding: const EdgeInsets.symmetric(horizontal: 16),
      title: Text(title, style: Theme.of(context).textTheme.titleMedium),
      subtitle: summary == null
          ? null
          : Text(summary!, style: Theme.of(context).textTheme.bodySmall),
      childrenPadding: const EdgeInsets.fromLTRB(16, 4, 16, 16),
      expandedCrossAxisAlignment: CrossAxisAlignment.stretch,
      children: children,
    ),
  );
}
