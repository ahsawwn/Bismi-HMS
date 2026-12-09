import 'package:go_router/go_router.dart';
import 'package:material_ui/material_ui.dart';

import 'blood/blood_bank_page.dart';
import 'lab_completed_screen.dart';
import 'lab_queue_screen.dart';

/// Lab shell "Queue" tab: pending orders, today's completed orders and the
/// blood bank bench, side by side as top tabs. (The bottom bar's slot that
/// used to hold Completed now holds Tests.) "Walk-in" registers a counter
/// patient; reception collects the money.
class LabBenchScreen extends StatelessWidget {
  const LabBenchScreen({super.key});

  @override
  Widget build(BuildContext context) {
    return const DefaultTabController(
      length: 3,
      child: Column(
        children: [
          TabBar(
            tabs: [
              Tab(text: 'Pending'),
              Tab(text: 'Completed'),
              Tab(text: 'Blood'),
            ],
          ),
          Expanded(
            child: Stack(
              children: [
                TabBarView(
                  children: [
                    LabQueueScreen(),
                    LabCompletedScreen(),
                    BloodBankPage(),
                  ],
                ),
                Positioned(right: 16, bottom: 16, child: _WalkinButton()),
              ],
            ),
          ),
        ],
      ),
    );
  }
}

class _WalkinButton extends StatelessWidget {
  const _WalkinButton();

  @override
  Widget build(BuildContext context) => FloatingActionButton.extended(
    heroTag: null,
    onPressed: () => context.push('/lab/walkin'),
    icon: const Icon(Icons.person_add_alt_1),
    label: const Text('Walk-in'),
  );
}
