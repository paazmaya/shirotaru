import 'dart:math' as math;
import 'dart:typed_data';

import 'package:shirotaru_app/core/bridge/rust_bridge.dart';
import 'package:shirotaru_bridge/shirotaru_bridge.dart' as core;

/// A fused session made of formulas, so screens can be tested without the
/// native library. The stick swings up and down once a second.
class FakeAnalysis implements SessionAnalysis {
  /// Creates a session from [startS] to [endS] with optional gaps (flat pairs).
  FakeAnalysis({
    this.startS = -1,
    this.endS = 9,
    this.gaps = const [],
    this.approximate = false,
    this.id = 'fake',
  });

  /// First sample time.
  final double startS;

  /// Last sample time.
  final double endS;

  /// Gap intervals as flat `start, end` pairs.
  final List<double> gaps;

  /// Report the replay as approximate.
  final bool approximate;

  /// Session id in the summary.
  final String id;

  /// Series windows asked for, newest last.
  final List<({List<String> keys, double from, double to, int max})> queries =
      [];

  /// Whether [dispose] was called.
  bool disposed = false;

  /// Targets set through [setTarget].
  core.DrillConfig? target;

  double _angle(double t) => 0.5 * math.sin(2 * math.pi * t);

  @override
  core.SessionSummary summary() => core.SessionSummary(
    sessionId: id,
    startedAt: '2026-12-06T10:00:00+02:00',
    durationS: endS - startS,
    imuSamplesRed: 100,
    imuSamplesBlue: 100,
    magSamplesRed: 50,
    magSamplesBlue: 50,
    hasMag: true,
    schemaV1: false,
    approximate: approximate,
    gaps: Float64List.fromList(gaps),
    headingDegraded: Float64List(0),
    referencePauses: Float64List(0),
    events: const [core.EventMark(kind: 'session_zero', tS: 0)],
    firmwareVersion: '0.3.1',
    topology: 'single',
    calibrationJson: '{}',
    interrupted: false,
    badFrames: 0,
    magDisturbances: 0,
    fusedSamples: 1000,
  );

  bool _inGap(double t) {
    for (var i = 0; i + 1 < gaps.length; i += 2) {
      if (t >= gaps[i] && t <= gaps[i + 1]) return true;
    }
    return false;
  }

  @override
  core.PoseSnapshot poseAt(double tS) {
    if (_inGap(tS) || tS < startS || tS > endS) {
      return core.PoseSnapshot(
        tS: tS,
        available: false,
        redTip: Float64List(3),
        blueTip: Float64List(3),
        inGap: _inGap(tS),
      );
    }
    final a = _angle(tS);
    final red = [0.91 * math.cos(a), 0.0, 0.91 * math.sin(a)];
    return core.PoseSnapshot(
      tS: tS,
      available: true,
      pose: core.PoseDto(
        tS: tS,
        quatWxyz: Float64List.fromList([1, 0, 0, 0]),
        elevationDeg: a * 180 / math.pi,
        azimuthDeg: 0,
        rollDeg: 0,
        yawSigmaDeg: 1,
        heading: core.HeadingSourceDto.magnetic,
        ends: core.EndsUsedDto.both,
      ),
      redTip: Float64List.fromList(red),
      blueTip: Float64List.fromList([for (final v in red) -v]),
      planeErrors: core.PlaneErrorsDto(
        xyDeg: 1,
        xzDeg: a.abs() * 180 / math.pi,
        yzDeg: 0,
        worstUsedDeg: a.abs() * 180 / math.pi,
        onTarget: false,
      ),
      magTrust: 0.9,
      inGap: false,
    );
  }

  @override
  core.TrailData trail(int maxPoints) {
    final n = math.min(maxPoints, 200);
    final ts = <double>[];
    final red = <double>[];
    for (var i = 0; i < n; i++) {
      final t = startS + (endS - startS) * i / (n - 1);
      final a = _angle(t);
      ts.add(t);
      red.addAll([0.91 * math.cos(a), 0, 0.91 * math.sin(a)]);
    }
    return core.TrailData(
      tS: Float64List.fromList(ts),
      red: Float64List.fromList(red),
      blue: Float64List.fromList([for (final v in red) -v]),
    );
  }

  /// The value of any series key at time [t]: a sine whose phase depends on
  /// the key, so different keys look different.
  double value(String key, double t) {
    final phase = key.codeUnits.fold<int>(0, (a, b) => a + b) % 7;
    return 10 * math.sin(2 * math.pi * t / 4 + phase) + phase;
  }

  @override
  List<core.ChartSeriesData> series({
    required List<String> keys,
    required core.FrameDto frame,
    required double fromS,
    required double toS,
    required int maxPoints,
  }) {
    queries.add((keys: keys, from: fromS, to: toS, max: maxPoints));
    return [
      for (final key in keys)
        () {
          if (key.contains('nonsense')) {
            throw core.BridgeError.unknownSeries(key);
          }
          final from = math.max(fromS, startS);
          final to = math.min(toS, endS);
          final n = math.max(2, math.min(maxPoints, 400));
          final t = <double>[
            for (var i = 0; i < n; i++) from + (to - from) * i / (n - 1),
          ];
          final unit = _unitOf(key);
          return core.ChartSeriesData(
            key: key,
            unit: unit,
            t: Float64List.fromList(t),
            v: Float64List.fromList([for (final x in t) value(key, x)]),
            gaps: Float64List.fromList([
              for (var i = 0; i + 1 < gaps.length; i += 2)
                if (gaps[i + 1] >= from && gaps[i] <= to) ...[
                  math.max(gaps[i], from),
                  math.min(gaps[i + 1], to),
                ],
            ]),
            clipped: Float64List(0),
          );
        }(),
    ];
  }

  static String _unitOf(String key) {
    final q = key.split('.')[1];
    return switch (q) {
      'accel_raw' || 'gyro_raw' || 'mag_raw' => 'counts',
      'accel_si' || 'lin_accel' => 'm/s2',
      'gyro_si' || 'tip_disagreement' => 'rad/s',
      'mag_si' || 'mag_disagreement' => 'uT',
      'ang_accel' => 'rad/s2',
      'tip_speed' => 'm/s',
      'mag_trust' => '1',
      'accuracy' => '%',
      _ => 'deg',
    };
  }

  @override
  void setTarget(core.DrillConfig target) => this.target = target;

  /// The last export asked for.
  ({core.ExportFormat format, core.ExportMeta meta})? lastExport;

  @override
  core.ExportedFile export(core.ExportFormat format, core.ExportMeta meta) {
    lastExport = (format: format, meta: meta);
    final zip = format == core.ExportFormat.zip;
    return core.ExportedFile(
      fileName: zip ? 'shirotaru_x.zip' : 'shirotaru_x.csv',
      bytes: Uint8List.fromList([1, 2, 3]),
      metaFileName: zip ? null : 'shirotaru_x_meta.json',
      metaBytes: zip ? null : Uint8List.fromList([123, 125]),
    );
  }

  @override
  void dispose() => disposed = true;
}
