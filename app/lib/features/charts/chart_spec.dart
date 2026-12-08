import 'dart:convert';

import 'package:flutter/foundation.dart';

/// How tip series are shown (plan.md §15.7.5, D24).
enum TipsMode {
  /// The red and blue series as picked.
  separate,

  /// Each tip series replaced by its stick-level equivalent.
  combined,

  /// Both the combined series and the tips.
  both;

  /// The URL and preset spelling.
  String get wire => name;

  /// Reads a spelling; unknown text gives [fallback].
  static TipsMode parse(String? text, [TipsMode fallback = combined]) =>
      values.firstWhere((m) => m.name == text, orElse: () => fallback);
}

/// The room or body frame of combined vector quantities.
enum ChartFrame {
  /// Room frame (X forward, Y left, Z up).
  room,

  /// Stick axes.
  body;

  /// Reads a spelling.
  static ChartFrame parse(String? text) => text == 'body' ? body : room;
}

/// What the catalogue knows about one measured quantity.
@immutable
class QuantityInfo {
  /// Creates the description.
  const QuantityInfo({
    required this.id,
    required this.ends,
    required this.axes,
    required this.unit,
    this.hasCombined = false,
  });

  /// The key part, e.g. `accel_si`.
  final String id;

  /// Sources that offer it: `red`, `blue`, `stick`.
  final List<String> ends;

  /// Components; empty when the quantity has none.
  final List<String> axes;

  /// The unit the core reports.
  final String unit;

  /// A tip series of this quantity has a stick-level equivalent.
  final bool hasCombined;
}

const _xyzm = ['x', 'y', 'z', 'mag'];
const _tips = ['red', 'blue'];
const _tipsAndStick = ['red', 'blue', 'stick'];
const _stick = ['stick'];

/// Every series the app can plot, as the Rust core names them.
const quantityCatalog = <QuantityInfo>[
  QuantityInfo(id: 'accel_raw', ends: _tips, axes: _xyzm, unit: 'counts'),
  QuantityInfo(id: 'gyro_raw', ends: _tips, axes: _xyzm, unit: 'counts'),
  QuantityInfo(id: 'mag_raw', ends: _tips, axes: _xyzm, unit: 'counts'),
  QuantityInfo(
    id: 'accel_si',
    ends: _tipsAndStick,
    axes: _xyzm,
    unit: 'm/s2',
    hasCombined: true,
  ),
  QuantityInfo(
    id: 'gyro_si',
    ends: _tipsAndStick,
    axes: _xyzm,
    unit: 'rad/s',
    hasCombined: true,
  ),
  QuantityInfo(
    id: 'mag_si',
    ends: _tipsAndStick,
    axes: _xyzm,
    unit: 'uT',
    hasCombined: true,
  ),
  QuantityInfo(id: 'lin_accel', ends: _stick, axes: _xyzm, unit: 'm/s2'),
  QuantityInfo(id: 'ang_accel', ends: _stick, axes: _xyzm, unit: 'rad/s2'),
  QuantityInfo(id: 'tip_speed', ends: _stick, axes: ['mag'], unit: 'm/s'),
  QuantityInfo(
    id: 'tip_disagreement',
    ends: _stick,
    axes: ['mag'],
    unit: 'rad/s',
  ),
  QuantityInfo(id: 'mag_disagreement', ends: _stick, axes: ['mag'], unit: 'uT'),
  QuantityInfo(id: 'mag_dip', ends: _stick, axes: [], unit: 'deg'),
  QuantityInfo(id: 'mag_trust', ends: _stick, axes: [], unit: '1'),
  QuantityInfo(id: 'yaw_sigma', ends: _stick, axes: [], unit: 'deg'),
  QuantityInfo(
    id: 'orientation',
    ends: _stick,
    axes: ['roll', 'pitch', 'yaw'],
    unit: 'deg',
  ),
  QuantityInfo(
    id: 'plane_err',
    ends: _stick,
    axes: ['xy', 'xz', 'yz'],
    unit: 'deg',
  ),
  QuantityInfo(id: 'accuracy', ends: _stick, axes: [], unit: '%'),
];

/// The catalogue entry for [id], or `null`.
QuantityInfo? quantityInfo(String id) {
  for (final q in quantityCatalog) {
    if (q.id == id) return q;
  }
  return null;
}

