import 'dart:async';
import 'dart:convert';

import 'package:flutter/foundation.dart';
import 'package:shared_preferences/shared_preferences.dart';

/// One typed entry of the preferences document.
@immutable
class PrefKey<T> {
  /// Creates a key. [parse] turns a decoded JSON value into a [T], or `null`
  /// when it is not usable (the default is used and the problem is logged).
  const PrefKey(
    this.name,
    this.defaultValue, {
    this.uiState = false,
    this.parse,
  });

  /// Name in the JSON document.
  final String name;

  /// Used when the value is missing or invalid.
  final T defaultValue;

  /// Global UI state (last route, filters) rather than a setting; the two
  /// reset actions in Settings › Data treat them differently.
  final bool uiState;

  /// Turns a decoded JSON value into a [T], or `null` when it is unusable.
  final T? Function(Object? raw)? parse;

  /// The usable value of a decoded JSON entry, or `null`.
  T? read(Object? raw) {
    final parse = this.parse;
    if (parse != null) return parse(raw);
    if (raw is T) return raw;
    if (T == double && raw is int) return raw.toDouble() as T;
    return null;
  }
}

/// Parses `raw` as one of [allowed].
T? Function(Object?) oneOf<T>(List<T> allowed) =>
    (raw) => allowed.contains(raw) ? raw as T : null;

/// Parses a number within a range.
double? Function(Object?) numberIn(double min, double max) => (raw) {
  if (raw is! num) return null;
  final v = raw.toDouble();
  return v.isFinite && v >= min && v <= max ? v : null;
};

/// Parses an integer within a range.
int? Function(Object?) intIn(int min, int max) => (raw) {
  if (raw is! int) return null;
  return raw >= min && raw <= max ? raw : null;
};

List<String>? _stringList(Object? raw) =>
    raw is List && raw.every((e) => e is String) ? raw.cast<String>() : null;

Map<String, String>? _stringMap(Object? raw) =>
    raw is Map && raw.values.every((e) => e is String)
    ? raw.map((k, v) => MapEntry(k.toString(), v as String))
    : null;

/// Every remembered setting and piece of global UI state (plan.md §15.4).
abstract final class Prefs {
  // ---- Training
  /// Default error margin as a percentage of 45°.
  static final marginPct = PrefKey<int>('marginPct', 50, parse: intIn(1, 100));

  /// Cue volume, 0–1.
  static final cueVolume = PrefKey<double>(
    'cueVolume',
    0.7,
    parse: numberIn(0, 1),
  );

  /// Cue pitch, Hz.
  static final cuePitchHz = PrefKey<int>(
    'cuePitchHz',
    720,
    parse: intIn(400, 1200),
  );

  /// Shortest beep interval, ms.
  static final minCueMs = PrefKey<int>(
    'minCueMs',
    250,
    parse: intIn(100, 1000),
  );

  // ---- Stick
  /// Reconnect to the remembered stick on start.
  static final autoReconnect = PrefKey<bool>('autoReconnect', true);

  /// Remembered gateway address.
  static final rememberedGateway = PrefKey<String>('rememberedGateway', '');

  /// Battery warning threshold, percent.
  static final batteryWarnPct = PrefKey<int>(
    'batteryWarnPct',
    15,
    parse: intIn(5, 50),
  );

  /// `auto` or `off`.
  static final magAssist = PrefKey<String>(
    'magAssist',
    'auto',
    parse: oneOf(['auto', 'off']),
  );

  /// 0 (tolerant) to 1 (sensitive).
  static final magSensitivity = PrefKey<double>(
    'magSensitivity',
    0.5,
    parse: numberIn(0, 1),
  );

  /// Zero after about 2 s of stillness.
  static final autoSessionZero = PrefKey<bool>('autoSessionZero', true);

  /// Long-press threshold, ms.
  static final longPressMs = PrefKey<int>(
    'longPressMs',
    600,
    parse: intIn(300, 2000),
  );

  // ---- Audio
  /// Warning-clip volume, 0–1.
  static final clipVolume = PrefKey<double>(
    'clipVolume',
    0.9,
    parse: numberIn(0, 1),
  );

  // ---- Display
  /// `system`, `light` or `dark`.
  static final theme = PrefKey<String>(
    'theme',
    'system',
    parse: oneOf(['system', 'light', 'dark']),
  );

  /// Keep the screen on while Live is visible.
  static final keepAwake = PrefKey<bool>('keepAwake', true);

  /// `system`, `on` or `off`.
  static final reduceMotion = PrefKey<String>(
    'reduceMotion',
    'system',
    parse: oneOf(['system', 'on', 'off']),
  );

