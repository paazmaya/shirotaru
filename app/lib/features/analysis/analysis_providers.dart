import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:shirotaru_bridge/shirotaru_bridge.dart' as core;

import '../../core/bridge/rust_bridge.dart';
import '../../core/storage/providers.dart';

/// A session opened for analysis: fused once, read many times.
class OpenedSession {
  /// Creates the holder.
  OpenedSession({required this.id, required this.analysis})
    : summary = analysis.summary(),
      trail = analysis.trail(1500);

  /// The session's UUID.
  final String id;

  /// The fused session.
  final SessionAnalysis analysis;

  /// The overview numbers.
  final core.SessionSummary summary;

  /// The decimated tip trail, which also gives the time span.
  final core.TrailData trail;

  /// First fused sample, seconds since session-zero.
  double get startS => trail.tS.isEmpty ? 0 : trail.tS.first;

  /// Last fused sample, seconds since session-zero.
  double get endS => trail.tS.isEmpty ? 0 : trail.tS.last;

  /// There is something to show.
  bool get hasData => trail.tS.length >= 2 && endS > startS;

  /// Whether [t] lies in a declared gap.
  bool inGap(double t) {
    final g = summary.gaps;
    for (var i = 0; i + 1 < g.length; i += 2) {
      if (t >= g[i] && t <= g[i + 1]) return true;
    }
    return false;
  }
}

/// Opens the session with the given id; `null` when its file is not here.
/// Held while any screen watches it, so switching tabs does not fuse again.
final openedSessionProvider = FutureProvider.autoDispose
    .family<OpenedSession?, String>((ref, id) async {
      final repo = ref.read(sessionRepositoryProvider);
      final session = await repo.get(id);
      if (session == null) return null;
      final raw = await repo.readRaw(session);
      if (raw == null) return null;
      final analysis = await ref
          .read(rustBridgeProvider)
          .openSession(sessionId: id, bytes: raw);
      ref.onDispose(analysis.dispose);
      return OpenedSession(id: id, analysis: analysis);
    });

/// The shared time cursor of a session: the replay and the chart move it and
/// follow it (plan.md §15.7.5). Seconds since session-zero.
final cursorProvider = NotifierProvider.autoDispose
    .family<CursorNotifier, double, String>(CursorNotifier.new);

/// Holder of the cursor.
class CursorNotifier extends Notifier<double> {
  /// Creates the notifier for the session [id].
  CursorNotifier(this.id);

  /// The session.
  final String id;

  @override
  double build() => 0;

  /// Moves the cursor.
  void set(double t) => state = t;
}