/// One series the user picked: an end, a quantity and an axis.
@immutable
class SeriesPick {
  /// Creates a pick.
  const SeriesPick(this.end, this.quantity, [this.axis = '']);

  /// Parses a key such as `red.accel_si.x`; `null` when it is not in the
  /// catalogue.
  static SeriesPick? parse(String key) {
    final parts = key.split('.');
    if (parts.length < 2 || parts.length > 3) return null;
    final pick = SeriesPick(
      parts[0],
      parts[1],
      parts.length == 3 ? parts[2] : '',
    );
    return pick.isValid ? pick : null;
  }

  /// `red`, `blue` or `stick`.
  final String end;

  /// The quantity id.
  final String quantity;

  /// The component, or `''`.
  final String axis;

  /// The core's key.
  String get key => axis.isEmpty ? '$end.$quantity' : '$end.$quantity.$axis';

  /// The catalogue entry.
  QuantityInfo? get info => quantityInfo(quantity);

  /// The unit the core reports for it.
  String get unit => info?.unit ?? '';

  /// The key names something the core can plot.
  bool get isValid {
    final i = info;
    if (i == null || !i.ends.contains(end)) return false;
    return i.axes.isEmpty ? axis.isEmpty : i.axes.contains(axis);
  }

  /// A tip series that has a stick-level equivalent.
  bool get hasCombined => end != 'stick' && (info?.hasCombined ?? false);

  /// The stick-level equivalent; this pick itself when there is none.
  SeriesPick get combined =>
      hasCombined ? SeriesPick('stick', quantity, axis) : this;

  /// Raw counts exist only per sensor.
  bool get isRaw => unit == 'counts';

  @override
  bool operator ==(Object other) => other is SeriesPick && other.key == key;

  @override
  int get hashCode => key.hashCode;
}

/// Why a pick was not accepted.
enum PickRefusal {
  /// More than 8 visible traces.
  tooManyTraces,

  /// A third unit.
  tooManyUnits,
}

/// The limits of the workspace (plan.md §15.7.5).
const maxTraces = 8;

/// At most two different units (two Y axes).
const maxUnits = 2;

/// At most four overlaid sessions.
const maxSessions = 4;

/// What one chart shows. Immutable; every change makes a new spec, which can
/// be written to a URL or saved as a preset.
@immutable
class ChartSpec {
  /// Creates a spec.
  const ChartSpec({
    this.sessionIds = const [],
    this.picks = const [],
    this.x = 'time',
    this.tips = TipsMode.combined,
    this.frame = ChartFrame.room,
    this.offsets = const {},
  });

  /// Reads the URL parameters of `/charts` (`s`, `y`, `x`, `tips`, `frame`,
  /// `off`); [tips] and [frame] are the defaults of Settings › Charts.
  factory ChartSpec.fromParams(
    Map<String, String> params, {
    TipsMode tips = TipsMode.combined,
    ChartFrame frame = ChartFrame.room,
  }) {
    List<String> list(String? text) => text == null || text.isEmpty
        ? const []
        : text.split(',').where((e) => e.isNotEmpty).toList();
    final offsets = <String, double>{};
    for (final part in list(params['off'])) {
      final at = part.lastIndexOf(':');
      final value = at < 0 ? null : double.tryParse(part.substring(at + 1));
      if (value != null) offsets[part.substring(0, at)] = value;
    }
    final x = params['x'];
    return ChartSpec(
      sessionIds: list(params['s']).take(maxSessions).toList(),
      picks: [for (final k in list(params['y'])) ?SeriesPick.parse(k)],
      x: x != null && SeriesPick.parse(x) != null ? x : 'time',
      tips: TipsMode.parse(params['tips'], tips),
      frame: params['frame'] == null
          ? frame
          : ChartFrame.parse(params['frame']),
      offsets: offsets,
    );
  }

  /// Reads a saved preset (the session list is not part of a preset).
  factory ChartSpec.fromJson(
    String text, {
    List<String> sessionIds = const [],
  }) {
    final map = jsonDecode(text) as Map<String, dynamic>;
    return ChartSpec.fromParams({
      'y': (map['y'] as List<dynamic>? ?? const []).join(','),
      if (map['x'] is String) 'x': map['x'] as String,
      if (map['tips'] is String) 'tips': map['tips'] as String,
      if (map['frame'] is String) 'frame': map['frame'] as String,
    }).copyWith(sessionIds: sessionIds);
  }

