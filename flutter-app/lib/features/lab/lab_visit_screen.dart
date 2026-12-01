import 'package:material_ui/material_ui.dart';

import '../../shared/widgets/empty_state.dart';

class LabVisitScreen extends StatelessWidget {
  const LabVisitScreen({super.key, required this.visitId});

  final int visitId;

  @override
  Widget build(BuildContext context) => Scaffold(
    appBar: AppBar(title: Text('Visit #$visitId')),
    body: const EmptyState(
      icon: Icons.science_outlined,
      message: 'Coming in Prompt 2',
    ),
  );
}
