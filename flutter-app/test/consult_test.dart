import 'dart:convert';

import 'package:bismi_staff/features/consult/consult_api.dart';
import 'package:bismi_staff/features/consult/consult_controller.dart';
import 'package:bismi_staff/features/consult/consult_draft.dart';
import 'package:bismi_staff/features/consult/draft_store.dart';
import 'package:bismi_staff/features/consult/iv_order.dart';
import 'package:bismi_staff/features/consult/order_attempt.dart';
import 'package:bismi_staff/shared/api/api_exception.dart';
import 'package:flutter_test/flutter_test.dart';

/// Round-trips through JSON like the real store.
class MemoryDraftStore implements DraftStore {
  String? saved;

  @override
  Future<ConsultDraft?> read(int doctorId, int visitId) async =>
      saved == null ? null : ConsultDraft.fromJson(jsonDecode(saved!) as Json);
  @override
  Future<void> write(int doctorId, int visitId, ConsultDraft draft) async =>
      saved = jsonEncode(draft);
  @override
  Future<void> clear(int doctorId, int visitId) async => saved = null;
}

/// A small hospital server. [loseReply] does the work and drops the reply;
/// [offline] does nothing at all.
class FakeConsultApi implements ConsultApi {
  Json? saved;
  final rx = <Json>[], labs = <Json>[], ivs = <Json>[];
  final calls = <String>[];
  String? loseReply, refuse;
  bool offline = false;

  Future<void> _write(String name, void Function() work) async {
    calls.add(name);
    if (offline) throw const NetworkException();
    if (refuse == name) {
      throw const ApiException('NO', 'No', status: 400);
    }
    work();
    if (loseReply == name) {
      loseReply = null;
      throw const NetworkException();
    }
  }

  Future<T> _read<T>(T value) async =>
      offline ? throw const NetworkException() : value;

  @override
  Future<Json?> consultation(int visitId) => _read(saved);
  @override
  Future<void> saveConsultation(Json input) => _write(
    input['complete'] == true ? 'complete' : 'draft',
    () => saved = {
      ...input,
      'completedAt': input['complete'] == true ? 'now' : null,
    },
  );
  @override
  Future<List<Json>> prescriptions(int visitId) => _read([...rx]);
  @override
  Future<void> createPrescription(Json input) =>
      _write('createRx', () => rx.add({'id': rx.length + 1, ...input}));
  @override
  Future<void> updatePrescription(int id, Json input) =>
      _write('updateRx', () => rx[id - 1] = {'id': id, ...input});
  @override
  Future<List<Json>> labTests() => _read([
    for (final id in [1, 2, 3]) {'id': id, 'active': true},
  ]);
  @override
  Future<List<Json>> labProfiles() => _read([
    {
      'id': 7,
      'testIds': [2, 3],
    },
  ]);
  @override
  Future<List<Json>> labOrders(int visitId) => _read([...labs]);
  @override
  Future<void> createLabOrder(Json input) => _write('lab', () {
    final ids = {
      ...input['testIds'] as List,
      if ((input['profileIds'] as List).contains(7)) ...[2, 3],
    };
    labs.add({
      'id': labs.length + 1,
      'items': [
        for (final id in ids) {'labTestId': id},
      ],
    });
  });
  @override
  Future<List<Json>> ivOrders(int visitId) => _read([...ivs]);
  @override
  Future<void> createIvOrder(Json input) =>
      _write('iv', () => ivs.add({'id': ivs.length + 1, ...input}));

  @override
  dynamic noSuchMethod(Invocation invocation) => super.noSuchMethod(invocation);
}

