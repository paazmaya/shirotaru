import 'dart:async';

import 'package:flutter/material.dart';
import 'package:flutter/scheduler.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:shirotaru_bridge/shirotaru_bridge.dart' as core;
import 'package:shirotaru_ui/shirotaru_ui.dart';

import '../../core/l10n/generated/app_localizations.dart';
import '../../core/storage/preferences.dart';
import '../../core/storage/providers.dart';
import '../../core/units.dart';
import '../../widgets/stick_3d_view.dart';
import '../../widgets/time_scrubber.dart';
import '../analysis/analysis_providers.dart';
import 'camera.dart';

/// The Replay tab: the 3D stick with its approximate tip trail and a scrubbable
/// timeline (plan.md §15.7.3).
class ReplayView extends ConsumerStatefulWidget {
  /// Creates the view for the session [sessionId].
  const ReplayView({super.key, required this.sessionId});

  /// The session.
  final String sessionId;

  @override
  ConsumerState<ReplayView> createState() => _ReplayViewState();
}

class _ReplayViewState extends ConsumerState<ReplayView>
    with SingleTickerProviderStateMixin {
  CameraPreset _preset = CameraPreset.free;
  double _azimuth = 150;
  double _elevation = 20;
  bool _playing = false;
  double _speed = 1;
  late final Ticker _ticker;
  Duration _last = Duration.zero;

  @override
  void initState() {
    super.initState();
    _ticker = createTicker(_onTick);
  }

  @override
  void dispose() {
    _ticker.dispose();
    super.dispose();
  }

  OpenedSession? get _opened =>
      ref.read(openedSessionProvider(widget.sessionId)).value;

  void _onTick(Duration elapsed) {
    final session = _opened;
    if (session == null) return;
    final dt = (elapsed - _last).inMicroseconds / 1e6;
    _last = elapsed;
    final cursor = ref.read(cursorProvider(widget.sessionId));
    final next = cursor + dt * _speed;
    if (next >= session.endS) {
      ref.read(cursorProvider(widget.sessionId).notifier).set(session.endS);
      _setPlaying(false);
    } else {
      ref.read(cursorProvider(widget.sessionId).notifier).set(next);
    }
  }

  void _setPlaying(bool playing) {
    if (playing == _playing) return;
    setState(() => _playing = playing);
    if (playing) {
      final session = _opened;
      // Starting at the end plays from the beginning again.
      if (session != null &&
          ref.read(cursorProvider(widget.sessionId)) >= session.endS) {
        ref.read(cursorProvider(widget.sessionId).notifier).set(session.startS);
      }
      _last = Duration.zero;
      unawaited(_ticker.start());
    } else {
      _ticker.stop();
    }
  }

  void _orbit(double dAzimuth, double dElevation) => setState(() {
    if (_preset != CameraPreset.free) {
      final c = OrbitCamera.preset(_preset);
      _azimuth = c.azimuthDeg;
      _elevation = c.elevationDeg;
      _preset = CameraPreset.free;
    }
    _azimuth += dAzimuth;
    _elevation = (_elevation + dElevation).clamp(-89.0, 89.0);
  });

  OrbitCamera get _camera => _preset == CameraPreset.free
      ? OrbitCamera(azimuthDeg: _azimuth, elevationDeg: _elevation)
      : OrbitCamera.preset(_preset);

  @override
  Widget build(BuildContext context) {
    final l10n = AppLocalizations.of(context);
    final opened = ref.watch(openedSessionProvider(widget.sessionId));
    return opened.when(
      loading: () => LoadingState(label: l10n.loading),
      error: (e, _) => ErrorState(
        title: l10n.errorGenericTitle,
        message: l10n.errorGenericMessage,
        actionLabel: l10n.actionRetry,
        onAction: () => ref.invalidate(openedSessionProvider(widget.sessionId)),
      ),
      data: (session) {
        if (session == null || !session.hasData) {
          return EmptyState(
            icon: Icons.view_in_ar_outlined,
            title: l10n.replayNoData,
            message: l10n.notOnDeviceMessage,
          );
        }
        return _Loaded(
          session: session,
          camera: _camera,
          preset: _preset,
          playing: _playing,
          speed: _speed,
          onOrbit: _orbit,
          onPreset: (p) => setState(() {
            if (p == CameraPreset.free) {
              final c = _camera;
              _azimuth = c.azimuthDeg;
              _elevation = c.elevationDeg;
            }
            _preset = p;
          }),
          onPlayPause: () => _setPlaying(!_playing),
          onSpeed: (s) => setState(() => _speed = s),
        );
      },
    );
  }
}

class _Loaded extends ConsumerWidget {
  const _Loaded({
    required this.session,
    required this.camera,
    required this.preset,
    required this.playing,
    required this.speed,
    required this.onOrbit,
    required this.onPreset,
    required this.onPlayPause,
    required this.onSpeed,
  });

