import 'package:flutter/widgets.dart';

/// Material 3 window size classes (plan.md §15.5).
enum WindowClass {
  /// Under 600 dp: one pane, bottom navigation.
  compact,

  /// 600–839 dp: one wide pane, rail.
  medium,

  /// 840–1199 dp: list–detail.
  expanded,

  /// 1200–1599 dp: up to three panes, labelled rail.
  large,

  /// 1600 dp and more.
  extraLarge;

  /// At least list–detail width.
  bool get hasPanes => index >= WindowClass.expanded.index;

  /// A rail instead of a bottom bar.
  bool get usesRail => this != WindowClass.compact;

  /// The rail shows labels.
  bool get labelledRail => index >= WindowClass.large.index;
}

/// The one place where widths become layout classes. Decisions use the
/// available width, never the platform.
abstract final class Breakpoints {
  /// Width of the window class boundaries, dp.
  static const double medium = 600;

  /// Start of [WindowClass.expanded].
  static const double expanded = 840;

  /// Start of [WindowClass.large].
  static const double large = 1200;

  /// Start of [WindowClass.extraLarge].
  static const double extraLarge = 1600;

  /// Maximum content width of reading pages (Settings, About, Help).
  static const double readingWidth = 720;

  /// The class of a width.
  static WindowClass of(double width) {
    if (width < medium) return WindowClass.compact;
    if (width < expanded) return WindowClass.medium;
    if (width < large) return WindowClass.expanded;
    if (width < extraLarge) return WindowClass.large;
    return WindowClass.extraLarge;
  }

  /// The class of the surrounding window.
  static WindowClass ofContext(BuildContext context) =>
      of(MediaQuery.sizeOf(context).width);
}
