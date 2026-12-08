import 'dart:collection';

import 'package:flutter/foundation.dart';

/// Severity of a log entry.
enum LogLevel {
  /// Detail for debugging.
  debug,

  /// Normal events.
  info,

  /// Something unexpected that the app handled.
  warning,

  /// A failure.
  error,
}

/// One entry of the in-app log.
@immutable
class LogEntry {
  /// Creates an entry.
  const LogEntry({
    required this.time,
    required this.level,
    required this.subsystem,
    required this.message,
    this.error,
  });

  /// When it happened.
  final DateTime time;

  /// Severity.
  final LogLevel level;

  /// `ble`, `bridge`, `storage`, …
  final String subsystem;

  /// What happened.
  final String message;

  /// The error, if any.
  final Object? error;

  @override
  String toString() =>
      '${time.toIso8601String()} ${level.name.toUpperCase()} $subsystem: '
      '$message${error == null ? '' : ' ($error)'}';
}

/// An in-memory ring buffer of the last 500 entries (plan.md §15.12). It backs
/// "Copy diagnostics"; nothing is written to disk or sent anywhere.
class DiagnosticsLog extends ChangeNotifier {
  /// Creates a log keeping at most [capacity] entries.
  DiagnosticsLog({this.capacity = 500, DateTime Function()? clock})
    : _clock = clock ?? DateTime.now;

  /// Most entries kept.
  final int capacity;
  final DateTime Function() _clock;
  final Queue<LogEntry> _entries = Queue<LogEntry>();

  /// The entries, oldest first.
  List<LogEntry> get entries => List.unmodifiable(_entries);

  /// Adds an entry, dropping the oldest when full.
  void add(LogLevel level, String subsystem, String message, [Object? error]) {
    _entries.addLast(
      LogEntry(
        time: _clock(),
        level: level,
        subsystem: subsystem,
        message: message,
        error: error,
      ),
    );
    while (_entries.length > capacity) {
      _entries.removeFirst();
    }
    notifyListeners();
  }

  /// Shorthand for [LogLevel.info].
  void info(String subsystem, String message) =>
      add(LogLevel.info, subsystem, message);

  /// Shorthand for [LogLevel.warning].
  void warning(String subsystem, String message, [Object? error]) =>
      add(LogLevel.warning, subsystem, message, error);

  /// Shorthand for [LogLevel.error].
  void error(String subsystem, String message, [Object? error]) =>
      add(LogLevel.error, subsystem, message, error);

  /// The whole log as text, for "Copy diagnostics".
  String dump() => _entries.map((e) => e.toString()).join('\n');

  /// Empties the log.
  void clear() {
    _entries.clear();
    notifyListeners();
  }
}
