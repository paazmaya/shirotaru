import 'dart:convert';
import 'dart:typed_data';

import 'package:flutter_test/flutter_test.dart';
import 'package:shirotaru_app/core/files/file_service.dart';
import 'package:shirotaru_app/features/sessions/session_transfer.dart';
import 'package:shirotaru_bridge/shirotaru_bridge.dart' as core;

import 'support/fake_analysis.dart';
import 'support/fakes.dart';
import 'support/harness.dart';

PickedFile file(String name, [String text = 'x']) =>
    PickedFile(name, Uint8List.fromList(utf8.encode(text)));

SessionTransfer transferOf(
  TestEnv env,
  FakeRustBridge bridge, {
  String Function()? newId,
}) => SessionTransfer(
  bridge: bridge,
  db: env.db,
  files: env.files,
  log: env.log,
  clock: () => DateTime(2026, 12, 7, 9),
  newId: newId ?? () => 'new-id',
);

void main() {
  group('grouping', () {
    test('a ZIP stands alone', () {
      final groups = SessionTransfer.group([file('a.zip')]);
      expect(groups.single.main.name, 'a.zip');
      expect(groups.single.meta, isNull);
    });

    test('a CSV takes the metadata file that carries its name', () {
      final groups = SessionTransfer.group([
        file('one_meta.json'),
        file('two.csv'),
        file('one.csv'),
        file('two_meta.json'),
      ]);
      final byName = {for (final g in groups) g.main.name: g.meta?.name};
      expect(byName, {'one.csv': 'one_meta.json', 'two.csv': 'two_meta.json'});
    });

    test(
      'a lone CSV and a lone JSON belong together whatever they are named',
      () {
        final groups = SessionTransfer.group([file('a.csv'), file('b.json')]);
        expect(groups.single.meta?.name, 'b.json');
      },
    );

    test('several CSVs do not guess a metadata file', () {
      final groups = SessionTransfer.group([
        file('a.csv'),
        file('b.csv'),
        file('other.json'),
      ]);
      expect(groups.every((g) => g.meta == null), isTrue);
    });
  });

  group('import', () {
    late TestEnv env;
    setUp(() => env = TestEnv());
    tearDown(() async => env.dispose());

    test('a new session is stored with its file and its metadata', () async {
      final seen = <(String?, String)>[];
      final bridge = FakeRustBridge(
        onImport: (bytes, meta, id) async {
          seen.add((meta, id));
          return importedSession('s1', referenceUuid: 'ref-1');
        },
      );
      final results = await transferOf(
        env,
        bridge,
      ).importFiles([file('a.csv', 'csv'), file('a_meta.json', '{"m":1}')]);
      expect(results.single.status, ImportStatus.added);
      expect(results.single.sessionId, 's1');
      expect(seen.single, ('{"m":1}', 'new-id'));

      final row = (await env.db.sessionById('s1'))!;
      expect(row.name, 'Imported');
      expect(row.notes, 'note');
      expect(row.durationMs, 12500);
      expect(row.gapCount, 2);
      expect(row.referenceUuid, 'ref-1');
      expect(row.rawFile, 's1.zip');
      expect(row.importedAt, DateTime(2026, 12, 7, 9).millisecondsSinceEpoch);
      expect(row.approximateReplay, isFalse);
      expect(
        row.startedAt,
        DateTime.parse('2026-12-06T10:00:00+02:00').millisecondsSinceEpoch,
      );
      expect(await env.files.read('s1.zip'), [9, 9, 9]);
    });

    test('a file without metadata is approximate and dated now', () async {
      final bridge = FakeRustBridge(
        onImport: (_, _, id) async =>
            importedSession(id, approximate: true, startedAt: null, ext: 'csv'),
      );
      final r = (await transferOf(env, bridge).importFiles([file('a.csv')]))
          .single;
      expect(r.approximate, isTrue);
      final row = (await env.db.sessionById('new-id'))!;
      expect(row.approximateReplay, isTrue);
      expect(row.rawFile, 'new-id.csv');
      expect(row.startedAt, DateTime(2026, 12, 7, 9).millisecondsSinceEpoch);
    });

    test('importing the same session again changes nothing', () async {
      final bridge = FakeRustBridge(
        onImport: (_, _, _) async => importedSession('s1'),
      );
      final t = transferOf(env, bridge);
      await t.importFiles([file('a.zip')]);
      await env.db.setSessionName('s1', 'Edited');
      final again = (await t.importFiles([file('a.zip')])).single;
      expect(again.status, ImportStatus.alreadyHere);
      expect((await env.db.sessionById('s1'))!.name, 'Edited');
    });

    test(
      'a bad file reports its reason and line and the others still import',
      () async {
        var n = 0;
        final bridge = FakeRustBridge(
          onImport: (bytes, _, id) async {
            if (++n == 1) {
              throw const core.BridgeError.import_(
                message: 'bad cell',
                line: 7,
              );
            }
            return importedSession('ok');
          },
        );
        final results = await transferOf(
          env,
          bridge,
        ).importFiles([file('bad.zip'), file('good.zip')]);
        expect(results[0].status, ImportStatus.failed);
        expect(results[0].error, 'bad cell');
        expect(results[0].errorLine, 7);
        expect(results[1].status, ImportStatus.added);
        expect(
          env.log.entries.any((e) => e.message.contains('bad cell')),
          isTrue,
        );
      },
    );

    test('a metadata file without a CSV is reported', () async {
      final results = await transferOf(
        env,
        FakeRustBridge(onImport: (_, _, _) async => importedSession('x')),
      ).importFiles([file('a.zip'), file('orphan.json')]);
      expect(results.map((r) => r.status), [
        ImportStatus.added,
        ImportStatus.failed,
      ]);
      expect(results.last.fileName, 'orphan.json');
    });

    test('metadata that is not text fails that file only', () async {
      final bridge = FakeRustBridge(
        onImport: (_, _, _) async => importedSession('x'),
      );
      final results = await transferOf(env, bridge).importFiles([
        file('a.csv'),
        PickedFile('a_meta.json', Uint8List.fromList([0xff, 0xfe])),
      ]);
      expect(results.single.status, ImportStatus.failed);
    });
  });

  group('export', () {
    late TestEnv env;
    setUp(() => env = TestEnv());
    tearDown(() async => env.dispose());

    test('the export carries what the app knows about the session', () async {
      final a = FakeAnalysis(id: 's1');
      final transfer = transferOf(
        env,
        FakeRustBridge(onOpen: (_, _) async => a),
      );
      await env.addSession(
        's1',
        name: 'Morning',
        raw: Uint8List.fromList([1]),
        referenceUuid: 'ref',
      );
      final session = (await env.db.sessionById('s1'))!;
      final file = await transfer.buildExport(session, core.ExportFormat.zip);
      expect(file.fileName, 'shirotaru_x.zip');
      final meta = a.lastExport!.meta;
      expect(meta.sessionId, 's1');
      expect(meta.name, 'Morning');
      expect(meta.referenceUuid, 'ref');
      expect(
        meta.startedAt,
        '2026-12-06T10:00:00+02:00',
        reason: 'the file\'s own start time, with its offset',
      );
      expect(meta.appVersion, isNotEmpty);
      expect(a.disposed, isTrue, reason: 'the native data is freed');
    });

    test('a session whose file is gone cannot be exported', () async {
      await env.addSession('gone');
      final session = (await env.db.sessionById('gone'))!;
      expect(
        () => transferOf(
          env,
          FakeRustBridge(),
        ).buildExport(session, core.ExportFormat.zip),
        throwsA(isA<core.BridgeError>()),
      );
    });

    test('file names map to MIME types', () {
      expect(mimeTypeOf('a.zip'), 'application/zip');
      expect(mimeTypeOf('a_meta.json'), 'application/json');
      expect(mimeTypeOf('a.csv'), 'text/csv');
    });

    test('an ISO time carries the local offset', () {
      final text = isoWithOffset(DateTime(2026, 12, 6, 10));
      expect(text, matches(r'^2026-12-06T10:00:00[+-]\d\d:\d\d$'));
    });
  });
}
