import 'dart:math' as math;

import 'package:fl_chart/fl_chart.dart';
import 'package:flutter/gestures.dart';
import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:intl/intl.dart';
import 'package:shirotaru_ui/shirotaru_ui.dart';

import '../../core/l10n/generated/app_localizations.dart';
import '../../core/storage/providers.dart';
import '../../core/units.dart';
import '../../widgets/formatting.dart';
import '../analysis/analysis_providers.dart';
import 'chart_data.dart';
import 'chart_labels.dart';
import 'chart_spec.dart';

/// How one trace is drawn (plan.md §15.7.5 "Styling rules").
class TraceStyle {
  /// Creates a style.
  const TraceStyle({
    required this.color,
    required this.width,
    this.dash,
    this.marker = TraceMarker.none,
  });

  /// Line colour.
  final Color color;

  /// Line width.
  final double width;

  /// Dash pattern; `null` is solid.
  final List<int>? dash;

  /// Marker that tells the ends apart when colour means the session.
  final TraceMarker marker;
}

/// The end marker of an overlaid trace.
enum TraceMarker {
  /// No marker (a single session, or a combined series).
  none,

  /// ● the red end.
  filled,

  /// ○ the blue end.
  ring,
}

/// The style of [trace]: one session colours by end and dashes by axis; an
/// overlay colours by session and marks the end.
TraceStyle styleOf(
  Trace trace, {
  required bool overlay,
  required ShirotaruTokens tokens,
}) {
  final axes = trace.pick.info?.axes ?? const <String>[];
  final axis = trace.pick.axis;
  final index = axes.indexOf(axis);
  final (dash, width) = switch (axis) {
    'mag' => (null, 3.5),
    'y' => (const [6, 4], 1.8),
    'z' => (const [2, 4], 1.8),
    _ => switch (index) {
      1 => (const [6, 4], 1.8),
      2 => (const [2, 4], 1.8),
      _ => (null, 1.8),
    },
  };
  final end = trace.pick.end;
  if (!overlay) {
    return TraceStyle(
      color: switch (end) {
        'red' => tokens.stickRed,
        'blue' => tokens.stickBlue,
        _ => tokens.onSurface,
      },
      width: width,
      dash: dash,
    );
  }
  return TraceStyle(
    color: tokens.overlays[trace.sessionIndex % tokens.overlays.length],
    width: width,
    dash: dash,
    marker: switch (end) {
      'red' => TraceMarker.filled,
      'blue' => TraceMarker.ring,
      _ => TraceMarker.none,
    },
  );
}

/// A tick step of 1, 2 or 5 times a power of ten that gives about [count]
/// ticks over [span].
double niceInterval(double span, int count) {
  if (!(span > 0)) return 1;
  final raw = span / count;
  final magnitude = math.pow(10, (math.log(raw) / math.ln10).floorToDouble());
  final f = raw / magnitude;
  final step = f <= 1 ? 1 : (f <= 2 ? 2 : (f <= 5 ? 5 : 10));
  return step * magnitude.toDouble();
}

/// A chart of the sessions and series of a [ChartSpec], with pan, zoom, a
/// linked cursor, a range handle pair, a legend and a data table.
class ChartPanel extends ConsumerStatefulWidget {
  /// Creates the panel.
  const ChartPanel({
    super.key,
    required this.spec,
    required this.sessions,
    required this.names,
    this.linkCursor = false,
  });

  /// What to draw.
  final ChartSpec spec;

  /// The opened sessions, in the order of `spec.sessionIds`.
  final List<OpenedSession> sessions;

  /// Display names by session id.
  final Map<String, String> names;

  /// A single session's cursor is shared with the replay.
  final bool linkCursor;

  @override
  ConsumerState<ChartPanel> createState() => _ChartPanelState();
}

class _ChartPanelState extends ConsumerState<ChartPanel> {
  static const double _left = 56;
  static const double _bottom = 28;

  double? _from;
  double? _to;
  bool _table = false;
  String _viewKey = '';

  ({double from, double to}) get _full =>
      fullSpan(widget.spec, widget.sessions);

  ({double from, double to}) get _view {
    final full = _full;
    final from = (_from ?? full.from).clamp(full.from, full.to).toDouble();
    final to = (_to ?? full.to)
        .clamp(from + 1e-3, math.max(full.to, from + 1e-3))
        .toDouble();
    return (from: from, to: to);
  }

