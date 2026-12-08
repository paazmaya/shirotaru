import 'package:flutter/foundation.dart';
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:go_router/go_router.dart';

import '../core/l10n/generated/app_localizations.dart';

/// The link of the current screen: the full URL in the browser, the path
/// elsewhere (plan.md §15.3). Every detail screen has one.
String currentLink(BuildContext context) {
  final uri = GoRouterState.of(context).uri;
  return kIsWeb ? Uri.base.resolveUri(uri).toString() : uri.toString();
}

/// Copies the canonical URL of the screen. Press feedback is off (D34).
class CopyLinkButton extends StatelessWidget {
  /// Creates the button.
  const CopyLinkButton({super.key});

  @override
  Widget build(BuildContext context) {
    final l10n = AppLocalizations.of(context);
    return IconButton(
      icon: const Icon(Icons.link),
      tooltip: l10n.actionCopyLink,
      onPressed: () async {
        final messenger = ScaffoldMessenger.of(context);
        await Clipboard.setData(ClipboardData(text: currentLink(context)));
        messenger
          ..hideCurrentSnackBar()
          ..showSnackBar(SnackBar(content: Text(l10n.linkCopied)));
      },
    );
  }
}
