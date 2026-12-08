import 'package:material_ui/material_ui.dart';

import '../../shared/money.dart';
import '../consult/consult_draft.dart';
import 'detail_sheet.dart';
import 'today_cards.dart';

/// Today's figures. Each tap opens a read-only breakdown.
List<Widget> adminTiles(BuildContext context, Json data) {
  final revenue = (data['revenueByMethod'] as Map).cast<String, dynamic>();
  return [
    StatTile(
      label: 'Revenue today',
      value: formatMoney(data['revenueTotalPaise'] as int),
      icon: Icons.payments_outlined,
      onTap: () => showDetailSheet(
        context,
        title: 'Revenue by method',
        rows: [
          for (final MapEntry(:key, :value) in revenue.entries)
            if (value != 0) (methodLabel(key), formatMoney(value as int)),
          ('Total', formatMoney(data['revenueTotalPaise'] as int)),
        ],
        note: 'Payments received on today\'s shifts, refunds included.',
      ),
    ),
    _patientsTile(context, data),
    _outstandingTile(context, data),
    StatTile(
      label: 'Waiting now',
      value: '${data['tokensWaiting']}',
      caption: '${data['tokensInConsult']} in consult',
      icon: Icons.hourglass_top,
    ),
  ];
}

List<Widget> receptionTiles(BuildContext context, Json data) => [
  StatTile(
    label: 'Patients waiting',
    value: '${data['tokensWaiting']}',
    caption:
        '${data['tokensInConsult']} in consult · ${data['tokensIssued']} tokens',
    icon: Icons.hourglass_top,
  ),
  StatTile(
    label: 'Unpaid visits today',
    value: '${data['unpaidVisitsToday']}',
    caption: formatMoney(data['unpaidTodayPaise'] as int),
    icon: Icons.receipt_long_outlined,
    onTap: () => showDetailSheet(
      context,
      title: 'Unpaid',
      rows: [
        ('Today\'s visits owing', '${data['unpaidVisitsToday']}'),
        (
          'Owed on today\'s visits',
          formatMoney(data['unpaidTodayPaise'] as int),
        ),
        ('All outstanding', formatMoney(data['outstandingPaise'] as int)),
      ],
      note: 'Payments are taken at the reception desk.',
    ),
  ),
  _patientsTile(context, data),
  StatTile(
    label: 'Appointments',
    value: '${data['appointmentsToday']}',
    caption: 'follow-ups due today',
    icon: Icons.event_outlined,
  ),
];

Widget _patientsTile(BuildContext context, Json data) => StatTile(
  label: 'Patients today',
  value: '${data['patientsToday']}',
  caption: '${data['tokensIssued']} tokens issued',
  icon: Icons.groups_outlined,
  onTap: () => showDetailSheet(
    context,
    title: 'Patients today',
    rows: [
      ('Patients', '${data['patientsToday']}'),
      ('Visits', '${data['visitsToday']}'),
      ('Tokens issued', '${data['tokensIssued']}'),
      ('Waiting', '${data['tokensWaiting']}'),
      ('In consult', '${data['tokensInConsult']}'),
    ],
  ),
);

Widget _outstandingTile(BuildContext context, Json data) => StatTile(
  label: 'Outstanding',
  value: formatMoney(data['outstandingPaise'] as int),
  caption: '${data['outstandingPatients']} patients',
  icon: Icons.account_balance_wallet_outlined,
  onTap: () => showDetailSheet(
    context,
    title: 'Outstanding',
    rows: [
      ('All unpaid balances', formatMoney(data['outstandingPaise'] as int)),
      ('Patients owing', '${data['outstandingPatients']}'),
      ('Owed on today\'s visits', formatMoney(data['unpaidTodayPaise'] as int)),
    ],
  ),
);
