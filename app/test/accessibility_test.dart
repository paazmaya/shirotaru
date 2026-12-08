import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:shirotaru_app/core/storage/preferences.dart';

import 'support/harness.dart';

/// Plan.md §15.8: WCAG 2.2 AA with large hit areas. Every screen that exists
/// is checked against the Flutter guidelines in both themes and at the
/// largest text scale the layout promises (200 %).
void main() {
  final routes = <String>[
    '/welcome',
    '/sessions',
    '/sessions/a',
    '/settings',
    '/settings/training',
    '/settings/display',
    '/settings/data',
    '/about',
    '/help',
    '/nowhere',
  ];

  for (final theme in ['light', 'dark']) {
    for (final route in routes) {
      testWidgets('$route in the $theme theme meets the guidelines', (
        tester,
      ) async {
        final handle = tester.ensureSemantics();
        final env = TestEnv(
          initial: AppPrefs.defaults
              .set(Prefs.welcomeDone, true)
              .set(Prefs.theme, theme),
        );
        try {
          await tester.runAsync(() async {
            await env.addSession('a', name: 'Alpha', accuracy: 80, gapCount: 1);
            await env.addSession('b', name: 'Beta', mode: 'drill');
          });
          await pumpApp(tester, env, initialLocation: route);
          await expectLater(tester, meetsGuideline(androidTapTargetGuideline));
          await expectLater(tester, meetsGuideline(iOSTapTargetGuideline));
          await expectLater(tester, meetsGuideline(labeledTapTargetGuideline));
          await expectLater(tester, meetsGuideline(textContrastGuideline));
        } finally {
          await tester.pumpWidget(const SizedBox());
          await tester.pump(const Duration(seconds: 1));
          await tester.runAsync(env.dispose);
          handle.dispose();
        }
      });
    }
  }

  for (final route in ['/sessions', '/sessions/a', '/settings/training']) {
    testWidgets('$route does not overflow at 200 % text on 320 dp', (
      tester,
    ) async {
      final env = TestEnv(
        initial: AppPrefs.defaults.set(Prefs.welcomeDone, true),
      );
      try {
        await tester.runAsync(() async {
          await env.addSession(
            'a',
            name: 'A rather long session name that has to wrap',
            accuracy: 80,
            gapCount: 1,
          );
        });
        tester.platformDispatcher.textScaleFactorTestValue = 2;
        addTearDown(tester.platformDispatcher.clearTextScaleFactorTestValue);
        await pumpApp(
          tester,
          env,
          size: const Size(320, 640),
          initialLocation: route,
        );
        expect(tester.takeException(), isNull);
      } finally {
        await tester.pumpWidget(const SizedBox());
        await tester.pump(const Duration(seconds: 1));
        await tester.runAsync(env.dispose);
      }
    });
  }
}
