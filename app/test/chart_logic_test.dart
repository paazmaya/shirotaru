import 'dart:typed_data';
import 'dart:ui' show Offset, Size;

import 'package:flutter_test/flutter_test.dart';
import 'package:shirotaru_app/core/units.dart';
import 'package:shirotaru_bridge/shirotaru_bridge.dart' as core;
import 'package:shirotaru_app/features/analysis/analysis_providers.dart';
import 'package:shirotaru_app/features/charts/chart_data.dart';
import 'package:shirotaru_app/features/charts/chart_panel.dart'
    show niceInterval;
import 'package:shirotaru_app/features/charts/chart_spec.dart';
import 'package:shirotaru_app/features/replay/camera.dart';

import 'support/fake_analysis.dart';

class _Refusing extends FakeAnalysis {
  @override
  List<core.ChartSeriesData> series({
    required List<String> keys,
    required core.FrameDto frame,
    required double fromS,
    required double toS,
    required int maxPoints,
  }) => throw core.BridgeError.unknownSeries(keys.first);
}

OpenedSession opened(String id, FakeAnalysis a) =>
    OpenedSession(id: id, analysis: a);

void main() {
  group('series picks', () {
    test('keys round-trip and invalid ones are refused', () {
      final p = SeriesPick.parse('red.accel_si.x')!;
      expect((p.end, p.quantity, p.axis), ('red', 'accel_si', 'x'));
      expect(p.key, 'red.accel_si.x');
      expect(SeriesPick.parse('stick.accuracy')!.key, 'stick.accuracy');
      for (final bad in [
        '',
        'red',
        'red.accel_si',
        'red.lin_accel.x',
        'stick.accuracy.x',
        'stick.plane_err.x',
        'green.accel_si.x',
        'a.b.c.d',
        'stick.tip_speed.x',
      ]) {
        expect(SeriesPick.parse(bad), isNull, reason: bad);
      }
    });

    test('every catalogue entry names keys the core accepts', () {
      // The Rust tests list the same keys; a typo here would fail the chart.
      for (final q in quantityCatalog) {
        for (final end in q.ends) {
          for (final axis in q.axes.isEmpty ? [''] : q.axes) {
            expect(
              SeriesPick(end, q.id, axis).isValid,
              isTrue,
              reason: '$end ${q.id} $axis',
            );
          }
        }
      }
    });
  });

  group('tips modes', () {
    const red = SeriesPick('red', 'accel_si', 'x');
    const blue = SeriesPick('blue', 'accel_si', 'x');
    const raw = SeriesPick('red', 'accel_raw', 'x');
    const plane = SeriesPick('stick', 'plane_err', 'xy');

    List<String> keys(TipsMode m, List<SeriesPick> picks) =>
        ChartSpec(picks: picks, tips: m).effective.map((p) => p.key).toList();

    test('Separate draws the tips as picked', () {
      expect(keys(TipsMode.separate, [red, blue, raw, plane]), [
        'red.accel_si.x',
        'blue.accel_si.x',
        'red.accel_raw.x',
        'stick.plane_err.xy',
      ]);
    });

    test('Combined replaces both tips by one stick series and hides raw', () {
      expect(keys(TipsMode.combined, [red, blue, raw, plane]), [
        'stick.accel_si.x',
        'stick.plane_err.xy',
      ]);
      expect(const ChartSpec(picks: [raw]).hiddenRaw.map((p) => p.key), [
        'red.accel_raw.x',
      ]);
      expect(
        const ChartSpec(picks: [raw], tips: TipsMode.separate).hiddenRaw,
        isEmpty,
      );
    });

    test('Both draws the combined series and the tips', () {
      expect(keys(TipsMode.both, [red]), [
        'stick.accel_si.x',
        'red.accel_si.x',
      ]);
    });
  });

  group('limits', () {
    test('a third unit is refused', () {
      const spec = ChartSpec(
        tips: TipsMode.separate,
        sessionIds: ['a'],
        picks: [
          SeriesPick('red', 'accel_si', 'x'),
          SeriesPick('red', 'gyro_si', 'x'),
        ],
      );
      expect(spec.units, ['m/s2', 'rad/s']);
      expect(
        spec.refusal(const SeriesPick('red', 'mag_si', 'x')),
        PickRefusal.tooManyUnits,
      );
      expect(spec.refusal(const SeriesPick('red', 'accel_si', 'y')), isNull);
    });

    test('raw counts and SI of one quantity are different units', () {
      const spec = ChartSpec(
        tips: TipsMode.separate,
        picks: [
          SeriesPick('red', 'accel_si', 'x'),
          SeriesPick('red', 'accel_raw', 'x'),
        ],
      );
      expect(spec.units.length, 2);
    });

    test('traces count every overlaid session separately', () {
      const spec = ChartSpec(
        tips: TipsMode.separate,
        sessionIds: ['a', 'b', 'c'],
        picks: [
          SeriesPick('red', 'accel_si', 'x'),
          SeriesPick('red', 'accel_si', 'y'),
        ],
      );
      expect(spec.traceCount, 6);
      expect(
        spec.refusal(const SeriesPick('red', 'accel_si', 'z')),
        PickRefusal.tooManyTraces,
        reason: 'three sessions of three series would be nine',
      );
    });

    test('the ninth trace is refused', () {
      final spec = ChartSpec(
        tips: TipsMode.separate,
        sessionIds: const ['a', 'b'],
        picks: [
          for (final a in ['x', 'y', 'z']) SeriesPick('red', 'accel_si', a),
          const SeriesPick('blue', 'accel_si', 'x'),
        ],
      );
      expect(spec.traceCount, 8);
      expect(
        spec.refusal(const SeriesPick('blue', 'accel_si', 'y')),
        PickRefusal.tooManyTraces,
      );
      expect(spec.withinLimits, isTrue);
    });
  });

  group('URL and preset', () {
    test('parameters round-trip', () {
      final spec = ChartSpec(
        sessionIds: const ['a', 'b'],
        picks: const [SeriesPick('stick', 'gyro_si', 'mag')],
        x: 'stick.accuracy',
        tips: TipsMode.both,
        frame: ChartFrame.body,
        offsets: const {'b': 1.5},
      );
      final back = ChartSpec.fromParams(spec.toParams());
      expect(back, spec);
      expect(back.isScatter, isTrue);
    });

    test('junk parameters fall back to defaults', () {
      final spec = ChartSpec.fromParams({
        's': 'a,b,c,d,e,f',
        'y': 'nonsense,stick.accuracy',
        'x': 'bad',
        'tips': 'weird',
        'off': 'a:oops,b:2',
      });
      expect(spec.sessionIds.length, maxSessions);
      expect(spec.picks.map((p) => p.key), ['stick.accuracy']);
      expect(spec.x, 'time');
      expect(spec.tips, TipsMode.combined);
      expect(spec.offsets, {'b': 2.0});
    });

    test('the defaults of Settings apply when the URL is silent', () {
      final spec = ChartSpec.fromParams(
        const {},
        tips: TipsMode.separate,
        frame: ChartFrame.body,
      );
      expect((spec.tips, spec.frame), (TipsMode.separate, ChartFrame.body));
    });

    test('a preset keeps series and modes but takes sessions from outside', () {
      final saved = ChartSpec(
        sessionIds: const ['a'],
        picks: const [SeriesPick('red', 'gyro_si', 'x')],
        tips: TipsMode.separate,
        frame: ChartFrame.body,
      ).toJson();
      final spec = ChartSpec.fromJson(saved, sessionIds: const ['q', 'r']);
      expect(spec.sessionIds, ['q', 'r']);
      expect(spec.picks.single.key, 'red.gyro_si.x');
      expect((spec.tips, spec.frame), (TipsMode.separate, ChartFrame.body));
    });
  });

  group('chart data', () {
    test('interpolation clamps and blends', () {
      final t = Float64List.fromList([0, 1, 3]);
      final v = Float64List.fromList([0, 10, 30]);
      expect(interpolate(t, v, -5), 0);
      expect(interpolate(t, v, 0.5), 5);
      expect(interpolate(t, v, 2), 20);
      expect(interpolate(t, v, 9), 30);
      expect(interpolate(Float64List(0), Float64List(0), 1).isNaN, isTrue);
    });

    test('offsets move a session along the time axis', () {
      final a = FakeAnalysis(startS: 0, endS: 10);
      final b = FakeAnalysis(startS: 0, endS: 10, id: 'b');
      const pick = SeriesPick('stick', 'gyro_si', 'mag');
      final spec = const ChartSpec(
        sessionIds: ['a', 'b'],
        picks: [pick],
        offsets: {'b': 2},
      );
      final data = buildChartData(
        spec: spec,
        sessions: [opened('a', a), opened('b', b)],
        fromS: 0,
        toS: 12,
        maxPoints: 50,
      );
      expect(data.traces.length, 2);
      expect(data.traces[0].x.first, closeTo(0, 1e-9));
      expect(data.traces[1].x.first, closeTo(2, 1e-9));
      // The window asked of the shifted session is shifted back.
      expect(b.queries.single.from, closeTo(-2, 1e-9));
      expect(b.queries.single.to, closeTo(10, 1e-9));
      expect(
        fullSpan(spec, [opened('a', a), opened('b', b)]).to,
        closeTo(12, 1e-9),
      );
    });

    test('combined and tip series are queried once each', () {
      final a = FakeAnalysis();
      final spec = const ChartSpec(
        sessionIds: ['a'],
        picks: [SeriesPick('red', 'gyro_si', 'x')],
        tips: TipsMode.both,
      );
      final data = buildChartData(
        spec: spec,
        sessions: [opened('a', a)],
        fromS: 0,
        toS: 5,
        maxPoints: 40,
      );
      expect(data.traces.map((t) => t.pick.key), [
        'stick.gyro_si.x',
        'red.gyro_si.x',
      ]);
      expect(a.queries.single.keys, ['stick.gyro_si.x', 'red.gyro_si.x']);
      expect(data.units, ['rad/s']);
      expect(data.traces.every((t) => t.axis == 0), isTrue);
    });

    test('two units go to two axes', () {
      final a = FakeAnalysis();
      final data = buildChartData(
        spec: const ChartSpec(
          sessionIds: ['a'],
          tips: TipsMode.separate,
          picks: [
            SeriesPick('red', 'gyro_si', 'x'),
            SeriesPick('stick', 'accuracy'),
          ],
        ),
        sessions: [opened('a', a)],
        fromS: 0,
        toS: 5,
        maxPoints: 40,
      );
      expect(data.units, ['rad/s', '%']);
      expect(data.traces.map((t) => t.axis), [0, 1]);
    });

    test('a scatter reads the X series at the Y samples', () {
      final a = FakeAnalysis();
      final data = buildChartData(
        spec: const ChartSpec(
          sessionIds: ['a'],
          tips: TipsMode.separate,
          x: 'stick.accuracy',
          picks: [SeriesPick('stick', 'yaw_sigma')],
        ),
        sessions: [opened('a', a)],
        fromS: 0,
        toS: 5,
        maxPoints: 40,
      );
      final t = data.traces.single;
      expect(t.x.length, t.y.length);
      // x is accuracy at each time, so it differs from the time itself.
      expect(t.x.first, closeTo(a.value('stick.accuracy', 0), 0.5));
      expect(a.queries.single.keys, ['stick.yaw_sigma', 'stick.accuracy']);
    });

    test('a series the core refuses becomes an error, not a crash', () {
      final data = buildChartData(
        spec: const ChartSpec(
          sessionIds: ['a'],
          picks: [SeriesPick('stick', 'accuracy')],
        ),
        sessions: [opened('a', _Refusing())],
        fromS: 0,
        toS: 1,
        maxPoints: 10,
      );
      expect(data.traces, isEmpty);
      expect(data.error, contains('stick.accuracy'));
    });

    test('statistics and lookups ignore gaps', () {
      final trace = Trace(
        sessionIndex: 0,
        sessionId: 'a',
        pick: const SeriesPick('stick', 'accuracy'),
        x: Float64List.fromList([0, 1, 2, 3]),
        y: Float64List.fromList([10, 20, 30, 40]),
        gaps: const [1.2, 1.8],
        clipped: const [],
        axis: 0,
      );
      expect((trace.minY, trace.maxY, trace.meanY), (10, 40, 25));
      expect(trace.valueAt(0.5), 15);
      expect(trace.valueAt(1.5), isNull, reason: 'inside a gap');
      expect(trace.valueAt(9), isNull, reason: 'outside the data');
    });
  });

  group('axis ticks', () {
    test('steps are 1, 2 or 5 times a power of ten', () {
      expect(niceInterval(12, 6), 2);
      expect(niceInterval(10, 6), 2);
      expect(niceInterval(3, 6), 0.5);
      expect(niceInterval(60, 6), 10);
      expect(niceInterval(0.4, 6), 0.1);
      expect(niceInterval(600, 6), 100);
      expect(niceInterval(0, 6), 1);
      expect(niceInterval(double.nan, 6), 1);
    });
  });

  group('units', () {
    test('the chosen units convert and label', () {
      const si = Units();
      expect(si.format(1.5, 'rad/s', locale: 'en'), '85.9 °/s');
      expect(si.format(90, 'deg', locale: 'en'), '90.0°');
      const other = Units(
        angleRad: true,
        accelG: true,
        rateRad: true,
        fieldGauss: true,
      );
      expect(other.of('deg').label, 'rad');
      expect(other.of('m/s2').convert(9.80665), closeTo(1, 1e-12));
      expect(other.of('rad/s').label, 'rad/s');
      expect(other.of('uT').convert(50), closeTo(0.5, 1e-12));
      expect(si.format(1234.5, 'counts', locale: 'fi'), contains('1'));
    });
  });

  group('camera', () {
    const size = Size(400, 400);
    Offset at(OrbitCamera c, V3 p) => c.project(p, size)!.at;

    test('from the front the user\'s left is on the screen\'s right', () {
      final c = OrbitCamera.preset(CameraPreset.front);
      expect(at(c, const V3(0, 0.5, 0)).dx, greaterThan(200));
      expect(at(c, const V3(0, -0.5, 0)).dx, lessThan(200));
    });

    test('from behind the user\'s left is on the screen\'s left', () {
      final c = OrbitCamera.preset(CameraPreset.user);
      expect(at(c, const V3(0, 0.5, 0)).dx, lessThan(200));
    });

    test('up is up on every side view', () {
      for (final p in [
        CameraPreset.front,
        CameraPreset.user,
        CameraPreset.side,
      ]) {
        final c = OrbitCamera.preset(p);
        expect(at(c, const V3(0, 0, 0.5)).dy, lessThan(200), reason: '$p');
      }
    });

    test('from the top shomen is up the screen', () {
      final c = OrbitCamera.preset(CameraPreset.top);
      expect(at(c, const V3(0.5, 0, 0)).dy, lessThan(200));
      expect(at(c, const V3(-0.5, 0, 0)).dy, greaterThan(200));
    });

    test('points behind the camera are not drawn', () {
      final c = OrbitCamera.preset(CameraPreset.front);
      expect(c.project(const V3(10, 0, 0), size), isNull);
    });

    test('turning keeps the elevation inside the orbit', () {
      final c = const OrbitCamera(
        azimuthDeg: 0,
        elevationDeg: 0,
      ).turned(elevationDeg: 200);
      expect(c.elevationDeg, 89);
    });

    test('vector arithmetic', () {
      const a = V3(1, 0, 0);
      const b = V3(0, 1, 0);
      expect(a.cross(b).z, 1);
      expect((a + b).length, closeTo(1.4142, 1e-4));
      expect(const V3(0, 0, 0).unit.length, 0);
      expect((a - b).dot(a), 1);
    });
  });
}
