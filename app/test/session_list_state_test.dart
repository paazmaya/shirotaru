import 'package:flutter_test/flutter_test.dart';
import 'package:shirotaru_app/core/router/session_list_state.dart';
import 'package:shirotaru_app/core/storage/database.dart';

void main() {
  test('an empty URL gives the defaults and an empty query string', () {
    final s = SessionListState.fromParams({});
    expect(s.sort, SessionSort.newest);
    expect(s.group, SessionGroup.day);
    expect(s.isFiltered, isFalse);
    expect(s.toParams(), isEmpty);
  });

  test('every parameter of the route table is read', () {
    final s = SessionListState.fromParams({
      'q': 'morning',
      'mode': 'drill',
      'from': '2026-11-02',
      'to': '2026-11-09',
      'minDur': '60',
      'gaps': '1',
      'lineage': 'abc',
      'sort': '-dur',
      'group': 'week',
    });
    expect(s.q, 'morning');
    expect(s.mode, 'drill');
    expect(s.from, DateTime(2026, 11, 2));
    expect(s.to, DateTime(2026, 11, 9));
    expect(s.minDurationS, 60);
    expect(s.gaps, isTrue);
    expect(s.lineage, 'abc');
    expect(s.sort, SessionSort.longest);
    expect(s.group, SessionGroup.week);
    expect(s.isFiltered, isTrue);
    final q = s.toQuery();
    expect(q.text, 'morning');
    expect(q.hasGaps, isTrue);
    expect(q.lineageRootId, 'abc');
  });

  test('unknown or invalid parameters are ignored, not fatal', () {
    final s = SessionListState.fromParams({
      'mode': 'swordfight',
      'from': 'yesterday',
      'minDur': '-5',
      'sort': 'sideways',
      'group': 'decade',
      'gaps': 'maybe',
      'lineage': '',
      'future': 'x',
    });
    expect(s, const SessionListState());
  });

  test('parameters round-trip and equal states are equal', () {
    final a = SessionListState(
      q: 'x',
      mode: 'follow',
      from: DateTime(2026, 1, 5),
      minDurationS: 30,
      gaps: true,
      sort: SessionSort.accuracy,
      group: SessionGroup.none,
    );
    final b = SessionListState.fromParams(a.toParams());
    expect(b, a);
    expect(b.hashCode, a.hashCode);
    for (final sort in SessionSort.values) {
      final s = SessionListState(sort: sort);
      expect(SessionListState.fromParams(s.toParams()).sort, sort);
    }
  });

  test('copyWith changes and clears single fields', () {
    final s = SessionListState(
      mode: 'free',
      from: DateTime(2026, 2, 2),
      to: DateTime(2026, 2, 3),
      minDurationS: 10,
      lineage: 'r',
    );
    final cleared = s.copyWith(
      clearMode: true,
      clearFrom: true,
      clearTo: true,
      clearMinDuration: true,
      clearLineage: true,
    );
    expect(cleared.isFiltered, isFalse);
    expect(s.copyWith(q: 'a', gaps: true, sort: SessionSort.oldest).q, 'a');
    expect(s.copyWith(mode: 'drill').mode, 'drill');
    expect(s.copyWith(group: SessionGroup.week).group, SessionGroup.week);
  });
}