void main() {
  late FakeConsultApi api;
  late MemoryDraftStore store;
  late List<Object> failures;

  Future<ConsultController> open() async {
    final consult = ConsultController(
      api: api,
      store: store,
      doctorId: 2,
      visitId: 12,
      onFailure: failures.add,
    );
    await consult.load();
    return consult;
  }

  void fill(ConsultController consult) => consult.change((draft) {
    draft.text['diagnosis'] = 'Gastroenteritis';
    draft.medicines = [
      medicine({'medicineName': 'ORS', 'durationDays': 3}),
      medicine({'medicineName': 'Zinc', 'dosage': '20 mg'}),
      medicine(),
    ];
    draft.tests.add(1);
    draft.profiles.add(7);
    draft.iv = {
      'fluid': ivFluids.first,
      'volume': '500 ml',
      'additives': ['KCl'],
    };
  });

  setUp(() {
    api = FakeConsultApi();
    store = MemoryDraftStore();
    failures = [];
  });

  test('completes once everything else is on the server', () async {
    final consult = await open();
    fill(consult);
    expect(await consult.complete(), isTrue);
    expect(api.calls, ['draft', 'createRx', 'lab', 'iv', 'complete']);
    expect((api.rx.single['items'] as List).length, 2);
    expect(api.rx.single['diagnosis'], 'Gastroenteritis');
    expect(api.ivs.single['medicineName'], 'Normal saline 0.9% (NS) + KCl');
    expect(api.ivs.single['dosage'], '500 ml');
    expect(store.saved, isNull);
    consult.dispose();
    await pumpEventQueue();
    expect(store.saved, isNull);
    expect(api.calls.last, 'complete');
  });

  for (final lost in ['createRx', 'lab', 'iv', 'complete']) {
    test(
      'a lost "$lost" reply duplicates nothing, also after a restart',
      () async {
        api.loseReply = lost;
        final first = await open();
        fill(first);
        expect(await first.complete(), isFalse);
        expect(failures.single, isA<NetworkException>());
        first.dispose();
        await pumpEventQueue();

        final second = await open();
        if (lost == 'complete') {
          expect(second.completedAt, isNotNull);
          expect(store.saved, isNull);
        } else {
          expect(second.draft.text['diagnosis'], 'Gastroenteritis');
          expect(await second.complete(), isTrue);
        }
        expect(api.rx, hasLength(1));
        expect(api.labs, hasLength(1));
        expect(api.ivs, hasLength(1));
        expect(api.saved!['completedAt'], 'now');
      },
    );
  }

  test('a refused order is kept and never completes the consult', () async {
    api.refuse = 'lab';
    final consult = await open();
    fill(consult);
    expect(await consult.complete(), isFalse);
    expect(api.calls, isNot(contains('complete')));
    expect(consult.draft.tests, {1});
    expect(consult.draft.labAttempt, isNull);
    expect(api.ivs, isEmpty);
  });

  test('offline work survives and merges with the desktop', () async {
    api.saved = {'advice': 'Rest', 'completedAt': null};
    final first = await open();
    fill(first);
    api.offline = true;
    expect(await first.saveDraft(manual: true), isFalse);
    expect(first.kept, isTrue);
    first.dispose();
    await pumpEventQueue();

    final offline = await open();
    expect(offline.loaded, isTrue);
    expect(offline.draft.tests, {1});
    api
      ..offline = false
      ..saved = {'advice': 'Rest and fluids', 'completedAt': null};
    final back = await open();
    expect(back.draft.text['advice'], 'Rest and fluids');
    expect(back.draft.text['diagnosis'], 'Gastroenteritis');
  });

  test(
    'medicines changed on the desktop are reviewed, not overwritten',
    () async {
      final consult = await open();
      fill(consult);
      api.rx.add({
        'id': 1,
        'doctorId': 2,
        'items': [
          medicine({'medicineName': 'Metronidazole'}),
        ],
      });
      expect(await consult.complete(), isFalse);
      expect(failures.single, isA<ConsultProblem>());
      expect(consult.draft.filledMedicines.map((row) => row['medicineName']), [
        'ORS',
        'Zinc',
        'Metronidazole',
      ]);
      expect(await consult.complete(), isTrue);
      expect((api.rx.single['items'] as List), hasLength(3));
    },
  );

  test('an IV order without a fluid or a nameless medicine blocks', () async {
    final consult = await open();
    consult.change((draft) => draft.iv = {'volume': '500 ml'});
    expect(await consult.complete(), isFalse);
    consult.change((draft) {
      draft.iv = null;
      draft.medicines = [
        medicine({'dosage': '5 mg'}),
      ];
    });
    expect(await consult.complete(), isFalse);
    expect(api.calls, isEmpty);
  });

  test('the fullest IV order fits the server limits', () {
    for (final fluid in ivFluids) {
      final input = ivInput(1, {
        'fluid': fluid,
        'additives': ivAdditives,
        'rate': 'x' * 35,
        'duration': 'y' * 35,
      });
      expect(
        utf8.encode(input['medicineName'] as String).length,
        lessThan(121),
      );
      expect((input['frequency'] as String).length, lessThan(81));
    }
  });
}
