import 'package:flutter/material.dart';

/// The colour tokens of plan.md §4 and the overlay tints of §15.7.5.
///
/// The only hues are the red and blue stick ends, and they mean only "which
/// end". `divider` is decoration and never a data series.
@immutable
class ShirotaruTokens extends ThemeExtension<ShirotaruTokens> {
  const ShirotaruTokens({
    required this.surface,
    required this.surfaceRaised,
    required this.onSurface,
    required this.onSurfaceMuted,
    required this.divider,
    required this.stickRed,
    required this.stickBlue,
    required this.accent,
    required this.overlays,
  });

  /// App background.
  final Color surface;

  /// Cards and chart panels.
  final Color surfaceRaised;

  /// Primary text and primary series.
  final Color onSurface;

  /// Secondary labels and axes.
  final Color onSurfaceMuted;

  /// Gridlines and separators.
  final Color divider;

  /// Red-end mesh, series and legend.
  final Color stickRed;

  /// Blue-end mesh, series and legend.
  final Color stickBlue;

  /// Active icons and selected ranges.
  final Color accent;

  /// `overlay1`–`overlay4`, used only for overlaid sessions.
  final List<Color> overlays;

  /// Light tokens.
  static const light = ShirotaruTokens(
    surface: Color(0xFFF7F7F7),
    surfaceRaised: Color(0xFFFFFFFF),
    onSurface: Color(0xFF1A1A1A),
    onSurfaceMuted: Color(0xFF6B6B6B),
    divider: Color(0xFFE0E0E0),
    stickRed: Color(0xFFC62828),
    stickBlue: Color(0xFF1565C0),
    accent: Color(0xFF1A1A1A),
    overlays: [
      Color(0xFFB26200),
      Color(0xFF00796B),
      Color(0xFF8E24AA),
      Color(0xFF6D6D00),
    ],
  );

  /// Dark tokens.
  static const dark = ShirotaruTokens(
    surface: Color(0xFF121212),
    surfaceRaised: Color(0xFF1E1E1E),
    onSurface: Color(0xFFEDEDED),
    onSurfaceMuted: Color(0xFFA0A0A0),
    divider: Color(0xFF2C2C2C),
    stickRed: Color(0xFFEF5350),
    stickBlue: Color(0xFF42A5F5),
    accent: Color(0xFFEDEDED),
    overlays: [
      Color(0xFFFFB74D),
      Color(0xFF4DB6AC),
      Color(0xFFCE93D8),
      Color(0xFFDCE775),
    ],
  );

  /// The tokens of the current theme.
  static ShirotaruTokens of(BuildContext context) =>
      Theme.of(context).extension<ShirotaruTokens>() ?? light;

  @override
  ShirotaruTokens copyWith({
    Color? surface,
    Color? surfaceRaised,
    Color? onSurface,
    Color? onSurfaceMuted,
    Color? divider,
    Color? stickRed,
    Color? stickBlue,
    Color? accent,
    List<Color>? overlays,
  }) => ShirotaruTokens(
    surface: surface ?? this.surface,
    surfaceRaised: surfaceRaised ?? this.surfaceRaised,
    onSurface: onSurface ?? this.onSurface,
    onSurfaceMuted: onSurfaceMuted ?? this.onSurfaceMuted,
    divider: divider ?? this.divider,
    stickRed: stickRed ?? this.stickRed,
    stickBlue: stickBlue ?? this.stickBlue,
    accent: accent ?? this.accent,
    overlays: overlays ?? this.overlays,
  );

  @override
  ShirotaruTokens lerp(ThemeExtension<ShirotaruTokens>? other, double t) {
    if (other is! ShirotaruTokens) return this;
    Color mix(Color a, Color b) => Color.lerp(a, b, t) ?? a;
    return ShirotaruTokens(
      surface: mix(surface, other.surface),
      surfaceRaised: mix(surfaceRaised, other.surfaceRaised),
      onSurface: mix(onSurface, other.onSurface),
      onSurfaceMuted: mix(onSurfaceMuted, other.onSurfaceMuted),
      divider: mix(divider, other.divider),
      stickRed: mix(stickRed, other.stickRed),
      stickBlue: mix(stickBlue, other.stickBlue),
      accent: mix(accent, other.accent),
      overlays: [
        for (var i = 0; i < overlays.length; i++)
          mix(overlays[i], other.overlays[i]),
      ],
    );
  }
}
