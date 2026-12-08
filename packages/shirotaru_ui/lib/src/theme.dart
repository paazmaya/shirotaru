import 'package:flutter/material.dart';

import 'tokens.dart';

/// Builds the app theme from the §4 tokens.
///
/// Press feedback is switched off everywhere (decision D34: no haptics, not
/// even the long-press vibration Material adds on Android).
ThemeData buildShirotaruTheme(Brightness brightness) {
  final t = brightness == Brightness.light
      ? ShirotaruTokens.light
      : ShirotaruTokens.dark;
  final scheme =
      (brightness == Brightness.light
              ? const ColorScheme.light()
              : const ColorScheme.dark())
          .copyWith(
            surface: t.surface,
            onSurface: t.onSurface,
            primary: t.accent,
            onPrimary: t.surface,
            secondary: t.onSurfaceMuted,
            error: t.stickRed,
            outline: t.onSurfaceMuted,
            outlineVariant: t.divider,
            surfaceContainerHighest: t.surfaceRaised,
            surfaceContainerLow: t.surfaceRaised,
            surfaceContainer: t.surfaceRaised,
          );
  final noFeedback = ButtonStyle(enableFeedback: false);
  return ThemeData(
    useMaterial3: true,
    brightness: brightness,
    colorScheme: scheme,
    scaffoldBackgroundColor: t.surface,
    extensions: [t],
    dividerColor: t.divider,
    cardTheme: CardThemeData(
      color: t.surfaceRaised,
      elevation: 0,
      margin: EdgeInsets.zero,
      shape: RoundedRectangleBorder(
        borderRadius: BorderRadius.circular(12),
        side: BorderSide(color: t.divider),
      ),
    ),
    appBarTheme: AppBarTheme(
      backgroundColor: t.surface,
      foregroundColor: t.onSurface,
      elevation: 0,
      scrolledUnderElevation: 0,
    ),
    navigationBarTheme: NavigationBarThemeData(
      backgroundColor: t.surfaceRaised,
      indicatorColor: t.divider,
      labelTextStyle: WidgetStatePropertyAll(
        TextStyle(color: t.onSurface, fontSize: 12),
      ),
    ),
    navigationRailTheme: NavigationRailThemeData(
      backgroundColor: t.surfaceRaised,
      indicatorColor: t.divider,
    ),
    listTileTheme: ListTileThemeData(
      enableFeedback: false,
      minVerticalPadding: 8,
      iconColor: t.onSurface,
    ),
    iconButtonTheme: IconButtonThemeData(
      style: ButtonStyle(
        enableFeedback: false,
        minimumSize: const WidgetStatePropertyAll(Size(48, 48)),
      ),
    ),
    filledButtonTheme: FilledButtonThemeData(style: noFeedback),
    outlinedButtonTheme: OutlinedButtonThemeData(style: noFeedback),
    textButtonTheme: TextButtonThemeData(style: noFeedback),
    segmentedButtonTheme: SegmentedButtonThemeData(style: noFeedback),
    tooltipTheme: const TooltipThemeData(enableFeedback: false),
    snackBarTheme: SnackBarThemeData(
      behavior: SnackBarBehavior.floating,
      backgroundColor: t.onSurface,
      contentTextStyle: TextStyle(color: t.surface),
      actionTextColor: t.surface,
    ),
    chipTheme: ChipThemeData(
      side: BorderSide(color: t.onSurfaceMuted),
      backgroundColor: t.surfaceRaised,
    ),
    inputDecorationTheme: InputDecorationTheme(
      border: OutlineInputBorder(
        borderSide: BorderSide(color: t.onSurfaceMuted),
      ),
    ),
    // The default web page transition animates; nothing animates unasked.
    pageTransitionsTheme: const PageTransitionsTheme(
      builders: {
        TargetPlatform.android: FadeForwardsPageTransitionsBuilder(),
      },
    ),
  );
}
