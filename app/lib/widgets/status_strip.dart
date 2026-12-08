import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';
import 'package:shirotaru_ui/shirotaru_ui.dart';

import '../core/connection/connection_status.dart' as conn;
import '../core/l10n/generated/app_localizations.dart';
import '../core/platform.dart';
import '../core/router/routes.dart';

/// Connection, battery and heading source in the app bar. Each chip opens the
/// stick panel (plan.md §15.6). On a narrow screen the chip shrinks to its
/// icon, which keeps its text as the tooltip and the screen-reader label. It
/// is not shown in the browser.
class StatusStrip extends ConsumerWidget {
  /// Creates the strip.
  const StatusStrip({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    if (ref.watch(isWebProvider)) return const SizedBox.shrink();
    final l10n = AppLocalizations.of(context);
    final status = ref.watch(conn.connectionStatusProvider);
    final tokens = ShirotaruTokens.of(context);
    final connected = status.state == conn.ConnectionState.connected;
    final label = connected ? l10n.statusConnected : l10n.statusNotConnected;
    final icon = Icon(
      connected ? Icons.bluetooth_connected : Icons.bluetooth_disabled,
      size: 20,
      color: tokens.onSurface,
    );
    void open() => context.go(AppRoutes.stick);
    final narrow = Breakpoints.ofContext(context) == WindowClass.compact;
    return Semantics(
      container: true,
      label: label,
      child: Padding(
        padding: const EdgeInsets.symmetric(horizontal: 4),
        child: narrow
            ? IconButton(icon: icon, tooltip: label, onPressed: open)
            : ActionChip(
                avatar: icon,
                label: Text(label),
                tooltip: label,
                onPressed: open,
              ),
      ),
    );
  }
}
