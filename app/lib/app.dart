import 'dart:async';

import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:shirotaru_ui/shirotaru_ui.dart';

import 'core/l10n/generated/app_localizations.dart';
import 'core/router/router.dart';
import 'core/storage/preferences.dart';
import 'core/storage/providers.dart';

/// The Shirotaru app: theme, language and motion come from the remembered
/// settings, and the preferences are written whenever the app is paused.
class ShirotaruApp extends ConsumerStatefulWidget {
  /// Creates the app.
  const ShirotaruApp({super.key});

  @override
  ConsumerState<ShirotaruApp> createState() => _ShirotaruAppState();
}

class _ShirotaruAppState extends ConsumerState<ShirotaruApp>
    with WidgetsBindingObserver {
  @override
  void initState() {
    super.initState();
    WidgetsBinding.instance.addObserver(this);
  }

  @override
  void dispose() {
    WidgetsBinding.instance.removeObserver(this);
    super.dispose();
  }

  @override
  void didChangeAppLifecycleState(AppLifecycleState state) {
    if (state == AppLifecycleState.paused ||
        state == AppLifecycleState.hidden ||
        state == AppLifecycleState.detached) {
      unawaited(ref.read(prefsProvider.notifier).flush());
    }
  }

  @override
  Widget build(BuildContext context) {
    final prefs = ref.watch(prefsProvider);
    final language = prefs.get(Prefs.language);
    final reduce = prefs.get(Prefs.reduceMotion);
    return MaterialApp.router(
      onGenerateTitle: (context) => AppLocalizations.of(context).appTitle,
      routerConfig: ref.watch(routerProvider),
      theme: buildShirotaruTheme(Brightness.light),
      darkTheme: buildShirotaruTheme(Brightness.dark),
      themeMode: switch (prefs.get(Prefs.theme)) {
        'light' => ThemeMode.light,
        'dark' => ThemeMode.dark,
        _ => ThemeMode.system,
      },
      locale: language == 'system' ? null : Locale(language),
      localizationsDelegates: AppLocalizations.localizationsDelegates,
      supportedLocales: AppLocalizations.supportedLocales,
      builder: (context, child) {
        final media = MediaQuery.of(context);
        return MediaQuery(
          data: media.copyWith(
            disableAnimations: switch (reduce) {
              'on' => true,
              'off' => false,
              _ => media.disableAnimations,
            },
          ),
          child: child ?? const SizedBox.shrink(),
        );
      },
    );
  }
}