  void _setView(double from, double to) {
    final full = _full;
    final minSpan = math.max((full.to - full.from) / 400, 0.05);
    var span = (to - from).clamp(minSpan, full.to - full.from);
    var a = from;
    if (a < full.from) a = full.from;
    if (a + span > full.to) a = full.to - span;
    if (span <= 0) span = minSpan;
    setState(() {
      _from = a;
      _to = a + span;
    });
  }

  void _resetView() => setState(() {
    _from = null;
    _to = null;
  });

  @override
  Widget build(BuildContext context) {
    final l10n = AppLocalizations.of(context);
    final spec = widget.spec;
    // A different set of sessions or offsets starts with the whole range.
    final key = '${spec.sessionIds.join(',')}|${spec.offsets}|${spec.x}';
    if (key != _viewKey) {
      _viewKey = key;
      _from = null;
      _to = null;
    }
    if (spec.effective.isEmpty || widget.sessions.isEmpty) {
      return EmptyState(
        icon: Icons.show_chart,
        title: l10n.chartsEmptyTitle,
        message: l10n.chartsEmptyMessage,
      );
    }
    final tokens = ShirotaruTokens.of(context);
    final units = Units.of(ref.watch(prefsProvider));
    final locale = Localizations.localeOf(context).toString();
    return LayoutBuilder(
      builder: (context, constraints) {
        final right = spec.units.length > 1 ? 56.0 : 12.0;
        final plotWidth = math.max(constraints.maxWidth - _left - right, 50.0);
        final view = _view;
        final data = buildChartData(
          spec: spec,
          sessions: widget.sessions,
          fromS: spec.isScatter ? _full.from : view.from,
          toS: spec.isScatter ? _full.to : view.to,
          maxPoints: math.max(200, plotWidth.round()),
        );
        if (data.error != null) {
          return ErrorState(title: l10n.chartsError, message: data.error!);
        }
        final chart = _buildChart(context, data, units, locale, tokens, right);
        return Column(
          children: [
            Expanded(
              flex: 3,
              child: Padding(
                padding: const EdgeInsets.fromLTRB(0, 8, 0, 0),
                child: chart,
              ),
            ),
            // Range, legend and table scroll when there is little room left.
            Flexible(
              flex: 2,
              child: SingleChildScrollView(
                child: Column(
                  mainAxisSize: MainAxisSize.min,
                  children: [
                    if (!spec.isScatter) _rangeControl(l10n, locale, view),
                    _Legend(
                      spec: spec,
                      data: data,
                      names: widget.names,
                      tokens: tokens,
                      overlay: spec.sessionIds.length > 1,
                      units: units,
                    ),
                    SwitchListTile(
                      dense: true,
                      title: Text(l10n.chartsDataTable),
                      value: _table,
                      onChanged: (v) => setState(() => _table = v),
                    ),
                    if (_table)
                      _DataTable(
                        data: data,
                        names: widget.names,
                        units: units,
                        locale: locale,
                        cursor: widget.linkCursor
                            ? ref.watch(
                                cursorProvider(widget.sessions.first.id),
                              )
                            : view.from,
                      ),
                  ],
                ),
              ),
            ),
          ],
        );
      },
    );
  }

  Widget _rangeControl(
    AppLocalizations l10n,
    String locale,
    ({double from, double to}) view,
  ) {
    final full = _full;
    String t(double s) =>
        formatDuration(Duration(milliseconds: (s.abs() * 1000).round()));
    return Semantics(
      container: true,
      label: l10n.chartsRangeLabel,
      child: Row(
        children: [
          const SizedBox(width: 8),
          Expanded(
            child: RangeSlider(
              min: full.from,
              max: full.to,
              values: RangeValues(view.from, view.to),
              labels: RangeLabels(t(view.from), t(view.to)),
              onChanged: (r) => _setView(r.start, r.end),
            ),
          ),
          IconButton(
            icon: const Icon(Icons.zoom_out_map),
            tooltip: l10n.chartsResetZoom,
            onPressed: _resetView,
          ),
        ],
      ),
    );
  }