  /// The sessions overlaid, at most [maxSessions].
  final List<String> sessionIds;

  /// The series as the user picked them.
  final List<SeriesPick> picks;

  /// `time`, or a series key for an X-Y scatter.
  final String x;

  /// How the tips are shown.
  final TipsMode tips;

  /// Frame of the combined vector quantities.
  final ChartFrame frame;

  /// Manual time offsets per session, seconds.
  final Map<String, double> offsets;

  /// The X axis is a series, not time.
  bool get isScatter => x != 'time';

  /// A copy with other fields.
  ChartSpec copyWith({
    List<String>? sessionIds,
    List<SeriesPick>? picks,
    String? x,
    TipsMode? tips,
    ChartFrame? frame,
    Map<String, double>? offsets,
  }) => ChartSpec(
    sessionIds: sessionIds ?? this.sessionIds,
    picks: picks ?? this.picks,
    x: x ?? this.x,
    tips: tips ?? this.tips,
    frame: frame ?? this.frame,
    offsets: offsets ?? this.offsets,
  );

  /// The series actually drawn for each session, after applying [tips].
  List<SeriesPick> get effective {
    final out = <SeriesPick>[];
    void add(SeriesPick p) {
      if (!out.contains(p)) out.add(p);
    }

    for (final p in picks) {
      if (p.end == 'stick' || !p.hasCombined && !p.isRaw) {
        add(p);
      } else if (p.isRaw) {
        // Raw counts have no combined form; they are hidden in Combined.
        if (tips != TipsMode.combined) add(p);
      } else {
        switch (tips) {
          case TipsMode.separate:
            add(p);
          case TipsMode.combined:
            add(p.combined);
          case TipsMode.both:
            add(p.combined);
            add(p);
        }
      }
    }
    return out;
  }

  /// Raw counts picked but hidden because the mode is Combined.
  List<SeriesPick> get hiddenRaw => tips == TipsMode.combined
      ? [
          for (final p in picks)
            if (p.isRaw) p,
        ]
      : const [];

  /// Traces on the chart: every drawn series of every session.
  int get traceCount =>
      effective.length * (sessionIds.isEmpty ? 1 : sessionIds.length);

  /// The distinct units of the drawn series.
  List<String> get units => [
    for (final u in {for (final p in effective) p.unit}) u,
  ];

  /// Why [pick] cannot be added, or `null` when it can.
  PickRefusal? refusal(SeriesPick pick) {
    final next = copyWith(picks: [...picks, pick]);
    if (next.units.length > maxUnits) return PickRefusal.tooManyUnits;
    if (next.traceCount > maxTraces) return PickRefusal.tooManyTraces;
    return null;
  }

  /// Whether the spec respects every limit.
  bool get withinLimits =>
      units.length <= maxUnits &&
      traceCount <= maxTraces &&
      sessionIds.length <= maxSessions;

  /// The URL parameters of `/charts`.
  Map<String, String> toParams() => {
    if (sessionIds.isNotEmpty) 's': sessionIds.join(','),
    if (picks.isNotEmpty) 'y': picks.map((p) => p.key).join(','),
    if (isScatter) 'x': x,
    'tips': tips.wire,
    'frame': frame.name,
    if (offsets.isNotEmpty)
      'off': [for (final e in offsets.entries) '${e.key}:${e.value}'].join(','),
  };

  /// The preset document.
  String toJson() => jsonEncode({
    'v': 1,
    'y': picks.map((p) => p.key).toList(),
    'x': x,
    'tips': tips.wire,
    'frame': frame.name,
  });

  @override
  bool operator ==(Object other) =>
      other is ChartSpec &&
      listEquals(other.sessionIds, sessionIds) &&
      listEquals(other.picks, picks) &&
      other.x == x &&
      other.tips == tips &&
      other.frame == frame &&
      mapEquals(other.offsets, offsets);

  @override
  int get hashCode => Object.hash(
    Object.hashAll(sessionIds),
    Object.hashAll(picks),
    x,
    tips,
    frame,
    Object.hashAll(offsets.entries.map((e) => Object.hash(e.key, e.value))),
  );
}
