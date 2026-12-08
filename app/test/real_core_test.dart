// The import → open → chart → export path against the real Rust library.
//
// Build it first with `cargo build -p shirotaru_bridge`; without the library
// the tests are skipped, so a Dart-only checkout still passes.
import 'dart:convert';
import 'dart:io';
import 'dart:math' as math;

import 'package:drift/drift.dart' show driftRuntimeOptions;
import 'package:flutter_rust_bridge/flutter_rust_bridge_for_generated.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:shirotaru_app/core/bridge/rust_bridge.dart';
import 'package:shirotaru_app/core/files/file_service.dart';
import 'package:shirotaru_app/features/analysis/analysis_providers.dart';
import 'package:shirotaru_app/features/charts/chart_data.dart';
import 'package:shirotaru_app/features/charts/chart_spec.dart';
import 'package:shirotaru_app/features/sessions/session_transfer.dart';
import 'package:shirotaru_bridge/shirotaru_bridge.dart' as core;

import 'support/harness.dart';

String? _library() {
  final name = Platform.isWindows
      ? 'shirotaru_bridge.dll'
      : Platform.isMacOS
      ? 'libshirotaru_bridge.dylib'
      : 'libshirotaru_bridge.so';
  for (final profile in ['debug', 'release']) {
    final f = File('../target/$profile/$name');
    if (f.existsSync()) return f.absolute.path;
  }
  return null;
}

/// 12 s of a stick swinging about its Y axis, schema v2 without magnetometer
/// values, with a session-zero marker and a 1 s hole in the red end's data.
Uint8List swingCsv() {
  const header =
      't_us,end,ax_raw,ay_raw,az_raw,gx_raw,gy_raw,gz_raw,ax_mps2,ay_mps2,'
      'az_mps2,gx_radps,gy_radps,gz_radps,mx_raw,my_raw,mz_raw,mx_ut,my_ut,'
      'mz_ut,event';
  final rows = <String>[header, '0,,,,,,,,,,,,,,,,,,,,session_zero'];
  const g = 9.80665;
  var gap = 0; // 0 not yet, 1 open, 2 done
  for (var i = 0; i < 1250; i++) {
    final t = i * 9615;
    final s = t * 1e-6;
    final phi = 0.5 * math.sin(2 * math.pi * s / 4);
    final rate = 0.5 * (2 * math.pi / 4) * math.cos(2 * math.pi * s / 4);
    final ax = -g * math.sin(phi);
    final az = g * math.cos(phi);
    // A declared gap: the app wrote gap markers around the missing data.
    if (gap == 0 && s >= 5) {
      rows.add('$t,,,,,,,,,,,,,,,,,,,,gap_start');
      gap = 1;
    } else if (gap == 1 && s >= 6) {
      rows.add('$t,,,,,,,,,,,,,,,,,,,,gap_end');
      gap = 2;
    }
    for (final end in ['red', 'blue']) {
      if (gap == 1) continue;
      rows.add('$t,$end,,,,,,,$ax,0,$az,0,$rate,0,,,,,,,');
    }
  }
  return Uint8List.fromList(utf8.encode('${rows.join('\n')}\n'));
}

