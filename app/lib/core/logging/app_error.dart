import 'package:shirotaru_bridge/shirotaru_bridge.dart';

/// Every failure the UI can show, mapped to a localised, actionable state
/// (plan.md §15.12).
sealed class AppError implements Exception {
  const AppError();

  /// A short English description for the diagnostics log.
  String get description;

  @override
  String toString() => description;

  /// Wraps whatever was thrown.
  static AppError from(Object error) {
    if (error is AppError) return error;
    if (error is BridgeError) return BridgeFailure(error);
    return StorageError(error.toString());
  }
}

/// The Bluetooth layer failed (slice 3).
final class BleError extends AppError {
  /// Creates the error.
  const BleError(this.reason);

  /// What failed.
  final String reason;

  @override
  String get description => 'Bluetooth: $reason';
}

/// The gateway speaks another protocol major version: update the firmware.
final class ProtocolVersionMismatch extends AppError {
  /// Creates the error.
  const ProtocolVersionMismatch({required this.found, required this.expected});

  /// Major version of the stick.
  final int found;

  /// Major version of this app.
  final int expected;

  @override
  String get description =>
      'Protocol major $found is not supported (expected $expected)';
}

/// A call into the Rust core failed.
final class BridgeFailure extends AppError {
  /// Creates the error.
  const BridgeFailure(this.error);

  /// What the core said.
  final BridgeError error;

  @override
  String get description => 'Core: $error';
}

/// Reading or writing the database or a session file failed.
final class StorageError extends AppError {
  /// Creates the error.
  const StorageError(this.reason);

  /// What failed.
  final String reason;

  @override
  String get description => 'Storage: $reason';
}

/// A file could not be imported.
final class ImportError extends AppError {
  /// Creates the error.
  const ImportError(this.reason, {this.line});

  /// What was wrong.
  final String reason;

  /// Line of a malformed CSV row, when known.
  final int? line;

  @override
  String get description =>
      'Import: $reason${line == null ? '' : ' (line $line)'}';
}