  final OpenedSession session;
  final OrbitCamera camera;
  final CameraPreset preset;
  final bool playing;
  final double speed;
  final void Function(double, double) onOrbit;
  final ValueChanged<CameraPreset> onPreset;
  final VoidCallback onPlayPause;
  final ValueChanged<double> onSpeed;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final l10n = AppLocalizations.of(context);
    final tokens = ShirotaruTokens.of(context);
    final prefs = ref.watch(prefsProvider);
    final units = Units.of(prefs);
    final locale = Localizations.localeOf(context).toString();
    final cursor = ref
        .watch(cursorProvider(session.id))
        .clamp(session.startS, session.endS);
    final pose = session.analysis.poseAt(cursor);
    final p = pose.pose;
    String deg(double v) => units.format(v, 'deg', locale: locale);
    final label = p == null
        ? l10n.replayNoPose
        : l10n.replayPoseLabel(
            deg(p.elevationDeg),
            deg(p.azimuthDeg),
            deg(p.rollDeg),
          );
    final points = switch (prefs.get(Prefs.detail3d)) {
      'low' => 200,
      'high' => 1500,
      _ => 600,
    };
    final view = Stick3DView(
      camera: camera,
      pose: pose,
      trail: session.trail,
      trailUntilS: cursor,
      trailPoints: points,
      semanticsLabel: label,
      onOrbit: onOrbit,
    );
    final readouts = _Readouts(pose: pose, units: units, locale: locale);
    final scrubber = TimeScrubber(
      startS: session.startS,
      endS: session.endS,
      valueS: cursor,
      playing: playing,
      speed: speed,
      gaps: session.summary.gaps,
      events: session.summary.events,
      onSeek: (t) => ref.read(cursorProvider(session.id).notifier).set(t),
      onPlayPause: onPlayPause,
      onSpeed: onSpeed,
    );
    final cameras = Wrap(
      spacing: 8,
      crossAxisAlignment: WrapCrossAlignment.center,
      children: [
        Text(l10n.replayCamera),
        for (final c in CameraPreset.values)
          ChoiceChip(
            label: Text(_cameraName(l10n, c)),
            selected: c == preset,
            onSelected: (_) => onPreset(c),
          ),
      ],
    );
    final caption = Padding(
      padding: const EdgeInsets.symmetric(horizontal: 16),
      child: Text(
        session.summary.approximate
            ? '${l10n.replayApproxTrail} · ${l10n.detailApproximate}'
            : l10n.replayApproxTrail,
        style: TextStyle(color: tokens.onSurfaceMuted),
      ),
    );
    final side = Row(
      children: [
        Expanded(
          child: Column(
            children: [
              Expanded(child: view),
              caption,
              scrubber,
            ],
          ),
        ),
        const VerticalDivider(width: 1),
        SizedBox(
          width: 320,
          child: ListView(
            padding: const EdgeInsets.all(16),
            children: [cameras, const SizedBox(height: 16), readouts],
          ),
        ),
      ],
    );
    // The stick gets most of the height; everything under it scrolls when
    // large text or a short window leaves too little room.
    final stacked = Column(
      children: [
        Expanded(flex: 3, child: view),
        Flexible(
          flex: 2,
          child: SingleChildScrollView(
            child: Column(
              mainAxisSize: MainAxisSize.min,
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                caption,
                scrubber,
                Padding(
                  padding: const EdgeInsets.symmetric(
                    horizontal: 16,
                    vertical: 4,
                  ),
                  child: cameras,
                ),
                Padding(
                  padding: const EdgeInsets.fromLTRB(16, 0, 16, 12),
                  child: readouts,
                ),
              ],
            ),
          ),
        ),
      ],
    );
    // The pane's width counts, not the window's: beside the session list the
    // replay gets only half of a wide window.
    return LayoutBuilder(
      builder: (context, c) => c.maxWidth >= 760 ? side : stacked,
    );
  }
}

String _cameraName(AppLocalizations l10n, CameraPreset c) => switch (c) {
  CameraPreset.front => l10n.replayCameraFront,
  CameraPreset.user => l10n.replayCameraUser,
  CameraPreset.side => l10n.replayCameraSide,
  CameraPreset.top => l10n.replayCameraTop,
  CameraPreset.free => l10n.replayCameraFree,
};

class _Readouts extends StatelessWidget {
  const _Readouts({
    required this.pose,
    required this.units,
    required this.locale,
  });

  final core.PoseSnapshot pose;
  final Units units;
  final String locale;

  @override
  Widget build(BuildContext context) {
    final l10n = AppLocalizations.of(context);
    final p = pose.pose;
    final e = pose.planeErrors;
    String deg(double v) => units.format(v, 'deg', locale: locale);
    Widget cell(String name, String value) => Semantics(
      label: '$name $value',
      excludeSemantics: true,
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Text(name, style: Theme.of(context).textTheme.labelMedium),
          Text(value, style: Theme.of(context).textTheme.titleMedium),
        ],
      ),
    );
    const none = '–';
    return Wrap(
      spacing: 24,
      runSpacing: 8,
      children: [
        cell(l10n.replayElevation, p == null ? none : deg(p.elevationDeg)),
        cell(l10n.replayAzimuth, p == null ? none : deg(p.azimuthDeg)),
        cell(l10n.replayRoll, p == null ? none : deg(p.rollDeg)),
        cell(l10n.replayErrXY, e == null ? none : deg(e.xyDeg)),
        cell(l10n.replayErrXZ, e == null ? none : deg(e.xzDeg)),
        cell(l10n.replayErrYZ, e == null ? none : deg(e.yzDeg)),
        if (p != null)
          cell(
            l10n.replayHeading,
            p.heading == core.HeadingSourceDto.magnetic
                ? l10n.replayHeadingMag
                : l10n.replayHeadingGyro,
          ),
      ],
    );
  }
}
