import 'package:material_ui/material_ui.dart';

import '../../shared/widgets/compact_dialog.dart';

enum SharedPhoneAnswer { samePerson, differentPerson }

/// The server's "This phone is used by … Same person?" — a real question,
/// never guessed: same person reuses that record, different registers anew.
Future<SharedPhoneAnswer?> askSharedPhone(
  BuildContext context,
  String question,
) => showDialog<SharedPhoneAnswer>(
  context: context,
  builder: (context) => CompactDialog(
    title: 'Phone already registered',
    content: Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: [
        Text(question),
        const SizedBox(height: 16),
        OutlinedButton(
          onPressed: () =>
              Navigator.pop(context, SharedPhoneAnswer.differentPerson),
          child: const Text('No, a different person'),
        ),
      ],
    ),
    primary: FilledButton(
      onPressed: () => Navigator.pop(context, SharedPhoneAnswer.samePerson),
      child: const Text('Yes, same person'),
    ),
  ),
);
