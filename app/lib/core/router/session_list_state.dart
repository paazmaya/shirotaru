import 'package:flutter/foundation.dart';

import '../storage/database.dart';

/// How the sessions list groups its rows.
enum SessionGroup {
  /// One heading per day.
  day,

  /// One heading per week.
  week,

  /// A flat list.
  none,
}

/// The filters, sort and grouping of the sessions list, as they appear in the
/// URL (plan.md §15.3). Unknown or invalid parameters are ignored, so old links
/// keep working after the UI changes.
@immutable
class SessionListState {
  /// Creates a state.
  const SessionListState({
    this.q = '',
    this.mode,
    this.from,
    this.to,
    this.minDurationS,
    this.gaps = false,
    this.lineage,
    this.sort = SessionSort.newest,
    this.group = SessionGroup.day,
  });

  /// Free text.
  final String q;

  /// `free`, `drill` or `follow`.
  final String? mode;

  /// Earliest day.
  final DateTime? from;

  /// Latest day.
  final DateTime? to;

  /// Shortest duration, seconds.
  final int? minDurationS;

  /// Only sessions with gaps.
  final bool gaps;

  /// Only the descendants of this session id.
  final String? lineage;

  /// Order.
  final SessionSort sort;

  /// Grouping.
  final SessionGroup group;

  static const _modes = {'free', 'drill', 'follow'};
  static const _sortNames = {
    '-date': SessionSort.newest,
    'date': SessionSort.oldest,
    '-dur': SessionSort.longest,
    '-acc': SessionSort.accuracy,
  };

  /// Reads the query parameters of a URL.
  factory SessionListState.fromParams(Map<String, String> p) {
    DateTime? day(String? s) {
      if (s == null) return null;
      final d = DateTime.tryParse(s);
      return d == null ? null : DateTime(d.year, d.month, d.day);
    }

    final minDur = int.tryParse(p['minDur'] ?? '');
    return SessionListState(
      q: p['q'] ?? '',
      mode: _modes.contains(p['mode']) ? p['mode'] : null,
      from: day(p['from']),
      to: day(p['to']),
      minDurationS: minDur != null && minDur > 0 ? minDur : null,
      gaps: p['gaps'] == '1' || p['gaps'] == 'true',
      lineage: (p['lineage'] ?? '').isEmpty ? null : p['lineage'],
      sort: _sortNames[p['sort']] ?? SessionSort.newest,
      group: SessionGroup.values.firstWhere(
        (g) => g.name == p['group'],
        orElse: () => SessionGroup.day,
      ),
    );
  }

  /// The query parameters of this state; defaults are left out.
  Map<String, String> toParams() {
    String iso(DateTime d) =>
        '${d.year.toString().padLeft(4, '0')}-'
        '${d.month.toString().padLeft(2, '0')}-'
        '${d.day.toString().padLeft(2, '0')}';
    final sortName = _sortNames.entries.firstWhere((e) => e.value == sort).key;
    return {
      if (q.isNotEmpty) 'q': q,
      'mode': ?mode,
      if (from != null) 'from': iso(from!),
      if (to != null) 'to': iso(to!),
      if (minDurationS != null) 'minDur': '$minDurationS',
      if (gaps) 'gaps': '1',
      'lineage': ?lineage,
      if (sort != SessionSort.newest) 'sort': sortName,
      if (group != SessionGroup.day) 'group': group.name,
    };
  }

  /// The database query for this state.
  SessionQuery toQuery() => SessionQuery(
    text: q,
    mode: mode,
    from: from,
    to: to,
    minDurationS: minDurationS,
    hasGaps: gaps,
    lineageRootId: lineage,
    sort: sort,
  );

  /// Whether any filter (not sort or grouping) is active.
  bool get isFiltered =>
      q.isNotEmpty ||
      mode != null ||
      from != null ||
      to != null ||
      minDurationS != null ||
      gaps ||
      lineage != null;

  /// A copy with some fields changed; pass `clear*` to remove an optional one.
  SessionListState copyWith({
    String? q,
    String? mode,
    bool clearMode = false,
    DateTime? from,
    bool clearFrom = false,
    DateTime? to,
    bool clearTo = false,
    int? minDurationS,
    bool clearMinDuration = false,
    bool? gaps,
    String? lineage,
    bool clearLineage = false,
    SessionSort? sort,
    SessionGroup? group,
  }) => SessionListState(
    q: q ?? this.q,
    mode: clearMode ? null : mode ?? this.mode,
    from: clearFrom ? null : from ?? this.from,
    to: clearTo ? null : to ?? this.to,
    minDurationS: clearMinDuration ? null : minDurationS ?? this.minDurationS,
    gaps: gaps ?? this.gaps,
    lineage: clearLineage ? null : lineage ?? this.lineage,
    sort: sort ?? this.sort,
    group: group ?? this.group,
  );

  @override
  bool operator ==(Object other) =>
      other is SessionListState && mapEquals(toParams(), other.toParams());

  @override
  int get hashCode => Object.hashAll(
    toParams().entries.map((e) => Object.hash(e.key, e.value)),
  );
}
