// End-to-end test of the generated bindings against the real Rust library.
//
// Build it first with `cargo build -p shirotaru_bridge` from the repository
// root; without the library the tests are skipped, so a Dart-only checkout
// still passes.
import 'dart:convert';
import 'dart:io';

import 'package:flutter_rust_bridge/flutter_rust_bridge_for_generated.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:shirotaru_bridge/shirotaru_bridge.dart';

String? _libraryPath() {
  final name = Platform.isWindows
      ? 'shirotaru_bridge.dll'
      : Platform.isMacOS
      ? 'libshirotaru_bridge.dylib'
      : 'libshirotaru_bridge.so';
  for (final profile in ['debug', 'release']) {
    final f = File('../../target/$profile/$name');
    if (f.existsSync()) return f.absolute.path;
  }
  return null;
}

/// A schema-v2 CSV of a still stick: gravity on +Z, no rotation, 3 seconds.
Uint8List stillCsv() {
  const header =
      't_us,end,ax_raw,ay_raw,az_raw,gx_raw,gy_raw,gz_raw,ax_mps2,ay_mps2,'
      'az_mps2,gx_radps,gy_radps,gz_radps,mx_raw,my_raw,mz_raw,mx_ut,my_ut,'
      'mz_ut,event';
  final rows = <String>[header];
  for (var i = 0; i < 300; i++) {
    final t = i * 9615;
    for (final end in ['red', 'blue']) {
      rows.add('$t,$end,,,,,,,0,0,9.80665,0,0,0,,,,,,,');
    }
  }
  rows.add('0,,,,,,,,,,,,,,,,,,,,session_zero');
  return Uint8List.fromList(utf8.encode('${rows.join('\n')}\n'));
}