  Widget _buildChart(
    BuildContext context,
    ChartDataSet data,
    Units units,
    String locale,
    ShirotaruTokens tokens,
    double right,
  ) {
    final l10n = AppLocalizations.of(context);
    final spec = widget.spec;
    final overlay = spec.sessionIds.length > 1;
    if (data.traces.every((t) => t.length == 0)) {
      return Center(child: Text(l10n.chartsNoData));
    }

    // Y ranges per axis, in the units the user chose.
    final lo = <double>[double.infinity, double.infinity];
    final hi = <double>[double.negativeInfinity, double.negativeInfinity];
    for (final t in data.traces) {
      final view = units.of(t.unit);
      for (final v in t.y) {
        final s = view.convert(v);
        if (s < lo[t.axis]) lo[t.axis] = s;
        if (s > hi[t.axis]) hi[t.axis] = s;
      }
    }
    for (var a = 0; a < 2; a++) {
      if (lo[a].isInfinite) {
        lo[a] = 0;
        hi[a] = 1;
      }
      if (hi[a] - lo[a] < 1e-9) {
        lo[a] -= 0.5;
        hi[a] += 0.5;
      }
      final pad = (hi[a] - lo[a]) * 0.08;
      lo[a] -= pad;
      hi[a] += pad;
    }
    double toLeftScale(Trace t, double coreValue) {
      final shown = units.of(t.unit).convert(coreValue);
      return t.axis == 0
          ? shown
          : lo[0] + (shown - lo[1]) / (hi[1] - lo[1]) * (hi[0] - lo[0]);
    }

    final bars = <LineChartBarData>[];
    for (final t in data.traces) {
      final style = styleOf(t, overlay: overlay, tokens: tokens);
      final spots = <FlSpot>[];
      for (var i = 0; i < t.length; i++) {
        if (i > 0 && !spec.isScatter && _straddlesGap(t, t.x[i - 1], t.x[i])) {
          spots.add(FlSpot.nullSpot);
        }
        if (t.x[i].isFinite && t.y[i].isFinite) {
          spots.add(FlSpot(t.x[i], toLeftScale(t, t.y[i])));
        }
      }
      final step = math.max(1, (t.length / 12).ceil());
      bars.add(
        LineChartBarData(
          spots: spots,
          isCurved: false,
          color: style.color,
          barWidth: spec.isScatter ? 0 : style.width,
          dashArray: style.dash,
          dotData: FlDotData(
            show: spec.isScatter || style.marker != TraceMarker.none,
            checkToShowDot: (spot, bar) =>
                spec.isScatter || bar.spots.indexOf(spot) % step == 0,
            getDotPainter: (spot, percent, bar, index) => FlDotCirclePainter(
              radius: spec.isScatter ? 1.8 : 3.5,
              color: style.marker == TraceMarker.ring
                  ? tokens.surface
                  : style.color,
              strokeColor: style.color,
              strokeWidth: style.marker == TraceMarker.ring ? 2 : 0,
            ),
          ),
        ),
      );
    }

    final xs = data.traces.expand((t) => t.x).where((v) => v.isFinite);
    final minX = spec.isScatter ? xs.reduce(math.min) : data.fromS;
    final maxX = spec.isScatter ? xs.reduce(math.max) : data.toS;
    final xPad = spec.isScatter ? (maxX - minX) * 0.05 : 0.0;
    final span = math.max(maxX - minX, 1e-9);

    String tick(double v) {
      final abs = v.abs();
      return NumberFormat.decimalPatternDigits(
        locale: locale,
        decimalDigits: abs >= 100 ? 0 : (abs >= 10 ? 1 : 2),
      ).format(v);
    }

    final rightAxis = data.units.length > 1;
    double rightValue(double left) =>
        lo[1] + (left - lo[0]) / (hi[0] - lo[0]) * (hi[1] - lo[1]);
    final chart = LineChart(
      LineChartData(
        minX: minX - xPad,
        maxX: maxX + xPad,
        minY: lo[0],
        maxY: hi[0],
        clipData: const FlClipData.all(),
        lineTouchData: const LineTouchData(enabled: false),
        gridData: FlGridData(
          getDrawingHorizontalLine: (_) =>
              FlLine(color: tokens.divider, strokeWidth: 1),
          getDrawingVerticalLine: (_) =>
              FlLine(color: tokens.divider, strokeWidth: 1),
        ),
        borderData: FlBorderData(
          show: true,
          border: Border.all(color: tokens.divider),
        ),
        titlesData: FlTitlesData(
          topTitles: const AxisTitles(),
          leftTitles: AxisTitles(
            sideTitles: SideTitles(
              showTitles: true,
              reservedSize: _left,
              getTitlesWidget: (v, meta) => SideTitleWidget(
                meta: meta,
                child: Text(
                  tick(v),
                  style: Theme.of(context).textTheme.labelSmall,
                ),
              ),
            ),
          ),
          rightTitles: AxisTitles(
            sideTitles: SideTitles(
              showTitles: rightAxis,
              reservedSize: rightAxis ? right : 0,
              getTitlesWidget: (v, meta) => SideTitleWidget(
                meta: meta,
                child: Text(
                  tick(rightValue(v)),
                  style: Theme.of(context).textTheme.labelSmall,
                ),
              ),
            ),
          ),
          bottomTitles: AxisTitles(
            sideTitles: SideTitles(
              showTitles: true,
              reservedSize: _bottom,
              interval: niceInterval(span + 2 * xPad, 6),
              getTitlesWidget: (v, meta) => SideTitleWidget(
                meta: meta,
                fitInside: SideTitleFitInsideData.fromTitleMeta(meta),
                child: Text(
                  spec.isScatter
                      ? tick(v)
                      : meta.appliedInterval < 1
                      ? '${NumberFormat.decimalPatternDigits(locale: locale, decimalDigits: 1).format(v)} s'
                      : formatDuration(
                          Duration(milliseconds: (v.abs() * 1000).round()),
                        ),
                  style: Theme.of(context).textTheme.labelSmall,
                ),
              ),
            ),
          ),
        ),
        lineBarsData: bars,
      ),
      duration: Duration.zero,
    );

    final firstId = widget.sessions.first.id;
    final cursor = widget.linkCursor
        ? ref.watch(cursorProvider(firstId))
        : null;
    final summary = _summaryText(l10n, data, units, locale);
    return Semantics(
      container: true,
      label: summary,
      child: ExcludeSemantics(
        child: Listener(
          onPointerSignal: spec.isScatter
              ? null
              : (e) {
                  if (e is PointerScrollEvent) {
                    final box = context.findRenderObject() as RenderBox?;
                    if (box == null) return;
                    final plot = box.size.width - _left - right;
                    final frac = ((e.localPosition.dx - _left) / plot).clamp(
                      0.0,
                      1.0,
                    );
                    final view = _view;
                    final focus = view.from + frac * (view.to - view.from);
                    final k = math.exp(e.scrollDelta.dy / 400);
                    _setView(
                      focus - frac * (view.to - view.from) * k,
                      focus + (1 - frac) * (view.to - view.from) * k,
                    );
                  }
                },
          child: LayoutBuilder(
            builder: (context, c) {
              final plot = c.maxWidth - _left - right;
              return GestureDetector(
                behavior: HitTestBehavior.opaque,
                onTapUp: !widget.linkCursor || spec.isScatter
                    ? null
                    : (d) {
                        final frac = ((d.localPosition.dx - _left) / plot)
                            .clamp(0.0, 1.0);
                        ref
                            .read(cursorProvider(firstId).notifier)
                            .set(data.fromS + frac * span);
                      },
                onScaleStart: spec.isScatter
                    ? null
                    : (d) => _scaleStart(d, plot),
                onScaleUpdate: spec.isScatter
                    ? null
                    : (d) => _scaleUpdate(d, plot),
                child: Stack(
                  children: [
                    Positioned.fill(
                      child: Padding(
                        padding: EdgeInsets.only(
                          left: _left,
                          right: right,
                          bottom: _bottom,
                        ),
                        child: CustomPaint(
                          painter: _OverlayPainter(
                            fromS: minX,
                            span: span,
                            gaps: spec.isScatter
                                ? const []
                                : [for (final t in data.traces) ...t.gaps],
                            clipped: spec.isScatter
                                ? const []
                                : [for (final t in data.traces) ...t.clipped],
                            cursorS: cursor,
                            color: tokens.onSurfaceMuted,
                            cursorColor: tokens.accent,
                          ),
                        ),
                      ),
                    ),
                    Positioned.fill(child: chart),
                    Positioned(
                      left: 4,
                      top: 0,
                      child: Text(
                        units.of(data.units.first).label,
                        style: Theme.of(context).textTheme.labelSmall,
                      ),
                    ),
                    if (rightAxis)
                      Positioned(
                        right: 4,
                        top: 0,
                        child: Text(
                          units.of(data.units[1]).label,
                          style: Theme.of(context).textTheme.labelSmall,
                        ),
                      ),
                  ],
                ),
              );
            },
          ),
        ),
      ),
    );
  }

