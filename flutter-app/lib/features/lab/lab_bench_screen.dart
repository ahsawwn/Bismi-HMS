import 'package:material_ui/material_ui.dart';

import 'blood/blood_bank_page.dart';
import 'lab_completed_screen.dart';
import 'lab_queue_screen.dart';

/// Lab shell "Queue" tab: pending orders, today's completed orders and the
/// blood bank bench, side by side as top tabs. (The bottom bar's slot that
/// used to hold Completed now holds Tests.)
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
            child: TabBarView(
              children: [
                LabQueueScreen(),
                LabCompletedScreen(),
                BloodBankPage(),
              ],
            ),
          ),
        ],
      ),
    );
  }
}
