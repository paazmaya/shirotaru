import 'dart:convert';

import 'package:fake_async/fake_async.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:shirotaru_app/core/storage/preferences.dart';

void main() {
  group('AppPrefs', () {
    test('has the documented defaults', () {
      const p = AppPrefs.defaults;
      expect(p.get(Prefs.marginPct), 50);
      expect(p.get(Prefs.autoSessionZero), isTrue);
      expect(p.get(Prefs.tipsMode), 'combined');
      expect(p.get(Prefs.longPressMs), 600);
      expect(p.get(Prefs.theme), 'system');
      expect(p.get(Prefs.lastRoute), '');
      expect(p.get(Prefs.dismissedHints), isEmpty);
    });

    test('round-trips every kind of value through JSON', () {
      final p = AppPrefs.defaults
          .set(Prefs.marginPct, 20)
          .set(Prefs.cueVolume, 0.25)
          .set(Prefs.theme, 'dark')
          .set(Prefs.autoReconnect, false)
          .set(Prefs.dismissedHints, ['live-hint'])
          .set(Prefs.sessionFilters, {'q': 'morning', 'mode': 'drill'})
          .set(Prefs.paneSplit, 0.4);
      final json = jsonDecode(jsonEncode(p.toJson())) as Map<String, Object?>;
      expect(json['v'], prefsVersion);
      expect(AppPrefs.fromJson(json), p);
    });

    test('an integer where a number is expected is accepted', () {
      final p = AppPrefs.fromJson({'v': 1, 'cueVolume': 1});
      expect(p.get(Prefs.cueVolume), 1.0);
    });

    test('invalid values fall back to the default and are reported', () {
      final bad = <String>[];
      final p = AppPrefs.fromJson({
        'v': 1,
        'marginPct': 500,
        'theme': 'neon',
        'cueVolume': 'loud',
        'dismissedHints': [1, 2],
        'sessionFilters': {'q': 3},
        'autoReconnect': 'yes',
        'language': 'fi',
      }, onInvalid: bad.add);
      expect(p.get(Prefs.marginPct), 50);
      expect(p.get(Prefs.theme), 'system');
      expect(p.get(Prefs.cueVolume), 0.7);
      expect(p.get(Prefs.dismissedHints), isEmpty);
      expect(p.get(Prefs.sessionFilters), isEmpty);
      expect(p.get(Prefs.autoReconnect), isTrue);
      expect(p.get(Prefs.language), 'fi', reason: 'valid values survive');
      expect(
        bad,
        unorderedEquals([
          'marginPct',
          'theme',
          'cueVolume',
          'dismissedHints',
          'sessionFilters',
          'autoReconnect',
        ]),
      );
    });

    test('unknown keys are dropped', () {
      final p = AppPrefs.fromJson({'v': 1, 'futureThing': 3});
      expect(p.toJson().keys, ['v']);
    });

    test('numbers are range checked', () {
      expect(numberIn(0, 1)(2), isNull);
      expect(numberIn(0, 1)(double.nan), isNull);
      expect(numberIn(0, 1)('x'), isNull);
      expect(intIn(1, 3)(2.5), isNull);
      expect(intIn(1, 3)(0), isNull);
      expect(oneOf(['a'])('b'), isNull);
    });

    test('resetWhere resets settings or UI state, not both', () {
      final p = AppPrefs.defaults
          .set(Prefs.theme, 'dark')
          .set(Prefs.lastRoute, '/sessions?q=x')
          .set(Prefs.welcomeDone, true);
      final settingsReset = p.resetWhere((k) => !k.uiState);
      expect(settingsReset.get(Prefs.theme), 'system');
      expect(settingsReset.get(Prefs.lastRoute), '/sessions?q=x');
      final uiReset = p.resetWhere((k) => k.uiState);
      expect(uiReset.get(Prefs.theme), 'dark');
      expect(uiReset.get(Prefs.lastRoute), '');
      expect(uiReset.get(Prefs.welcomeDone), isFalse);
    });

    test('equal documents are equal and hash alike', () {
      final a = AppPrefs.defaults.set(Prefs.marginPct, 30);
      final b = AppPrefs.defaults.set(Prefs.marginPct, 30);
      expect(a, b);
      expect(a.hashCode, b.hashCode);
      expect(a == AppPrefs.defaults, isFalse);
    });
  });

  group('loadPrefs', () {
    test('a missing document gives the defaults', () {
      expect(loadPrefs(MemoryPreferencesStore()), AppPrefs.defaults);
    });

    test('a damaged or foreign document never throws', () {
      final problems = <String>[];
      expect(
        loadPrefs(MemoryPreferencesStore('{not json'), onProblem: problems.add),
        AppPrefs.defaults,
      );
      expect(
        loadPrefs(MemoryPreferencesStore('[1,2]'), onProblem: problems.add),
        AppPrefs.defaults,
      );
      expect(problems, hasLength(2));
    });

    test('a stored document is read back', () {
      final store = MemoryPreferencesStore(
        jsonEncode({'v': 1, 'theme': 'dark', 'marginPct': 999}),
      );
      final problems = <String>[];
      final p = loadPrefs(store, onProblem: problems.add);
      expect(p.get(Prefs.theme), 'dark');
      expect(p.get(Prefs.marginPct), 50);
      expect(problems.single, contains('marginPct'));
    });
  });

  group('PrefsPersister', () {
    test('writes once after a quiet time, with the last value', () {
      fakeAsync((async) {
        final store = MemoryPreferencesStore();
        final persister = PrefsPersister(store);
        persister.schedule(AppPrefs.defaults.set(Prefs.marginPct, 40));
        async.elapse(const Duration(milliseconds: 200));
        persister.schedule(AppPrefs.defaults.set(Prefs.marginPct, 30));
        async.elapse(const Duration(milliseconds: 200));
        expect(store.writes, 0, reason: 'still inside the quiet time');
        async.elapse(const Duration(milliseconds: 200));
        expect(store.writes, 1);
        expect(loadPrefs(store).get(Prefs.marginPct), 30);
        expect(persister.hasPending, isFalse);
      });
    });

    test(
      'flush writes at once and does nothing when nothing is pending',
      () async {
        final store = MemoryPreferencesStore();
        final persister = PrefsPersister(store);
        await persister.flush();
        expect(store.writes, 0);
        persister.schedule(AppPrefs.defaults.set(Prefs.theme, 'light'));
        expect(persister.hasPending, isTrue);
        await persister.flush();
        expect(store.writes, 1);
        persister.dispose();
      },
    );
  });

  test('migration keeps a version-1 document unchanged', () {
    final doc = <String, Object?>{'v': 1, 'theme': 'dark'};
    expect(migratePrefs(doc), doc);
  });
}