  double _focalTime = 0;
  ({double from, double to}) _viewAtStart = (from: 0, to: 1);

  void _scaleStart(ScaleStartDetails d, double plot) {
    _viewAtStart = _view;
    final frac = ((d.localFocalPoint.dx - _left) / plot).clamp(0.0, 1.0);
    _focalTime =
        _viewAtStart.from + frac * (_viewAtStart.to - _viewAtStart.from);
  }

  void _scaleUpdate(ScaleUpdateDetails d, double plot) {
    final span =
        (_viewAtStart.to - _viewAtStart.from) / math.max(d.scale, 0.01);
    final frac = ((d.localFocalPoint.dx - _left) / plot).clamp(0.0, 1.0);
    final from = _focalTime - frac * span;
    _setView(from, from + span);
  }

  bool _straddlesGap(Trace t, double a, double b) {
    for (var i = 0; i + 1 < t.gaps.length; i += 2) {
      if (t.gaps[i] >= a - 1e-9 && t.gaps[i + 1] <= b + 1e-9) return true;
    }
    return false;
  }

  String _summaryText(
    AppLocalizations l10n,
    ChartDataSet data,
    Units units,
    String locale,
  ) {
    final parts = <String>[];
    for (final t in data.traces) {
      final min = t.minY;
      if (min == null) continue;
      parts.add(
        l10n.chartsSummaryItem(
          _traceName(l10n, t, widget.names),
          units.format(min, t.unit, locale: locale),
          units.format(t.maxY!, t.unit, locale: locale),
          units.format(t.meanY!, t.unit, locale: locale),
        ),
      );
    }
    return l10n.chartsSummary(data.traces.length, parts.join(' '));
  }
}

