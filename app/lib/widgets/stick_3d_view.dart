import 'dart:math' as math;

import 'package:flutter/material.dart';
import 'package:shirotaru_bridge/shirotaru_bridge.dart' as core;
import 'package:shirotaru_ui/shirotaru_ui.dart';

import '../features/replay/camera.dart';

/// The stick in 3D, drawn with a `CustomPainter` (plan.md §15.6 `Stick3DView`):
/// a floor grid, the two ends (red filled, blue ring), the approximate tip
/// trail and an optional ghost. Orbit by dragging.
class Stick3DView extends StatelessWidget {
  /// Creates the view.
  const Stick3DView({
    super.key,
    required this.camera,
    required this.semanticsLabel,
    this.pose,
    this.trail,
    this.trailUntilS,
    this.ghost,
    this.onOrbit,
    this.trailPoints = 600,
  });

  /// The viewpoint.
  final OrbitCamera camera;

  /// Spoken description of the current pose.
  final String semanticsLabel;

  /// The pose to draw; `null` draws only the scene.
  final core.PoseSnapshot? pose;

  /// The decimated tip trail.
  final core.TrailData? trail;

  /// The part of the trail up to this time is drawn strongly; the rest faintly.
  final double? trailUntilS;

  /// A second stick drawn dashed and grey (the time-warped reference).
  final core.PoseSnapshot? ghost;

  /// Called with the drag in degrees `(azimuth, elevation)`.
  final void Function(double dAzimuthDeg, double dElevationDeg)? onOrbit;

  /// Most trail points drawn (the 3D detail level).
  final int trailPoints;

  @override
  Widget build(BuildContext context) {
    final tokens = ShirotaruTokens.of(context);
    return Semantics(
      label: semanticsLabel,
      image: true,
      child: ExcludeSemantics(
        child: GestureDetector(
          behavior: HitTestBehavior.opaque,
          onPanUpdate: onOrbit == null
              ? null
              : (d) => onOrbit!(-d.delta.dx * 0.4, d.delta.dy * 0.4),
          child: ClipRect(
            child: CustomPaint(
              size: Size.infinite,
              painter: StickPainter(
                camera: camera,
                pose: pose,
                trail: trail,
                trailUntilS: trailUntilS,
                ghost: ghost,
                trailPoints: trailPoints,
                tokens: tokens,
              ),
            ),
          ),
        ),
      ),
    );
  }
}

/// Paints the scene of [Stick3DView].
class StickPainter extends CustomPainter {
  /// Creates the painter.
  StickPainter({
    required this.camera,
    required this.tokens,
    this.pose,
    this.trail,
    this.trailUntilS,
    this.ghost,
    this.trailPoints = 600,
  });

  /// The viewpoint.
  final OrbitCamera camera;

  /// Colours.
  final ShirotaruTokens tokens;

  /// The pose.
  final core.PoseSnapshot? pose;

  /// The trail.
  final core.TrailData? trail;

  /// Trail time up to which the trail is drawn strongly.
  final double? trailUntilS;

  /// The reference stick.
  final core.PoseSnapshot? ghost;

  /// Most trail points drawn.
  final int trailPoints;

  /// The floor lies below the stick centre, about hand height under the tips.
  static const double floorZ = -1.0;

  @override
  void paint(Canvas canvas, Size size) {
    _floor(canvas, size);
    _trail(canvas, size);
    final g = ghost;
    if (g != null && g.available) _stick(canvas, size, g, ghost: true);
    final p = pose;
    if (p != null && p.available) _stick(canvas, size, p);
    _shomenMarker(canvas, size);
  }

  Offset? _at(Size size, V3 p) => camera.project(p, size)?.at;

  void _line(Canvas canvas, Size size, V3 a, V3 b, Paint paint) {
    final pa = _at(size, a);
    final pb = _at(size, b);
    if (pa != null && pb != null) canvas.drawLine(pa, pb, paint);
  }

