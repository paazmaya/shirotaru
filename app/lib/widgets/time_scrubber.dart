import 'dart:math' as math;

import 'package:flutter/material.dart';
import 'package:shirotaru_bridge/shirotaru_bridge.dart' as core;
import 'package:shirotaru_ui/shirotaru_ui.dart';

import '../core/l10n/generated/app_localizations.dart';
import 'formatting.dart';

/// Playback speeds offered by the scrubber.
const scrubberSpeeds = [0.25, 0.5, 1.0, 2.0];

/// The timeline of a replay (plan.md §15.6 `TimeScrubber`): play and pause, a
/// slider with hatched gaps and ticks for zero markers, the time, and the
/// speed. Every control is at least 48 dp.
class TimeScrubber extends StatelessWidget {
  /// Creates the scrubber.
  const TimeScrubber({
    super.key,
    required this.startS,
    required this.endS,
    required this.valueS,
    required this.playing,
    required this.speed,
    required this.onSeek,
    required this.onPlayPause,
    required this.onSpeed,
    this.gaps = const [],
    this.events = const [],
  });

  /// First time of the session, seconds since session-zero.
  final double startS;

  /// Last time.
  final double endS;

  /// The cursor.
  final double valueS;

  /// Whether playback runs.
  final bool playing;

  /// Playback speed, a multiple of real time.
  final double speed;

  /// The user moved the cursor.
  final ValueChanged<double> onSeek;

  /// Play or pause.
  final VoidCallback onPlayPause;

  /// The user chose another speed.
  final ValueChanged<double> onSpeed;

  /// Gap intervals as flat `start, end` pairs.
  final List<double> gaps;

  /// Zero markers and button presses.
  final List<core.EventMark> events;

  @override
  Widget build(BuildContext context) {
    final l10n = AppLocalizations.of(context);
    final tokens = ShirotaruTokens.of(context);
    final span = math.max(endS - startS, 1e-6);
    final clamped = valueS.clamp(startS, endS);
    String time(double s) =>
        '${s < 0 ? '−' : ''}${formatDuration(Duration(milliseconds: (s.abs() * 1000).round()))}';
    return Column(
      mainAxisSize: MainAxisSize.min,
      children: [
        Row(
          children: [
            IconButton(
              iconSize: 32,
              constraints: const BoxConstraints(minWidth: 56, minHeight: 56),
              tooltip: playing ? l10n.replayPause : l10n.replayPlay,
              icon: Icon(playing ? Icons.pause : Icons.play_arrow),
              onPressed: onPlayPause,
            ),
            Expanded(
              child: SizedBox(
                height: 56,
                child: Stack(
                  alignment: Alignment.center,
                  children: [
                    Positioned.fill(
                      child: Padding(
                        padding: const EdgeInsets.symmetric(horizontal: 24),
                        child: CustomPaint(
                          painter: _MarksPainter(
                            startS: startS,
                            span: span,
                            gaps: gaps,
                            events: events,
                            gapColor: tokens.onSurfaceMuted,
                            tickColor: tokens.accent,
                          ),
                        ),
                      ),
                    ),
                    Slider(
                      min: startS,
                      max: math.max(endS, startS + 1e-6),
                      value: clamped.toDouble(),
                      semanticFormatterCallback: time,
                      label: time(clamped.toDouble()),
                      onChanged: onSeek,
                    ),
                  ],
                ),
              ),
            ),
          ],
        ),
        Padding(
          padding: const EdgeInsets.symmetric(horizontal: 16),
          child: Wrap(
            alignment: WrapAlignment.spaceBetween,
            crossAxisAlignment: WrapCrossAlignment.center,
            spacing: 8,
            runSpacing: 4,
            children: [
              Text(
                l10n.replayTime(time(clamped.toDouble()), time(endS)),
                style: Theme.of(context).textTheme.bodyMedium,
              ),
              Wrap(
                spacing: 4,
                children: [
                  for (final s in scrubberSpeeds)
                    ChoiceChip(
                      label: Text('${s == s.roundToDouble() ? s.toInt() : s}×'),
                      selected: s == speed,
                      onSelected: (_) => onSpeed(s),
                    ),
                ],
              ),
            ],
          ),
        ),
      ],
    );
  }
}

class _MarksPainter extends CustomPainter {
  _MarksPainter({
    required this.startS,
    required this.span,
    required this.gaps,
    required this.events,
    required this.gapColor,
    required this.tickColor,
  });

  final double startS;
  final double span;
  final List<double> gaps;
  final List<core.EventMark> events;
  final Color gapColor;
  final Color tickColor;

  @override
  void paint(Canvas canvas, Size size) {
    double x(double t) => (t - startS) / span * size.width;
    final hatch = Paint()
      ..color = gapColor
      ..strokeWidth = 1;
    final y0 = size.height / 2 - 12;
    final y1 = size.height / 2 + 12;
    for (var i = 0; i + 1 < gaps.length; i += 2) {
      final a = x(gaps[i]).clamp(0.0, size.width);
      final b = x(gaps[i + 1]).clamp(0.0, size.width);
      final rect = Rect.fromLTRB(a, y0, math.max(b, a + 2), y1);
      canvas
        ..save()
        ..clipRect(rect);
      // Diagonal hatching, so a gap is not told apart by colour alone.
      for (var d = rect.left - 24; d < rect.right; d += 5) {
        canvas.drawLine(Offset(d, y1), Offset(d + 24, y0), hatch);
      }
      canvas
        ..restore()
        ..drawRect(
          rect,
          Paint()
            ..color = gapColor
            ..style = PaintingStyle.stroke,
        );
    }
    final tick = Paint()
      ..color = tickColor
      ..strokeWidth = 2;
    for (final e in events) {
      if (e.kind != 'session_zero' && e.kind != 're_zero') continue;
      final px = x(e.tS).clamp(0.0, size.width);
      canvas.drawLine(
        Offset(px, size.height / 2 - 14),
        Offset(px, size.height / 2 + 14),
        tick,
      );
    }
  }

  @override
  bool shouldRepaint(_MarksPainter old) =>
      old.startS != startS ||
      old.span != span ||
      old.gaps != gaps ||
      old.events != events;
}