String _traceName(AppLocalizations l10n, Trace t, Map<String, String> names) =>
    l10n.chartsTraceName(
      names[t.sessionId] ?? t.sessionId,
      seriesName(l10n, t.pick),
    );

/// Draws what lies behind and in front of the lines: hatched gaps, a dotted
/// strip for clipped samples and the linked cursor.
class _OverlayPainter extends CustomPainter {
  _OverlayPainter({
    required this.fromS,
    required this.span,
    required this.gaps,
    required this.clipped,
    required this.cursorS,
    required this.color,
    required this.cursorColor,
  });

  final double fromS;
  final double span;
  final List<double> gaps;
  final List<double> clipped;
  final double? cursorS;
  final Color color;
  final Color cursorColor;

  @override
  void paint(Canvas canvas, Size size) {
    double x(double t) => (t - fromS) / span * size.width;
    final hatch = Paint()
      ..color = color.withValues(alpha: 0.5)
      ..strokeWidth = 1;
    for (var i = 0; i + 1 < gaps.length; i += 2) {
      final a = x(gaps[i]).clamp(0.0, size.width);
      final b = x(gaps[i + 1]).clamp(0.0, size.width);
      if (b <= a) continue;
      final rect = Rect.fromLTRB(a, 0, b, size.height);
      canvas
        ..save()
        ..clipRect(rect);
      for (var d = rect.left - size.height; d < rect.right; d += 8) {
        canvas.drawLine(
          Offset(d, size.height),
          Offset(d + size.height, 0),
          hatch,
        );
      }
      canvas.restore();
    }
    final dotted = Paint()
      ..color = color
      ..strokeWidth = 3;
    for (var i = 0; i + 1 < clipped.length; i += 2) {
      final a = x(clipped[i]).clamp(0.0, size.width);
      final b = x(clipped[i + 1]).clamp(0.0, size.width);
      for (var d = a; d < b; d += 6) {
        canvas.drawLine(Offset(d, 2), Offset(math.min(d + 2, b), 2), dotted);
      }
    }
    final c = cursorS;
    if (c != null) {
      final px = x(c);
      if (px >= 0 && px <= size.width) {
        canvas.drawLine(
          Offset(px, 0),
          Offset(px, size.height),
          Paint()
            ..color = cursorColor
            ..strokeWidth = 2,
        );
      }
    }
  }

  @override
  bool shouldRepaint(_OverlayPainter old) =>
      old.fromS != fromS ||
      old.span != span ||
      old.cursorS != cursorS ||
      old.gaps != gaps ||
      old.clipped != clipped;
}

/// Spells out session, end (or "combined") and axis for every trace.
class _Legend extends StatelessWidget {
  const _Legend({
    required this.spec,
    required this.data,
    required this.names,
    required this.tokens,
    required this.overlay,
    required this.units,
  });

  final ChartSpec spec;
  final ChartDataSet data;
  final Map<String, String> names;
  final ShirotaruTokens tokens;
  final bool overlay;
  final Units units;