  /// `low`, `medium` or `high`.
  static final detail3d = PrefKey<String>(
    'detail3d',
    'medium',
    parse: oneOf(['low', 'medium', 'high']),
  );

  // ---- Units
  /// `deg` or `rad`.
  static final unitAngle = PrefKey<String>(
    'unitAngle',
    'deg',
    parse: oneOf(['deg', 'rad']),
  );

  /// `mps2` or `g`.
  static final unitAccel = PrefKey<String>(
    'unitAccel',
    'mps2',
    parse: oneOf(['mps2', 'g']),
  );

  /// `dps` or `radps`.
  static final unitRate = PrefKey<String>(
    'unitRate',
    'dps',
    parse: oneOf(['dps', 'radps']),
  );

  /// `ut` or `gauss`.
  static final unitField = PrefKey<String>(
    'unitField',
    'ut',
    parse: oneOf(['ut', 'gauss']),
  );

  // ---- Charts
  /// `combined`, `separate` or `both`.
  static final tipsMode = PrefKey<String>(
    'tipsMode',
    'combined',
    parse: oneOf(['combined', 'separate', 'both']),
  );

  /// `room` or `body`.
  static final chartFrame = PrefKey<String>(
    'chartFrame',
    'room',
    parse: oneOf(['room', 'body']),
  );

  // ---- Language and data
  /// `system`, `en`, `fi` or `ja`.
  static final language = PrefKey<String>(
    'language',
    'system',
    parse: oneOf(['system', 'en', 'fi', 'ja']),
  );

  /// `zip` or `csv`.
  static final exportFormat = PrefKey<String>(
    'exportFormat',
    'zip',
    parse: oneOf(['zip', 'csv']),
  );

  // ---- Global UI state
  /// The route to reopen.
  static final lastRoute = PrefKey<String>('lastRoute', '', uiState: true);

  /// The first-run flow was finished or skipped.
  static final welcomeDone = PrefKey<bool>('welcomeDone', false, uiState: true);

  /// Hints the user dismissed.
  static final dismissedHints = PrefKey<List<String>>(
    'dismissedHints',
    const <String>[],
    uiState: true,
    parse: _stringList,
  );

  /// The navigation rail shows labels.
  static final railExpanded = PrefKey<bool>(
    'railExpanded',
    false,
    uiState: true,
  );

  /// Sessions list filters, sort and grouping as query parameters.
  static final sessionFilters = PrefKey<Map<String, String>>(
    'sessionFilters',
    const <String, String>{},
    uiState: true,
    parse: _stringMap,
  );

  /// Share of the width of the list pane on wide layouts, 0.2–0.6.
  static final paneSplit = PrefKey<double>(
    'paneSplit',
    0.35,
    uiState: true,
    parse: numberIn(0.2, 0.6),
  );

  /// Every key, for validation and the reset actions.
  static final all = <PrefKey<Object?>>[
    marginPct,
    cueVolume,
    cuePitchHz,
    minCueMs,
    autoReconnect,
    rememberedGateway,
    batteryWarnPct,
    magAssist,
    magSensitivity,
    autoSessionZero,
    longPressMs,
    clipVolume,
    theme,
    keepAwake,
    reduceMotion,
    detail3d,
    unitAngle,
    unitAccel,
    unitRate,
    unitField,
    tipsMode,
    chartFrame,
    language,
    exportFormat,
    lastRoute,
    welcomeDone,
    dismissedHints,
    railExpanded,
    sessionFilters,
    paneSplit,
  ];
}

/// Current version of the preferences document.
const int prefsVersion = 1;

/// The whole document: a value per [PrefKey], defaults where nothing is set.
@immutable
class AppPrefs {
  const AppPrefs._(this._values);

  /// Everything at its default.
  static const AppPrefs defaults = AppPrefs._({});

  final Map<String, Object?> _values;

  /// The value of [key].
  T get<T>(PrefKey<T> key) {
    final v = _values[key.name];
    return v is T ? v : key.defaultValue;
  }

  /// A copy with [key] set to [value].
  AppPrefs set<T>(PrefKey<T> key, T value) =>
      AppPrefs._({..._values, key.name: value});

  /// A copy with every key for which [test] holds back at its default.
  AppPrefs resetWhere(bool Function(PrefKey<Object?> key) test) {
    final next = {..._values};
    for (final k in Prefs.all.where(test)) {
      next.remove(k.name);
    }
    return AppPrefs._(next);
  }