void main() {
  final library = _library();
  final skip = library == null
      ? 'build the Rust crate first: cargo build -p shirotaru_bridge'
      : null;

  setUpAll(() async {
    // Two stores stand for two devices in the round-trip tests.
    driftRuntimeOptions.dontWarnAboutMultipleDatabases = true;
    if (library != null) {
      await core.RustLib.init(externalLibrary: ExternalLibrary.open(library));
    }
  });

  late TestEnv env;
  setUp(() => env = TestEnv());
  tearDown(() async => env.dispose());

  SessionTransfer transferOf(
    TestEnv e, {
    String id = 'bbbbbbbb-0000-4000-8000-000000000001',
  }) => SessionTransfer(
    bridge: FrbRustBridge(core.coreVersions()),
    db: e.db,
    files: e.files,
    log: e.log,
    clock: () => DateTime(2026, 12, 7, 9),
    newId: () => id,
  );

  test('a CSV without metadata imports, opens, charts and exports', () async {
    final transfer = transferOf(env);
    final results = await transfer.importFiles([
      PickedFile('swing.csv', swingCsv()),
    ]);
    expect(
      results.single.status,
      ImportStatus.added,
      reason: '${results.single.error}',
    );
    expect(results.single.approximate, isTrue);
    final id = results.single.sessionId!;
    expect(id, 'bbbbbbbb-0000-4000-8000-000000000001');
    final row = (await env.db.sessionById(id))!;
    expect(row.approximateReplay, isTrue);
    expect(row.durationMs, closeTo(12000, 100));
    expect(row.gapCount, 1);
    expect(row.rawFile, '$id.csv');

    // Open it as the replay and the charts do.
    final raw = (await env.files.read(row.rawFile))!;
    final analysis = await FrbRustBridge(core.coreVersions())
        .openSession(sessionId: id, bytes: raw);
    final session = OpenedSession(id: id, analysis: analysis);
    expect(session.hasData, isTrue);
    expect(session.startS, lessThanOrEqualTo(0.5));
    expect(session.endS, closeTo(12, 0.5));
    expect(session.summary.approximate, isTrue);
    expect(session.summary.events.any((e) => e.kind == 'session_zero'), isTrue);

    // The pose follows the swing: the stick rises and falls.
    var lo = 1e9;
    var hi = -1e9;
    for (var t = 1.0; t < 11; t += 0.25) {
      final p = analysis.poseAt(t);
      if (!p.available) continue;
      lo = math.min(lo, p.pose!.elevationDeg);
      hi = math.max(hi, p.pose!.elevationDeg);
      expect(p.redTip.length, 3);
    }
    expect(hi - lo, greaterThan(20), reason: 'a ±0.5 rad swing is ±28°');

    // Every kind of series the picker offers can be read.
    final picks = [
      for (final q in quantityCatalog)
        for (final end in q.ends)
          for (final axis in q.axes.isEmpty ? [''] : q.axes)
            SeriesPick(end, q.id, axis),
    ];
    // Raw counts and magnetometer values are empty in this file; the core
    // still answers, with no points.
    for (final frame in core.FrameDto.values) {
      final data = analysis.series(
        keys: [for (final p in picks) p.key],
        frame: frame,
        fromS: session.startS,
        toS: session.endS,
        maxPoints: 200,
      );
      expect(data.length, picks.length);
      for (final d in data) {
        expect(d.v.every((v) => v.isFinite), isTrue, reason: d.key);
        expect(d.t.length, lessThanOrEqualTo(200), reason: d.key);
      }
    }

    // buildChartData over the real core: a two-unit chart with an offset
    // overlay of the same session.
    final spec = ChartSpec(
      sessionIds: [id],
      tips: TipsMode.separate,
      picks: const [
        SeriesPick('red', 'gyro_si', 'y'),
        SeriesPick('stick', 'orientation', 'pitch'),
      ],
    );
    final chart = buildChartData(
      spec: spec,
      sessions: [session],
      fromS: session.startS,
      toS: session.endS,
      maxPoints: 300,
    );
    expect(chart.error, isNull);
    expect(chart.units, ['rad/s', 'deg']);
    final red = chart.traces.first;
    expect(red.length, greaterThan(50));
    expect(red.gaps, isNotEmpty, reason: 'the hole in the red data is a gap');
    expect(red.gaps.first, closeTo(5, 0.1));

    // Export and bring the result into a second, empty store.
    final exported = await transfer.buildExport(row, core.ExportFormat.zip);
    expect(
      exported.fileName,
      matches(r'^shirotaru_\d{8}T\d{6}[+-]\d{4}\.zip$'),
    );
    final other = TestEnv();
    addTearDown(other.dispose);
    final back = await transferOf(
      other,
      id: 'unused',
    ).importFiles([PickedFile(exported.fileName, exported.bytes)]);
    expect(
      back.single.status,
      ImportStatus.added,
      reason: '${back.single.error}',
    );
    expect(
      back.single.sessionId,
      id,
      reason: 'the metadata keeps the identity',
    );
    expect(back.single.approximate, isFalse);
    final copy = (await other.db.sessionById(id))!;
    expect(copy.rawFile, '$id.zip');
    expect(copy.durationMs, closeTo(row.durationMs, 100));
    session.analysis.dispose();
  }, skip: skip);

  test('a CSV with a broken row names the line', () async {
    final text = utf8.decode(swingCsv()).trimRight();
    final broken = '$text\n12,red,x\n';
    final r = (await transferOf(env).importFiles([
      PickedFile('broken.csv', Uint8List.fromList(utf8.encode(broken))),
    ])).single;
    expect(r.status, ImportStatus.failed);
    expect(r.errorLine, greaterThan(1));
    expect(await env.db.sessionCount(), 0);
  }, skip: skip);

  test('an exported CSV and its metadata file import as one session', () async {
    final transfer = transferOf(env);
    final first = (await transfer.importFiles([
      PickedFile('swing.csv', swingCsv()),
    ])).single;
    final row = (await env.db.sessionById(first.sessionId!))!;
    await env.db.setSessionName(row.id, 'Named');
    final csv = await transfer.buildExport(
      (await env.db.sessionById(row.id))!,
      core.ExportFormat.csv,
    );
    expect(csv.metaBytes, isNotNull);
    final other = TestEnv();
    addTearDown(other.dispose);
    final r = (await transferOf(other, id: 'x').importFiles([
      PickedFile(csv.fileName, csv.bytes),
      PickedFile(csv.metaFileName!, csv.metaBytes!),
    ])).single;
    expect(r.status, ImportStatus.added);
    expect(r.approximate, isFalse);
    expect((await other.db.sessionById(r.sessionId!))!.name, 'Named');
    expect(
      (await other.db.sessionById(r.sessionId!))!.rawFile,
      endsWith('.zip'),
    );
  }, skip: skip);
}
