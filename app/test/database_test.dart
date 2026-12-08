import 'package:drift/drift.dart' hide isNull, isNotNull;
import 'package:drift/native.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:shirotaru_app/core/storage/database.dart';
import 'package:shirotaru_app/core/storage/file_store.dart';
import 'package:shirotaru_app/core/storage/session_repository.dart';

SessionsCompanion row(
  String id, {
  String name = '',
  String notes = '',
  int startedAt = 0,
  int durationMs = 60000,
  String mode = 'free',
  String? followsId,
  int gapCount = 0,
  double? accuracy,
  String rawFile = '',
}) => SessionsCompanion.insert(
  id: id,
  startedAt: startedAt,
  name: Value(name),
  notes: Value(notes),
  durationMs: Value(durationMs),
  mode: Value(mode),
  followsId: Value(followsId),
  gapCount: Value(gapCount),
  accuracySummary: Value(accuracy),
  rawFile: Value(rawFile),
);

void main() {
  late AppDatabase db;
  setUp(() => db = AppDatabase(NativeDatabase.memory()));
  tearDown(() => db.close());

  Future<List<String>> ids(SessionQuery q) async =>
      (await db.watchSessions(q).first).map((s) => s.id).toList();

  test('the three starter drills are seeded once', () async {
    final presets = await db.watchDrillPresets().first;
    expect(presets.map((p) => p.elevationDeg), [0, 30, -30]);
    expect(presets.every((p) => p.isStarter && p.marginPct == 50), isTrue);
    await db.ensureStarterDrills();
    expect(await db.watchDrillPresets().first, hasLength(3));
  });

  group('sessions', () {
    setUp(() async {
      await db.upsertSession(
        row(
          'a',
          name: 'Morning drill',
          startedAt: 1000,
          durationMs: 90000,
          mode: 'drill',
          accuracy: 70,
        ),
      );
      await db.upsertSession(
        row(
          'b',
          name: 'Kata',
          notes: 'felt slow',
          startedAt: 3000,
          durationMs: 30000,
          gapCount: 2,
          accuracy: 85,
        ),
      );
      await db.upsertSession(
        row(
          'c',
          name: 'Follow-up',
          startedAt: 2000,
          durationMs: 60000,
          mode: 'follow',
          followsId: 'a',
        ),
      );
      await db.upsertSession(
        row(
          'd',
          startedAt: 4000,
          durationMs: 10000,
          mode: 'follow',
          followsId: 'c',
        ),
      );
    });

    test('sort orders', () async {
      expect(await ids(const SessionQuery()), ['d', 'b', 'c', 'a']);
      expect(await ids(const SessionQuery(sort: SessionSort.oldest)), [
        'a',
        'c',
        'b',
        'd',
      ]);
      expect(await ids(const SessionQuery(sort: SessionSort.longest)), [
        'a',
        'c',
        'b',
        'd',
      ]);
      final byAccuracy = await ids(
        const SessionQuery(sort: SessionSort.accuracy),
      );
      expect(byAccuracy.take(2), ['b', 'a']);
    });

    test('filters', () async {
      expect(await ids(const SessionQuery(text: 'slow')), ['b']);
      expect(await ids(const SessionQuery(text: 'MORNING')), ['a']);
      expect(await ids(const SessionQuery(mode: 'follow')), ['d', 'c']);
      expect(await ids(const SessionQuery(hasGaps: true)), ['b']);
      expect(await ids(const SessionQuery(minDurationS: 60)), ['c', 'a']);
      expect(
        await ids(
          SessionQuery(from: DateTime.fromMillisecondsSinceEpoch(2500)),
        ),
        ['d', 'b'],
      );
      expect(
        await ids(SessionQuery(to: DateTime(1969, 12, 30))),
        isEmpty,
        reason: 'the whole last day counts, nothing before the epoch exists',
      );
      expect(await ids(SessionQuery(from: DateTime(2100))), isEmpty);
      expect(
        await ids(const SessionQuery(text: '%')),
        isEmpty,
        reason: 'a percent sign is literal, not a wildcard',
      );
    });

    test('lineage keeps the descendants of a session, in list order', () async {
      expect(await ids(const SessionQuery(lineageRootId: 'a')), ['d', 'c']);
      expect(await ids(const SessionQuery(lineageRootId: 'c')), ['d']);
      expect(await ids(const SessionQuery(lineageRootId: 'd')), isEmpty);
      expect(await ids(const SessionQuery(lineageRootId: 'zzz')), isEmpty);
    });

    test('names and notes are edited in place', () async {
      await db.setSessionName('a', 'Renamed');
      await db.setSessionNotes('a', 'n');
      final s = (await db.sessionById('a'))!;
      expect((s.name, s.notes), ('Renamed', 'n'));
      expect(await db.sessionById('missing'), isNull);
      expect(await db.watchSession('a').first, isNotNull);
    });

    test(
      'soft delete hides, undo restores, purge removes with files',
      () async {
        await db.upsertSession(row('e', startedAt: 5, rawFile: 'e.sbo'));
        await db.softDeleteSession('e', 1000);
        expect(await db.sessionById('e'), isNull);
        expect(await db.sessionCount(), 4);
        await db.restoreSession('e');
        expect(await db.sessionById('e'), isNotNull);
        await db.softDeleteSession('e', 1000);
        await db.softDeleteSession('a', 99999);
        expect(await db.purgeDeleted(5000), ['e.sbo']);
        expect(
          await db.sessionCount(),
          3,
          reason: 'a is hidden but not yet purged',
        );
      },
    );

    test('deleting a reference clears the link of its follow-ups', () async {
      await db.softDeleteSession('a', 1);
      await db.purgeDeleted(10);
      final c = (await db.sessionById('c'))!;
      expect(c.followsId, isNull);
    });

    test('everything can be removed, keeping the starter drills', () async {
      await db.putViewState('a', '{}', 1);
      await db.appendBlob('x.sbo', Uint8List.fromList([1]));
      await db.upsertSession(row('f', rawFile: 'f.sbo'));
      final files = await db.deleteAllData();
      expect(files, contains('f.sbo'));
      expect(await db.sessionCount(), 0);
      expect(await db.viewState('a'), isNull);
      expect(await db.blobBytes(), 0);
      expect(await db.watchDrillPresets().first, hasLength(3));
    });
  });

  test('descendantsOf follows cycles safely', () {
    // Two rows pointing at each other cannot loop forever.
    final rows = [
      Session(
        id: 'x',
        name: '',
        notes: '',
        startedAt: 0,
        durationMs: 0,
        mode: 'free',
        followsId: 'y',
        calibrationJson: '{}',
        firmwareVersion: '',
        topology: '',
        gapCount: 0,
        interrupted: false,
        approximateReplay: false,
        rawFile: '',
      ),
      Session(
        id: 'y',
        name: '',
        notes: '',
        startedAt: 0,
        durationMs: 0,
        mode: 'free',
        followsId: 'x',
        calibrationJson: '{}',
        firmwareVersion: '',
        topology: '',
        gapCount: 0,
        interrupted: false,
        approximateReplay: false,
        rawFile: '',
      ),
    ];
    expect(AppDatabase.descendantsOf('x', rows).map((s) => s.id), ['y']);
  });

  test('view state is saved and replaced', () async {
    expect(await db.viewState('s'), isNull);
    await db.putViewState('s', '{"t":1}', 1);
    await db.putViewState('s', '{"t":2}', 2);
    expect(await db.viewState('s'), '{"t":2}');
  });

  test('blobs append in order, replace and delete', () async {
    await db.appendBlob('f', Uint8List.fromList([1, 2]));
    await db.appendBlob('f', Uint8List.fromList([3]));
    expect((await db.blobChunks('f')).expand((c) => c), [1, 2, 3]);
    expect(await db.blobBytes(), 3);
    await db.replaceBlob('f', Uint8List.fromList([9]));
    expect((await db.blobChunks('f')).expand((c) => c), [9]);
    await db.deleteBlob('f');
    expect(await db.blobChunks('f'), isEmpty);
  });

  test('chart presets list by name', () async {
    await db
        .into(db.chartPresets)
        .insert(
          ChartPresetsCompanion.insert(
            id: '1',
            name: 'b',
            json: '{}',
            updatedAt: 1,
          ),
        );
    await db
        .into(db.chartPresets)
        .insert(
          ChartPresetsCompanion.insert(
            id: '2',
            name: 'a',
            json: '{}',
            updatedAt: 1,
          ),
        );
    expect((await db.watchChartPresets().first).map((p) => p.name), ['a', 'b']);
  });

  group('FileStore implementations', () {
    for (final (name, make) in <(String, FileStore Function(AppDatabase))>[
      ('memory', (_) => MemoryFileStore()),
      ('drift blobs', DriftFileStore.new),
    ]) {
      test('$name: append, read, truncate, write, delete', () async {
        final fs = make(db);
        expect(await fs.read('a.sbo'), isNull);
        expect(await fs.length('a.sbo'), 0);
        await fs.append('a.sbo', Uint8List.fromList([1, 2, 3]));
        await fs.append('a.sbo', Uint8List.fromList([4, 5]));
        expect(await fs.read('a.sbo'), [1, 2, 3, 4, 5]);
        expect(await fs.length('a.sbo'), 5);
        expect(await fs.totalBytes(), 5);
        await fs.truncate('a.sbo', 3);
        expect(await fs.read('a.sbo'), [1, 2, 3]);
        await fs.truncate('a.sbo', 99);
        expect(await fs.read('a.sbo'), [1, 2, 3], reason: 'never grows');
        await fs.truncate('missing', 1);
        await fs.write('a.sbo', Uint8List.fromList([7]));
        expect(await fs.read('a.sbo'), [7]);
        await fs.delete('a.sbo');
        await fs.delete('a.sbo');
        expect(await fs.read('a.sbo'), isNull);
      });
    }
  });

  group('LocalSessionRepository', () {
    test(
      'delete hides at once; the undo window then purges row and file',
      () async {
        var now = DateTime.utc(2026, 12, 7, 12);
        final files = MemoryFileStore();
        await files.write('a.sbo', Uint8List.fromList([1]));
        await db.upsertSession(row('a', rawFile: 'a.sbo'));
        final repo = LocalSessionRepository(db, files, clock: () => now);

        expect(await repo.count(), 1);
        await repo.delete('a');
        expect(await repo.get('a'), isNull);
        expect(await repo.count(), 0);

        await repo.undoDelete('a');
        expect(await repo.get('a'), isNotNull);
        expect(await repo.readRaw((await repo.get('a'))!), [1]);

        await repo.delete('a');
        now = now.add(const Duration(seconds: 5));
        await repo.collectGarbage();
        expect(await files.read('a.sbo'), isNotNull, reason: 'still undoable');
        now = now.add(const Duration(seconds: 6));
        await repo.collectGarbage();
        expect(await files.read('a.sbo'), isNull);
        expect(await db.sessionById('a'), isNull);
      },
    );

    test('rename, notes, storage and delete-all', () async {
      final files = MemoryFileStore();
      await files.write('z.csv', Uint8List.fromList([1, 2]));
      await db.upsertSession(row('a'));
      await db.upsertSession(row('z', rawFile: 'z.csv'));
      final repo = LocalSessionRepository(db, files);
      await repo.rename('a', 'New');
      await repo.setNotes('a', 'N');
      final a = (await repo.get('a'))!;
      expect((a.name, a.notes), ('New', 'N'));
      expect(await repo.readRaw(a), isNull, reason: 'no raw file recorded');
      expect(await repo.storageBytes(), 2);
      expect(await repo.watch(const SessionQuery()).first, hasLength(2));
      expect(await repo.watchOne('a').first, isNotNull);
      await repo.deleteAll();
      expect(await repo.count(), 0);
      expect(await repo.storageBytes(), 0);
    });
  });
}