  @override
  Widget build(BuildContext context) {
    final l10n = AppLocalizations.of(context);
    final hasGaps = data.traces.any((t) => t.gaps.isNotEmpty);
    final hasClipped = data.traces.any((t) => t.clipped.isNotEmpty);
    return Padding(
      padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 4),
      child: Wrap(
        spacing: 16,
        runSpacing: 4,
        children: [
          for (final t in data.traces)
            _LegendItem(
              style: styleOf(t, overlay: overlay, tokens: tokens),
              text: overlay
                  ? _traceName(l10n, t, names)
                  : seriesName(l10n, t.pick),
              unit: units.of(t.unit).label,
            ),
          if (spec.hiddenRaw.isNotEmpty) Text(l10n.chartsRawHidden),
          if (hasGaps) Text(l10n.chartsLegendGap),
          if (hasClipped) Text(l10n.chartsLegendClipped),
        ],
      ),
    );
  }
}

class _LegendItem extends StatelessWidget {
  const _LegendItem({
    required this.style,
    required this.text,
    required this.unit,
  });

  final TraceStyle style;
  final String text;
  final String unit;

  @override
  Widget build(BuildContext context) => Row(
    mainAxisSize: MainAxisSize.min,
    children: [
      CustomPaint(size: const Size(36, 14), painter: _SwatchPainter(style)),
      const SizedBox(width: 6),
      Flexible(child: Text(unit.isEmpty ? text : '$text [$unit]')),
    ],
  );
}

class _SwatchPainter extends CustomPainter {
  _SwatchPainter(this.style);

  final TraceStyle style;

  @override
  void paint(Canvas canvas, Size size) {
    final paint = Paint()
      ..color = style.color
      ..strokeWidth = style.width
      ..strokeCap = StrokeCap.butt;
    final y = size.height / 2;
    final dash = style.dash;
    if (dash == null) {
      canvas.drawLine(Offset(0, y), Offset(size.width, y), paint);
    } else {
      var x = 0.0;
      var on = true;
      var i = 0;
      while (x < size.width) {
        final len = dash[i % dash.length].toDouble();
        if (on) {
          canvas.drawLine(
            Offset(x, y),
            Offset(math.min(x + len, size.width), y),
            paint,
          );
        }
        x += len;
        on = !on;
        i++;
      }
    }
    final centre = Offset(size.width / 2, y);
    switch (style.marker) {
      case TraceMarker.filled:
        canvas.drawCircle(centre, 4, Paint()..color = style.color);
      case TraceMarker.ring:
        canvas
          ..drawCircle(centre, 4, Paint()..color = const Color(0xFFFFFFFF))
          ..drawCircle(
            centre,
            4,
            Paint()
              ..color = style.color
              ..style = PaintingStyle.stroke
              ..strokeWidth = 2,
          );
      case TraceMarker.none:
        break;
    }
  }

  @override
  bool shouldRepaint(_SwatchPainter old) => old.style != style;
}

/// The accessible alternative to the chart: values at the cursor plus the
/// lowest, highest and mean of every visible series.
class _DataTable extends StatelessWidget {
  const _DataTable({
    required this.data,
    required this.names,
    required this.units,
    required this.locale,
    required this.cursor,
  });

  final ChartDataSet data;
  final Map<String, String> names;
  final Units units;
  final String locale;
  final double cursor;

  @override
  Widget build(BuildContext context) {
    final l10n = AppLocalizations.of(context);
    String f(double? v, String unit) =>
        v == null ? '–' : units.format(v, unit, locale: locale);
    return SingleChildScrollView(
      scrollDirection: Axis.horizontal,
      child: DataTable(
        columns: [
          DataColumn(label: Text(l10n.chartsTableSeries)),
          DataColumn(label: Text(l10n.chartsTableNow), numeric: true),
          DataColumn(label: Text(l10n.chartsTableMin), numeric: true),
          DataColumn(label: Text(l10n.chartsTableMax), numeric: true),
          DataColumn(label: Text(l10n.chartsTableMean), numeric: true),
        ],
        rows: [
          for (final t in data.traces)
            DataRow(
              cells: [
                DataCell(Text(_traceName(l10n, t, names))),
                DataCell(Text(f(t.valueAt(cursor), t.unit))),
                DataCell(Text(f(t.minY, t.unit))),
                DataCell(Text(f(t.maxY, t.unit))),
                DataCell(Text(f(t.meanY, t.unit))),
              ],
            ),
        ],
      ),
    );
  }
}
