import 'package:flutter/material.dart';
import 'package:shirotaru_ui/shirotaru_ui.dart';

import 'copy_link_button.dart';
import 'status_strip.dart';

/// The frame of one screen: app bar with title, status strip, copy-link and the
/// screen's own actions. The primary action sits in the same place everywhere
/// (plan.md §15.9).
class ScreenScaffold extends StatelessWidget {
  /// Creates the frame.
  const ScreenScaffold({
    super.key,
    required this.title,
    required this.body,
    this.actions = const [],
    this.floatingActionButton,
    this.bottom,
    this.showStatus = true,
    this.copyLink = true,
    this.readingWidth = false,
  });

  /// Screen title.
  final String title;

  /// Content.
  final Widget body;

  /// Screen-specific app bar actions.
  final List<Widget> actions;

  /// Primary action, bottom right.
  final Widget? floatingActionButton;

  /// Tabs or a filter bar under the app bar.
  final PreferredSizeWidget? bottom;

  /// Show the connection chip.
  final bool showStatus;

  /// Show the copy-link action.
  final bool copyLink;

  /// Limit the content to the reading width of Settings, About and Help.
  final bool readingWidth;

  @override
  Widget build(BuildContext context) {
    final content = readingWidth
        ? Align(
            alignment: Alignment.topCenter,
            child: ConstrainedBox(
              constraints: const BoxConstraints(
                maxWidth: Breakpoints.readingWidth,
              ),
              child: body,
            ),
          )
        : body;
    return Scaffold(
      appBar: AppBar(
        title: Text(title),
        actions: [
          ...actions,
          if (copyLink) const CopyLinkButton(),
          if (showStatus) const StatusStrip(),
        ],
        bottom: bottom,
      ),
      floatingActionButton: floatingActionButton,
      body: SafeArea(top: false, child: content),
    );
  }
}