  /// Reads a decoded document. Unknown keys are dropped; invalid values fall
  /// back to the default and are reported through [onInvalid].
  factory AppPrefs.fromJson(
    Map<String, Object?> json, {
    void Function(String key)? onInvalid,
  }) {
    final migrated = migratePrefs(json);
    final values = <String, Object?>{};
    for (final key in Prefs.all) {
      if (!migrated.containsKey(key.name)) continue;
      final v = key.read(migrated[key.name]);
      if (v == null) {
        onInvalid?.call(key.name);
      } else if (v != key.defaultValue) {
        values[key.name] = v;
      }
    }
    return AppPrefs._(values);
  }

  /// The document, with its version.
  Map<String, Object?> toJson() => {'v': prefsVersion, ..._values};

  @override
  bool operator ==(Object other) =>
      other is AppPrefs && _deepEquals(_values, other._values);

  @override
  int get hashCode => _canonical(_values).hashCode;
}

/// Equality that looks inside lists and maps.
bool _deepEquals(Object? a, Object? b) {
  if (a is Map && b is Map) {
    return a.length == b.length &&
        a.keys.every((k) => b.containsKey(k) && _deepEquals(a[k], b[k]));
  }
  if (a is List && b is List) {
    return a.length == b.length &&
        List.generate(a.length, (i) => _deepEquals(a[i], b[i])).every((e) => e);
  }
  return a == b;
}

/// A stable text form for hashing: map keys in sorted order.
String _canonical(Object? v) {
  if (v is Map) {
    final keys = v.keys.map((k) => k.toString()).toList()..sort();
    return '{${keys.map((k) => '$k:${_canonical(v[k])}').join(',')}}';
  }
  if (v is List) return '[${v.map(_canonical).join(',')}]';
  return '$v';
}

/// Brings an older document to [prefsVersion]. Version 1 is the first, so a
/// missing or older number is read as it is.
Map<String, Object?> migratePrefs(Map<String, Object?> json) => json;

/// Where the document lives.
abstract interface class PreferencesStore {
  /// The stored document text, or `null`.
  String? read();

  /// Replaces the stored document.
  Future<void> write(String json);
}

/// [PreferencesStore] over `shared_preferences`.
class SharedPreferencesStore implements PreferencesStore {
  /// Creates the store.
  SharedPreferencesStore(this._prefs);

  static const _key = 'shirotaru.prefs';
  final SharedPreferences _prefs;

  @override
  String? read() => _prefs.getString(_key);

  @override
  Future<void> write(String json) => _prefs.setString(_key, json);
}

/// A store that keeps the text in memory, for tests.
class MemoryPreferencesStore implements PreferencesStore {
  /// Creates the store, optionally with an existing document.
  MemoryPreferencesStore([this.text]);

  /// The stored text.
  String? text;

  /// Number of writes so far.
  int writes = 0;

  @override
  String? read() => text;

  @override
  Future<void> write(String json) async {
    text = json;
    writes++;
  }
}

/// Loads the document, tolerating anything: a missing, damaged or foreign
/// document gives the defaults and never throws.
AppPrefs loadPrefs(PreferencesStore store, {void Function(String)? onProblem}) {
  final text = store.read();
  if (text == null) return AppPrefs.defaults;
  try {
    final decoded = jsonDecode(text);
    if (decoded is! Map<String, Object?>) {
      onProblem?.call('preferences document is not an object');
      return AppPrefs.defaults;
    }
    return AppPrefs.fromJson(
      decoded,
      onInvalid: (k) =>
          onProblem?.call('invalid preference "$k", using default'),
    );
  } on FormatException catch (e) {
    onProblem?.call('preferences document is damaged: ${e.message}');
    return AppPrefs.defaults;
  }
}

/// Write-through, debounced persistence of [AppPrefs] (plan.md §15.4).
class PrefsPersister {
  /// Creates the persister.
  PrefsPersister(this._store, {this.delay = const Duration(milliseconds: 300)});

  final PreferencesStore _store;

  /// Quiet time before a write.
  final Duration delay;
  Timer? _timer;
  AppPrefs? _pending;

  /// Schedules a write of [prefs].
  void schedule(AppPrefs prefs) {
    _pending = prefs;
    _timer?.cancel();
    _timer = Timer(delay, () => unawaited(flush()));
  }

  /// Writes now if anything is pending (app paused, tests).
  Future<void> flush() async {
    _timer?.cancel();
    final p = _pending;
    if (p == null) return;
    _pending = null;
    await _store.write(jsonEncode(p.toJson()));
  }

  /// Whether a write is waiting.
  bool get hasPending => _pending != null;

  /// Stops the timer.
  void dispose() => _timer?.cancel();
}