  void _floor(Canvas canvas, Size size) {
    final paint = Paint()
      ..color = tokens.divider
      ..strokeWidth = 1;
    const half = 2.0;
    for (var i = -4; i <= 4; i++) {
      final k = i * half / 4;
      _line(canvas, size, V3(k, -half, floorZ), V3(k, half, floorZ), paint);
      _line(canvas, size, V3(-half, k, floorZ), V3(half, k, floorZ), paint);
    }
  }

  void _shomenMarker(Canvas canvas, Size size) {
    // A triangle on the floor beyond the far line, pointing at shomen (+X).
    final paint = Paint()..color = tokens.onSurfaceMuted;
    final tip = _at(size, const V3(2.4, 0, floorZ));
    final l = _at(size, const V3(2.1, 0.25, floorZ));
    final r = _at(size, const V3(2.1, -0.25, floorZ));
    if (tip == null || l == null || r == null) return;
    canvas.drawPath(
      Path()
        ..moveTo(tip.dx, tip.dy)
        ..lineTo(l.dx, l.dy)
        ..lineTo(r.dx, r.dy)
        ..close(),
      paint,
    );
  }

  void _trail(Canvas canvas, Size size) {
    final t = trail;
    if (t == null || t.tS.length < 2) return;
    final n = t.tS.length;
    final step = math.max(1, (n / trailPoints).ceil());
    final until = trailUntilS ?? double.infinity;
    for (final (flat, color) in [
      (t.red, tokens.stickRed),
      (t.blue, tokens.stickBlue),
    ]) {
      final past = Paint()
        ..color = color.withValues(alpha: 0.85)
        ..style = PaintingStyle.stroke
        ..strokeWidth = 1.5;
      final future = Paint()
        ..color = color.withValues(alpha: 0.25)
        ..style = PaintingStyle.stroke
        ..strokeWidth = 1;
      for (var i = step; i < n; i += step) {
        final a = V3.at(flat, i - step);
        final b = V3.at(flat, i);
        _line(canvas, size, a, b, t.tS[i] <= until ? past : future);
      }
    }
  }

  void _stick(
    Canvas canvas,
    Size size,
    core.PoseSnapshot pose, {
    bool ghost = false,
  }) {
    final red = V3.at(pose.redTip, 0);
    final blue = V3.at(pose.blueTip, 0);
    final mid = const V3(0, 0, 0);
    final redColor = ghost ? tokens.onSurfaceMuted : tokens.stickRed;
    final blueColor = ghost ? tokens.onSurfaceMuted : tokens.stickBlue;
    final width = ghost ? 3.0 : 7.0;
    _line(
      canvas,
      size,
      mid,
      red,
      Paint()
        ..color = redColor
        ..strokeWidth = width
        ..strokeCap = StrokeCap.round,
    );
    _line(
      canvas,
      size,
      mid,
      blue,
      Paint()
        ..color = blueColor
        ..strokeWidth = width
        ..strokeCap = StrokeCap.round,
    );
    if (ghost) return;
    final pr = _at(size, red);
    final pb = _at(size, blue);
    // The ends differ in shape as well as colour: filled red, ringed blue.
    if (pr != null) canvas.drawCircle(pr, 9, Paint()..color = redColor);
    if (pb != null) {
      canvas
        ..drawCircle(pb, 9, Paint()..color = tokens.surface)
        ..drawCircle(
          pb,
          9,
          Paint()
            ..color = blueColor
            ..style = PaintingStyle.stroke
            ..strokeWidth = 3,
        );
    }
  }

  @override
  bool shouldRepaint(StickPainter old) =>
      old.camera.azimuthDeg != camera.azimuthDeg ||
      old.camera.elevationDeg != camera.elevationDeg ||
      old.pose != pose ||
      old.trail != trail ||
      old.trailUntilS != trailUntilS ||
      old.ghost != ghost ||
      old.tokens != tokens;
}