void main() {
  final library = _libraryPath();
  final skip = library == null
      ? 'build the Rust crate first: cargo build -p shirotaru_bridge'
      : null;

  setUpAll(() async {
    if (library != null) {
      await RustLib.init(externalLibrary: ExternalLibrary.open(library));
    }
  });

  test('the core reports its versions', () {
    final v = coreVersions();
    expect(v.core, isNotEmpty);
    expect((v.protoMajor, v.protoMinor), (1, 0));
    expect(marginDegrees(marginPct: 50), 22.5);
    expect(accuracyPercent(marginPct: 20), 80);
    expect(
      exportFileStem(startedAt: '2026-12-01T15:47:14+02:00'),
      'shirotaru_20261201T154714+0200',
    );
  }, skip: skip);

  group('live session', () {
    test('frames are checked and counted, never thrown', () {
      final h = LiveSessionHandle(
        mode: const LiveMode.free(),
        longPressMs: 600,
      );
      final r = h.pushFrame(rawBytes: [1, 2, 3]);
      expect(r.frame, FrameStatus.bad);
      expect(r.pose, isNull);
      expect(r.events, isEmpty);
      expect(r.tracking, const TrackingState.noPose());
      expect(h.buildAck(nonce: 1), isNull);
      expect(h.deviceInfo(), isNull);
      expect(h.isRecording(), isFalse);
    }, skip: skip);

    test('typed errors cross the bridge as exceptions', () {
      final h = LiveSessionHandle(
        mode: const LiveMode.free(),
        longPressMs: 600,
      );
      expect(
        h.markSessionZero,
        throwsA(isA<BridgeError>().having((e) => e, 'is noPose', const BridgeError.noPose())),
      );
      expect(
        () => h.takeRecordedBytes(),
        throwsA(const BridgeError.notRecording()),
      );
      expect(
        () => LiveSessionHandle(
          calibrationJson: 'not json',
          mode: const LiveMode.free(),
          longPressMs: 600,
        ),
        throwsA(isA<BridgeError>()),
      );
    }, skip: skip);

    test('a recording starts with the .sbo header and can be closed', () {
      final h = LiveSessionHandle(
        mode: LiveMode.drill(
          const DrillConfig(
            elevationDeg: 0,
            azimuthDeg: 0,
            marginPct: 50,
            minIntervalMs: 250,
          ),
        ),
        longPressMs: 600,
      );
      final head = h.beginRecording(
        sessionId: 'aaaaaaaa-bbbb-4ccc-8ddd-eeeeeeeeeeee',
        startedAt: '2026-12-06T10:00:00+02:00',
        appVersion: '0.1.0',
      );
      expect(utf8.decode(head.sublist(0, 4)), 'SBO1');
      expect(h.isRecording(), isTrue);
      expect(h.takeRecordedBytes(), isEmpty);
      expect(h.endRecording(), isEmpty);
      expect(h.isRecording(), isFalse);
      expect(h.calibrationJson(), contains('floor_zero'));
    }, skip: skip);

    test('the sweep and the floor-zero checks answer before any data', () {
      final h = LiveSessionHandle(
        mode: const LiveMode.free(),
        longPressMs: 600,
      );
      final fz = h.checkFloorZero(pointingConfirmed: true);
      expect(fz.passed, isFalse);
      expect(fz.outcomes, hasLength(5));
      expect(fz.outcomes.first.check, FloorZeroCheckKind.level);
      expect(fz.outcomes.first.status, CheckStatus.fail);
      h.startMagSweep();
      final p = h.magSweepProgress();
      expect(p.requiredBins, 20);
      expect(p.red.samples, 0);
      expect(p.red.visitedDirs, isEmpty);
      final fit = h.fitMagCalibration();
      expect(fit.red.error, isNotNull);
      expect(fit.red.calibrationJson, isNull);
      expect(
        () => h.setFloorZero(bodyToRoom: [1], gyroOffsets: []),
        throwsA(isA<BridgeError>()),
      );
    }, skip: skip);
  });

  group('analysed session', () {
    test('a CSV imports, opens, charts, replays and exports', () async {
      final csv = stillCsv();
      final imported = await importSession(bytes: csv, newUuid: 'new-id');
      expect(imported.sessionId, 'new-id');
      expect(imported.approximate, isTrue);
      expect(imported.canonicalExtension, 'csv');
      expect(imported.durationS, greaterThan(2.5));

      final session = await openSession(sessionId: 'new-id', bytes: csv);
      final summary = session.summary();
      expect(summary.approximate, isTrue);
      expect(summary.imuSamplesRed, 300);
      expect(summary.imuSamplesBlue, 300);
      expect(summary.hasMag, isFalse);
      expect(summary.fusedSamples, greaterThan(250));
      expect(summary.events.single.kind, 'session_zero');

      final series = session.querySeriesWindow(
        keys: ['red.accel_si.z', 'stick.orientation.pitch', 'stick.accuracy'],
        frame: FrameDto.room,
        fromS: 0,
        toS: 10,
        maxPoints: 50,
      );
      expect(series, hasLength(3));
      expect(series[0].unit, 'm/s2');
      expect(series[0].t.length, lessThanOrEqualTo(50));
      expect(series[0].v.every((v) => (v - 9.80665).abs() < 1e-9), isTrue);
      expect(series[1].v.every((v) => v.abs() < 0.5), isTrue);
      expect(series[2].v.last, greaterThan(95));
      expect(series[0].t, isA<Float64List>());

      final pose = session.queryPoseAt(tS: 1);
      expect(pose.available, isTrue);
      expect(pose.pose!.quatWxyz, hasLength(4));
      expect(pose.redTip[0], closeTo(0.91, 0.02));
      expect(pose.planeErrors!.onTarget, isTrue);
      expect(session.queryPoseAt(tS: 99).available, isFalse);

      final trail = session.queryTrail(maxPoints: 10);
      expect(trail.red.length, trail.tS.length * 3);

      expect(
        () => session.querySeriesWindow(
          keys: ['red.nothing.x'],
          frame: FrameDto.body,
          fromS: 0,
          toS: 1,
          maxPoints: 10,
        ),
        throwsA(isA<BridgeError>()),
      );

      final zip = session.exportSession(
        format: ExportFormat.zip,
        meta: const ExportMeta(
          sessionId: 'new-id',
          name: 'Still',
          notes: '',
          startedAt: '2026-12-06T10:00:00+02:00',
          appVersion: '0.1.0',
          referencePausesUs: [],
        ),
      );
      expect(zip.fileName, 'shirotaru_20261206T100000+0200.zip');
      final again = await importSession(bytes: zip.bytes, newUuid: 'other');
      expect(again.sessionId, 'new-id');
      expect(again.name, 'Still');
      expect(again.approximate, isFalse);
    }, skip: skip);

    test('a malformed file fails with a line number', () async {
      final bad = Uint8List.fromList(
        utf8.encode('${utf8.decode(stillCsv()).split('\n').first}\n1,red,x\n'),
      );
      await expectLater(
        importSession(bytes: bad, newUuid: 'u'),
        throwsA(
          isA<BridgeError>().having(
            (e) => e.toString(),
            'text',
            contains('line'),
          ),
        ),
      );
      await expectLater(
        scanSbo(bytes: Uint8List(3)),
        throwsA(isA<BridgeError>()),
      );
    }, skip: skip);
  });
}
