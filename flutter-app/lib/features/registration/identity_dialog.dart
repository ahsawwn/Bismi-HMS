import 'package:material_ui/material_ui.dart';

import '../../shared/widgets/compact_dialog.dart';
import '../consult/consult_draft.dart';

/// What reception chose when the CNIC or phone already belongs to someone.
sealed class IdentityChoice {
  const IdentityChoice();
}

class UseExisting extends IdentityChoice {
  const UseExisting(this.patientId);
  final int patientId;
}

class CreateWithSharedPhone extends IdentityChoice {
  const CreateWithSharedPhone();
}

/// The records that already own what was typed, from `check_patient_identity`.
/// A CNIC can never be registered twice, so a CNIC match offers only that
/// patient. A shared phone (family members) may also be registered as new.
/// Never merges anything by itself.
Future<IdentityChoice?> askAboutExisting(
  BuildContext context,
  Json matches,
) async {
  final byCnic = matches['cnicMatch'] as Json?;
  final byPhone = (matches['phoneMatches'] as List? ?? const []).cast<Json>();
  if (byCnic == null && byPhone.isEmpty) return null;
  final first = byCnic ?? byPhone.first;
  return showDialog<IdentityChoice>(
    context: context,
    builder: (context) => CompactDialog(
      title: 'Patient exists: ${first['name']}',
      content: Column(
        mainAxisSize: MainAxisSize.min,
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Text(
            byCnic != null
                ? 'This CNIC is already registered. Use this patient?'
                : 'This phone is already registered. Use this patient or '
                      'create new with same phone?',
          ),
          for (final other in byCnic == null ? byPhone.skip(1) : <Json>[])
            TextButton(
              onPressed: () =>
                  Navigator.pop(context, UseExisting(other['id'] as int)),
              child: Text('Use ${other['name']} instead'),
            ),
          if (byCnic == null)
            Padding(
              padding: const EdgeInsets.only(top: 8),
              child: OutlinedButton(
                onPressed: () =>
                    Navigator.pop(context, const CreateWithSharedPhone()),
                child: const Text('Create new with same phone'),
              ),
            ),
        ],
      ),
      primary: FilledButton(
        onPressed: () =>
            Navigator.pop(context, UseExisting(first['id'] as int)),
        child: const Text('Use this patient'),
      ),
    ),
  );
}
