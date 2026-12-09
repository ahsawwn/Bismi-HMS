import 'package:flutter/services.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';
import 'package:material_ui/material_ui.dart';
import 'package:url_launcher/url_launcher.dart';

import '../../shared/theme/tokens.dart';
import '../../shared/widgets/app_messages.dart';
import '../consult/consult_draft.dart';
import 'patients_api.dart';
import 'record_sheets.dart';

/// What desk staff may do from a phone: create a visit + token, look at
/// today's visit, copy an identifier, ring the patient. Nothing that needs
/// the printer or the drawer.
class DeskQuickActions extends ConsumerWidget {
  const DeskQuickActions({
    super.key,
    required this.patientId,
    required this.patient,
    required this.openVisit,
  });

  final int patientId;
  final Json patient;
  final Json? openVisit;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final cnic = blankToNull(patient['cnic']);
    final phone = blankToNull(patient['phone']);
    final visit = openVisit;
    return SingleChildScrollView(
      scrollDirection: Axis.horizontal,
      padding: const EdgeInsets.symmetric(
        horizontal: AppSpace.lg,
        vertical: AppSpace.xs,
      ),
      child: Row(
        spacing: AppSpace.sm,
        children: [
          FilledButton.icon(
            icon: const Icon(Icons.add_task),
            label: const Text('Create Visit'),
            onPressed: () => context.push('/reception/visit/new/$patientId'),
          ),
          if (visit != null)
            ActionChip(
              avatar: const Icon(Icons.assignment_outlined),
              label: Text('Open visit${_token(visit)}'),
              onPressed: () =>
                  _openVisit(context, ref, visit['visitId'] as int),
            ),
          if (cnic != null)
            ActionChip(
              avatar: const Icon(Icons.badge_outlined),
              label: const Text('Copy CNIC'),
              onPressed: () => _copy(cnic, 'CNIC'),
            ),
          if (phone != null) ...[
            ActionChip(
              avatar: const Icon(Icons.copy),
              label: const Text('Copy phone'),
              onPressed: () => _copy(phone, 'Phone'),
            ),
            ActionChip(
              avatar: const Icon(Icons.call_outlined),
              label: const Text('Call patient'),
              onPressed: () => _call(phone),
            ),
          ],
        ],
      ),
    );
  }

  String _token(Json visit) => blankToNull(visit['tokenLabel']) == null
      ? ''
      : ' · ${visit['tokenLabel']}';

  Future<void> _openVisit(
    BuildContext context,
    WidgetRef ref,
    int visitId,
  ) async {
    try {
      final visits = await ref.read(patientVisitsProvider(patientId).future);
      final visit = visits.where((v) => v['id'] == visitId).firstOrNull;
      if (!context.mounted) return;
      if (visit == null) {
        showMessage('Visit not found. Pull to refresh.');
        return;
      }
      await showConsultSheet(context, visit);
    } catch (error) {
      showFailure(error);
    }
  }

  Future<void> _copy(String value, String what) async {
    await Clipboard.setData(ClipboardData(text: value));
    showMessage('$what copied');
  }

  Future<void> _call(String phone) async {
    final digits = phone.replaceAll(RegExp(r'[^0-9+]'), '');
    final launched = await launchUrl(Uri(scheme: 'tel', path: digits));
    if (!launched) showMessage('No dialer on this phone');
  }
}

/// Small banner on reception records: what stays at the desk.
class DeskOnlyBanner extends StatelessWidget {
  const DeskOnlyBanner(this.text, {super.key});

  final String text;

  @override
  Widget build(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
    return Container(
      width: double.infinity,
      color: scheme.surfaceContainerHighest,
      padding: const EdgeInsets.symmetric(
        horizontal: AppSpace.lg,
        vertical: AppSpace.sm,
      ),
      child: Row(
        spacing: AppSpace.sm,
        children: [
          Icon(
            Icons.desktop_windows_outlined,
            size: 18,
            color: scheme.onSurfaceVariant,
          ),
          Expanded(
            child: Text(
              text,
              style: AppText.caption.copyWith(color: scheme.onSurfaceVariant),
            ),
          ),
        ],
      ),
    );
  }
}
