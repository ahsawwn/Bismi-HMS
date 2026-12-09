import 'package:material_ui/material_ui.dart';

import '../../../shared/api/api_exception.dart';
import '../../consult/consult_draft.dart';
import 'lab_blood_api.dart';

/// Available units with the server's verdict. Incompatible units cannot be
/// ticked, and no more than [limit] can be.
class MatchCandidates extends StatelessWidget {
  const MatchCandidates({
    super.key,
    required this.candidates,
    required this.picked,
    required this.limit,
    required this.onToggle,
  });

  final Future<Json>? candidates;
  final Set<int> picked;
  final int limit;
  final void Function(int unitId, bool on) onToggle;

  @override
  Widget build(BuildContext context) {
    if (candidates == null) {
      return const Center(child: Text('Choose the patient group first.'));
    }
    return FutureBuilder<Json>(
      future: candidates,
      builder: (context, snap) {
        if (snap.hasError) return Center(child: Text(errorText(snap.error!)));
        if (!snap.hasData) {
          return const Center(child: CircularProgressIndicator());
        }
        final list = (snap.data!['candidates'] as List).cast<Json>();
        if (list.isEmpty) {
          return const Center(child: Text('No available units.'));
        }
        return ListView(children: [for (final c in list) _tile(context, c)]);
      },
    );
  }

  Widget _tile(BuildContext context, Json c) {
    final scheme = Theme.of(context).colorScheme;
    final unit = c['unit'] as Json;
    final id = unit['id'] as int;
    final ok = c['compatible'] == true;
    final full = !picked.contains(id) && picked.length >= limit;
    return CheckboxListTile(
      value: picked.contains(id),
      onChanged: !ok || full ? null : (on) => onToggle(id, on == true),
      title: Text('Bag ${unit['bagNumber']}'),
      subtitle: Text(
        '${unit['bloodGroup']} ${componentLabel(unit['component'])} · '
        'exp ${unit['expiryOn']} (${unit['daysToExpiry']} d)\n'
        '${ok ? 'Compatible' : c['reason'] ?? 'Not compatible'}',
        style: TextStyle(color: ok ? null : scheme.error),
      ),
      isThreeLine: true,
    );
  }
}
