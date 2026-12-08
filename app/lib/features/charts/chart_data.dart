import 'dart:math' as math;
import 'dart:typed_data';

import 'package:shirotaru_bridge/shirotaru_bridge.dart' as core;

import '../analysis/analysis_providers.dart';
import 'chart_spec.dart';

/// One line on the chart: a series of one session.
class Trace {
  /// Creates a trace.
  const Trace({
    required this.sessionIndex,
    required this.sessionId,
    required this.pick,
    required this.x,
    required this.y,
    required this.gaps,
    required this.clipped,
    required this.axis,
  });

  /// Position of the session in the overlay, `0` for the first.
  final int sessionIndex;

  /// The session.
  final String sessionId;

  /// What is plotted.
  final SeriesPick pick;

  /// X values: seconds since session-zero plus the offset, or the X series'
  /// values for a scatter.
  final Float64List x;

  /// Y values in the core's unit.
  final Float64List y;

  /// Gap intervals as `start, end` pairs, aligned seconds.
  final List<double> gaps;

  /// Clipped intervals as pairs, aligned seconds.
  final List<double> clipped;

  /// `0` for the left Y axis, `1` for the right one.
  final int axis;

  /// The unit of [y].
  String get unit => pick.unit;

  /// Number of points.
  int get length => y.length;

  /// Smallest Y, or `null` when empty.
  double? get minY => y.isEmpty ? null : y.reduce(math.min);

  /// Largest Y, or `null` when empty.
  double? get maxY => y.isEmpty ? null : y.reduce(math.max);

  /// Mean Y, or `null` when empty.
  double? get meanY =>
      y.isEmpty ? null : y.fold<double>(0, (a, b) => a + b) / y.length;

  /// The Y value at [at] (X units), by linear interpolation; `null` outside
  /// the data or inside a gap.
  double? valueAt(double at) {
    if (x.isEmpty || at < x.first || at > x.last) return null;
    for (var i = 0; i + 1 < gaps.length; i += 2) {
      if (at >= gaps[i] && at <= gaps[i + 1]) return null;
    }
    return interpolate(x, y, at);
  }
}

/// Linear interpolation in a series sorted by [t]; clamps at the ends.
double interpolate(Float64List t, Float64List v, double at) {
  if (t.isEmpty) return double.nan;
  if (at <= t.first) return v.first;
  if (at >= t.last) return v.last;
  var lo = 0;
  var hi = t.length - 1;
  while (hi - lo > 1) {
    final mid = (lo + hi) >> 1;
    if (t[mid] <= at) {
      lo = mid;
    } else {
      hi = mid;
    }
  }
  final span = t[hi] - t[lo];
  if (span <= 0) return v[lo];
  return v[lo] + (v[hi] - v[lo]) * (at - t[lo]) / span;
}

/// Everything the panel draws for one viewport.
class ChartDataSet {
  /// Creates the set.
  const ChartDataSet({
    required this.traces,
    required this.fromS,
    required this.toS,
    required this.units,
    required this.error,
  });

  /// Nothing to draw.
  const ChartDataSet.empty({this.error})
    : traces = const [],
      fromS = 0,
      toS = 1,
      units = const [];

  /// The lines.
  final List<Trace> traces;

  /// Start of the viewport (time mode).
  final double fromS;

  /// End of the viewport.
  final double toS;

  /// The units in axis order: left first.
  final List<String> units;

  /// A series the core refused, for the message.
  final String? error;
}

/// Reads the series of [spec] from [sessions] for the window `[fromS, toS]`
/// (aligned seconds) with at most [maxPoints] points per trace.
ChartDataSet buildChartData({
  required ChartSpec spec,
  required List<OpenedSession> sessions,
  required double fromS,
  required double toS,
  required int maxPoints,
}) {
  final picks = spec.effective;
  if (picks.isEmpty || sessions.isEmpty) return const ChartDataSet.empty();
  final units = {for (final p in picks) p.unit}.toList();
  final traces = <Trace>[];
  final xPick = spec.isScatter ? SeriesPick.parse(spec.x) : null;
  for (var i = 0; i < sessions.length; i++) {
    final s = sessions[i];
    final offset = spec.offsets[s.id] ?? 0;
    try {
      final keys = [for (final p in picks) p.key, if (xPick != null) xPick.key];
      final window = s.analysis.series(
        keys: keys,
        frame: spec.frame == ChartFrame.body
            ? core.FrameDto.body
            : core.FrameDto.room,
        fromS: fromS - offset,
        toS: toS - offset,
        maxPoints: xPick == null ? maxPoints : maxPoints * 2,
      );
      final byKey = {for (final d in window) d.key: d};
      List<double> shifted(Float64List pairs) => [
        for (final v in pairs) v + offset,
      ];
      for (final p in picks) {
        final d = byKey[p.key]!;
        if (xPick == null) {
          traces.add(
            Trace(
              sessionIndex: i,
              sessionId: s.id,
              pick: p,
              x: Float64List.fromList([for (final t in d.t) t + offset]),
              y: d.v,
              gaps: shifted(d.gaps),
              clipped: shifted(d.clipped),
              axis: units.indexOf(p.unit),
            ),
          );
        } else {
          // A scatter plots Y against another series: read the X series at
          // the times of the Y samples.
          final xs = byKey[xPick.key]!;
          traces.add(
            Trace(
              sessionIndex: i,
              sessionId: s.id,
              pick: p,
              x: Float64List.fromList([
                for (final t in d.t) interpolate(xs.t, xs.v, t),
              ]),
              y: d.v,
              gaps: const [],
              clipped: const [],
              axis: units.indexOf(p.unit),
            ),
          );
        }
      }
    } on core.BridgeError catch (e) {
      return ChartDataSet.empty(error: e.toString());
    }
  }
  return ChartDataSet(
    traces: traces,
    fromS: fromS,
    toS: toS,
    units: units,
    error: null,
  );
}

/// The whole time span covered by [sessions] after their offsets.
({double from, double to}) fullSpan(
  ChartSpec spec,
  List<OpenedSession> sessions,
) {
  var from = double.infinity;
  var to = double.negativeInfinity;
  for (final s in sessions) {
    if (!s.hasData) continue;
    final off = spec.offsets[s.id] ?? 0;
    from = math.min(from, s.startS + off);
    to = math.max(to, s.endS + off);
  }
  if (from.isInfinite || to <= from) return (from: 0, to: 1);
  return (from: from, to: to);
}
