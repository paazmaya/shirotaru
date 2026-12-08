import 'dart:typed_data';

import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:shirotaru_bridge/shirotaru_bridge.dart' as core;

/// The Rust core as the app sees it. Everything the UI needs from
/// `shirotaru-fusion` goes through here, so tests replace it with a fake
/// (plan.md §15.12).
abstract interface class RustBridge {
  /// Versions of the loaded core; `null` when it could not be loaded.
  core.CoreVersions? get versions;

  /// A live session for one connection.
  core.LiveSessionHandle newLiveSession({
    String? calibrationJson,
    core.LiveMode mode = const core.LiveMode.free(),
    int longPressMs = 600,
  });

  /// Opens a stored or imported session and fuses it once.
  Future<SessionAnalysis> openSession({
    required String sessionId,
    required Uint8List bytes,
    String? metaJson,
  });

  /// Reads a CSV or ZIP and reports what it holds.
  Future<core.ImportedSession> importSession({
    required Uint8List bytes,
    String? metaJson,
    required String newUuid,
  });

  /// Scans an `.sbo` file for crash recovery.
  Future<core.SboScanInfo> scanSbo(Uint8List bytes);
}

/// A fused session, as the screens read it. The calls are synchronous and
/// cheap (the arrays already exist); tests replace the whole thing with a
/// synthetic one.
abstract interface class SessionAnalysis {
  /// The overview numbers.
  core.SessionSummary summary();

  /// The pose and its numbers at [tS] seconds since session-zero.
  core.PoseSnapshot poseAt(double tS);

  /// The tip trail, simplified to at most [maxPoints] points.
  core.TrailData trail(int maxPoints);

  /// Downsampled series for the window `[fromS, toS]`.
  List<core.ChartSeriesData> series({
    required List<String> keys,
    required core.FrameDto frame,
    required double fromS,
    required double toS,
    required int maxPoints,
  });

  /// Targets of the error series.
  void setTarget(core.DrillConfig target);

  /// Builds the ZIP or CSV for sharing.
  core.ExportedFile export(core.ExportFormat format, core.ExportMeta meta);

  /// Frees the native data.
  void dispose();
}

/// [SessionAnalysis] over the Rust handle.
class FrbSessionAnalysis implements SessionAnalysis {
  /// Wraps [handle].
  FrbSessionAnalysis(this._handle);

  final core.AnalyzedSessionHandle _handle;

  @override
  core.SessionSummary summary() => _handle.summary();

  @override
  core.PoseSnapshot poseAt(double tS) => _handle.queryPoseAt(tS: tS);

  @override
  core.TrailData trail(int maxPoints) =>
      _handle.queryTrail(maxPoints: maxPoints);

  @override
  List<core.ChartSeriesData> series({
    required List<String> keys,
    required core.FrameDto frame,
    required double fromS,
    required double toS,
    required int maxPoints,
  }) => _handle.querySeriesWindow(
    keys: keys,
    frame: frame,
    fromS: fromS,
    toS: toS,
    maxPoints: maxPoints,
  );

  @override
  void setTarget(core.DrillConfig target) => _handle.setTarget(target: target);

  @override
  core.ExportedFile export(core.ExportFormat format, core.ExportMeta meta) =>
      _handle.exportSession(format: format, meta: meta);

  @override
  void dispose() => _handle.dispose();
}

/// The real bridge over `flutter_rust_bridge`.
class FrbRustBridge implements RustBridge {
  /// Creates the bridge; [versions] is read once the library is loaded.
  FrbRustBridge(this.versions);

  @override
  final core.CoreVersions? versions;

  @override
  core.LiveSessionHandle newLiveSession({
    String? calibrationJson,
    core.LiveMode mode = const core.LiveMode.free(),
    int longPressMs = 600,
  }) => core.LiveSessionHandle(
    calibrationJson: calibrationJson,
    mode: mode,
    longPressMs: longPressMs,
  );

  @override
  Future<SessionAnalysis> openSession({
    required String sessionId,
    required Uint8List bytes,
    String? metaJson,
  }) async => FrbSessionAnalysis(
    await core.openSession(
      sessionId: sessionId,
      bytes: bytes,
      metaJson: metaJson,
    ),
  );

  @override
  Future<core.ImportedSession> importSession({
    required Uint8List bytes,
    String? metaJson,
    required String newUuid,
  }) => core.importSession(bytes: bytes, metaJson: metaJson, newUuid: newUuid);

  @override
  Future<core.SboScanInfo> scanSbo(Uint8List bytes) =>
      core.scanSbo(bytes: bytes);
}

/// Loads the native library and returns the bridge. When the core cannot be
/// loaded the bridge still exists but reports no versions, and the app shows
/// an error where it needs the core instead of crashing at start-up.
Future<RustBridge> loadRustBridge({
  required void Function(String message, Object error) onFailure,
}) async {
  try {
    await core.RustLib.init();
    return FrbRustBridge(core.coreVersions());
  } on Object catch (e) {
    onFailure('The Rust core could not be loaded', e);
    return FrbRustBridge(null);
  }
}

/// The bridge; overridden at start-up and in tests.
final rustBridgeProvider = Provider<RustBridge>(
  (ref) => throw UnimplementedError('override rustBridgeProvider'),
);
