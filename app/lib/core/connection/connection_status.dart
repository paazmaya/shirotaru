import 'package:flutter_riverpod/flutter_riverpod.dart';

/// The connection state machine of plan.md Phase 3. The shell already shows
/// every state; the BLE controller that drives it arrives with the next slice.
enum ConnectionState {
  /// No stick.
  disconnected,

  /// Looking for the stick.
  scanning,

  /// Opening the link.
  connecting,

  /// Reading `DeviceInfo` and checking versions.
  handshake,

  /// Reading `Config` and claiming ownership.
  claiming,

  /// Streaming.
  connected,

  /// The link stalled, or in `paired` the follower is missing.
  degraded,

  /// Trying again after a loss.
  reconnecting,
}

/// What the status strip shows.
class ConnectionStatus {
  /// Creates a status.
  const ConnectionStatus({
    this.state = ConnectionState.disconnected,
    this.batteryPct,
    this.headingMagnetic,
  });

  /// Connection state.
  final ConnectionState state;

  /// Battery, percent; `null` when unknown or not fitted.
  final int? batteryPct;

  /// Heading source: `true` magnetic, `false` gyro only, `null` unknown.
  final bool? headingMagnetic;
}

/// The current connection. Overridden by the BLE layer; until then the stick
/// is never connected.
final connectionStatusProvider = Provider<ConnectionStatus>(
  (ref) => const ConnectionStatus(),
);

/// A recording in progress, for the pinned bar (plan.md §15.2).
class RecordingStatus {
  /// Creates a status.
  const RecordingStatus({required this.elapsed, required this.mode});

  /// Time recorded so far.
  final Duration elapsed;

  /// `free`, `drill` or `follow`.
  final String mode;
}

/// The recording in progress, or `null`.
final recordingStatusProvider = Provider<RecordingStatus?>((ref) => null);
