import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:intl/intl.dart';
import 'package:shirotaru_app/app.dart';
import 'package:shirotaru_app/core/connection/connection_status.dart';
import 'package:shirotaru_app/core/storage/preferences.dart';
import 'package:shirotaru_app/core/storage/providers.dart';
import 'package:shirotaru_app/features/sessions/sessions_screen.dart';

import 'support/harness.dart';

const _done = AppPrefs.defaults;

AppPrefs prefs({
  String? lastRoute,
  bool welcomeDone = true,
  String? language,
  String? theme,
  Map<String, String>? filters,
}) {
  var p = _done.set(Prefs.welcomeDone, welcomeDone);
  if (lastRoute != null) p = p.set(Prefs.lastRoute, lastRoute);
  if (language != null) p = p.set(Prefs.language, language);
  if (theme != null) p = p.set(Prefs.theme, theme);
  if (filters != null) p = p.set(Prefs.sessionFilters, filters);
  return p;
}

ProviderContainer containerOf(WidgetTester tester) =>
    ProviderScope.containerOf(tester.element(find.byType(ShirotaruApp)));

/// Runs [body] with a fresh environment and closes its database afterwards.
void testApp(
  String name,
  Future<void> Function(WidgetTester tester, TestEnv env) body, {
  AppPrefs? initial,
}) {
  testWidgets(name, (tester) async {
    final env = TestEnv(initial: initial);
    try {
      await body(tester, env);
    } finally {
      // Unmount first: open stream queries would otherwise hold the database.
      await tester.pumpWidget(const SizedBox());
      // Drift cancels its stream queries on timers of the test clock.
      await tester.pump(const Duration(seconds: 1));
      await tester.runAsync(env.dispose);
    }
  });
}

Future<void> seed(WidgetTester tester, Future<void> Function() fn) async {
  await tester.runAsync(fn);
}

Future<void> settleFor(WidgetTester tester, [int ms = 400]) async {
  await tester.pump(Duration(milliseconds: ms));
  await tester.pumpAndSettle();
}

void main() {
  group('start-up', () {
    testApp('first run opens the welcome flow, and Skip reaches Live', (
      tester,
      env,
    ) async {
      await pumpApp(tester, env);
      expect(find.text('Welcome'), findsOneWidget);
      expect(find.text('Step 1 of 5'), findsOneWidget);
      await tester.tap(find.text('Next'));
      await tester.pumpAndSettle();
      expect(find.text('Step 2 of 5'), findsOneWidget);
      expect(find.text('Why the app asks for permissions'), findsOneWidget);
      await tester.tap(find.text('Back'));
      await tester.pumpAndSettle();
      await tester.tap(find.text('Skip'));
      await tester.pumpAndSettle();
      expect(find.text('Coming next'), findsOneWidget);
      expect(find.byType(NavigationDestination), findsNWidgets(5));
      await containerOf(tester).read(prefsProvider.notifier).flush();
      expect(loadPrefs(env.store).get(Prefs.welcomeDone), isTrue);
    });

    testApp('a restart reopens the last route', (tester, env) async {
      await pumpApp(tester, env);
      expect(find.text('Angles'), findsOneWidget);
      expect(find.text('Units'), findsWidgets);
    }, initial: prefs(lastRoute: '/settings/units'));

    testApp('every navigation is remembered for the next start', (
      tester,
      env,
    ) async {
      await pumpApp(tester, env, initialLocation: '/live');
      await tester.tap(find.text('Sessions').last);
      await settleFor(tester);
      await containerOf(tester).read(prefsProvider.notifier).flush();
      expect(loadPrefs(env.store).get(Prefs.lastRoute), '/sessions');
      await tester.tap(find.text('Settings').last);
      await settleFor(tester);
      await containerOf(tester).read(prefsProvider.notifier).flush();
      expect(loadPrefs(env.store).get(Prefs.lastRoute), '/settings');
    }, initial: prefs());

    testApp('an unknown address says so and leads home', (tester, env) async {
      await pumpApp(tester, env, initialLocation: '/nowhere');
      expect(find.text('Page not found'), findsWidgets);
      await tester.tap(find.text('Go to the start'));
      await tester.pumpAndSettle();
      expect(find.text('Coming next'), findsOneWidget);
    }, initial: prefs());

    testApp('the reserved profile scope is not found yet', (tester, env) async {
      await pumpApp(tester, env, initialLocation: '/u/abc/sessions');
      expect(find.text('Page not found'), findsWidgets);
    }, initial: prefs());

    testApp('the saved language and theme are applied', (tester, env) async {
      await pumpApp(tester, env, initialLocation: '/sessions');
      expect(find.text('Harjoitukset'), findsWidgets);
      final brightness = Theme.of(tester.element(find.byType(Scaffold).first))
          .brightness;
      expect(brightness, Brightness.dark);
    }, initial: prefs(language: 'fi', theme: 'dark'));

    testApp('Japanese strings fit the navigation bar', (tester, env) async {
      await pumpApp(tester, env, initialLocation: '/sessions');
      expect(find.text('記録'), findsWidgets);
      expect(tester.takeException(), isNull);
    }, initial: prefs(language: 'ja'));
  });

  group('layout follows the width', () {
    testApp('a phone gets a bottom bar with five destinations', (
      tester,
      env,
    ) async {
      await pumpApp(tester, env, initialLocation: '/sessions');
      expect(find.byType(NavigationBar), findsOneWidget);
      expect(find.byType(NavigationRail), findsNothing);
      expect(
        find.byTooltip('Stick not connected'),
        findsOneWidget,
        reason: 'icon only on a narrow screen',
      );
      expect(find.text('Stick not connected'), findsNothing);
    }, initial: prefs());

    testApp('a wide window gets a rail instead', (tester, env) async {
      await pumpApp(
        tester,
        env,
        size: const Size(1300, 800),
        initialLocation: '/sessions',
      );
      expect(find.byType(NavigationBar), findsNothing);
      expect(find.byType(NavigationRail), findsOneWidget);
      expect(find.text('Stick not connected'), findsOneWidget);
    }, initial: prefs());

    testApp('the browser shows three destinations and no stick', (
      tester,
      env,
    ) async {
      await pumpApp(
        tester,
        env,
        size: const Size(1300, 800),
        web: true,
        initialLocation: '/sessions',
      );
      expect(find.byType(NavigationRailDestination), findsNothing);
      final rail = tester.widget<NavigationRail>(find.byType(NavigationRail));
      expect(rail.destinations, hasLength(3));
      expect(find.text('Stick not connected'), findsNothing);
      expect(find.byTooltip('Stick not connected'), findsNothing);
      expect(find.text('Import a CSV or ZIP'), findsOneWidget);
    }, initial: prefs());

    for (final path in ['/live', '/drills', '/stick', '/stick/zero']) {
      testApp('$path explains itself in the browser', (tester, env) async {
        await pumpApp(tester, env, web: true, initialLocation: path);
        expect(find.text('Not available in the browser'), findsWidgets);
        await tester.tap(find.text('Sessions').last);
        await tester.pumpAndSettle();
        expect(find.text('Import a CSV or ZIP'), findsOneWidget);
      }, initial: prefs());
    }

    testApp('the browser opens on Sessions, not on the first-run Live', (
      tester,
      env,
    ) async {
      await pumpApp(tester, env, web: true);
      expect(find.text('Import a CSV or ZIP'), findsOneWidget);
    }, initial: prefs());

    testApp('a remembered phone-only route is not reopened in the browser', (
      tester,
      env,
    ) async {
      await pumpApp(tester, env, web: true);
      expect(find.text('Import a CSV or ZIP'), findsOneWidget);
    }, initial: prefs(lastRoute: '/stick/zero'));

    testApp('the browser first run explains the viewer and ends in Import', (
      tester,
      env,
    ) async {
      await pumpApp(tester, env, web: true);
      expect(find.text('Browser viewer'), findsOneWidget);
      expect(find.text('Step 1 of 1'), findsOneWidget);
      await tester.tap(find.text('Import'));
      await tester.pumpAndSettle();
      expect(find.text('Import sessions'), findsWidgets);
    });

    testApp('the recording bar stays pinned while a recording runs', (
      tester,
      env,
    ) async {
      await pumpApp(
        tester,
        env,
        initialLocation: '/settings',
        overrides: [
          recordingStatusProvider.overrideWithValue(
            const RecordingStatus(
              elapsed: Duration(minutes: 3, seconds: 12),
              mode: 'free',
            ),
          ),
        ],
      );
      expect(find.text('Recording 03:12'), findsOneWidget);
      await tester.tap(find.text('Stop'));
      await tester.pumpAndSettle();
      expect(find.text('Coming next'), findsOneWidget, reason: 'back to Live');
    }, initial: prefs());
  });

  group('sessions list', () {
    testApp('empty on a phone it invites the first recording', (
      tester,
      env,
    ) async {
      await pumpApp(tester, env, initialLocation: '/sessions');
      expect(find.text('Record your first session'), findsOneWidget);
      await tester.tap(find.text('Go to Live'));
      await tester.pumpAndSettle();
      expect(find.text('Coming next'), findsOneWidget);
    }, initial: prefs());

    testApp('rows are grouped by day, newest first, with their flags', (
      tester,
      env,
    ) async {
      await seed(tester, () async {
        await env.addSession(
          'a',
          name: 'Morning drill',
          startedAt: DateTime(2026, 12, 1, 9).millisecondsSinceEpoch,
          mode: 'drill',
          accuracy: 82,
        );
        await env.addSession(
          'b',
          name: 'Kata',
          startedAt: DateTime(2026, 12, 1, 18).millisecondsSinceEpoch,
          gapCount: 3,
        );
        await env.addSession(
          'c',
          startedAt: DateTime(2026, 11, 28, 8).millisecondsSinceEpoch,
        );
      });
      await pumpApp(tester, env, initialLocation: '/sessions');
      expect(find.text('Kata'), findsOneWidget);
      expect(find.text('Morning drill'), findsOneWidget);
      expect(find.text('Untitled session'), findsOneWidget);
      expect(find.text('82 %'), findsOneWidget);
      expect(find.text('Gaps'), findsOneWidget);
      expect(
        find.text('Thrust drill'),
        findsNWidgets(2),
        reason: 'the chip and the row',
      );
      final kata = tester.getTopLeft(find.text('Kata')).dy;
      final morning = tester.getTopLeft(find.text('Morning drill')).dy;
      final untitled = tester.getTopLeft(find.text('Untitled session')).dy;
      expect(kata < morning && morning < untitled, isTrue);
      // One heading for each distinct day.
      final day = DateFormat.yMMMEd('en');
      expect(find.text(day.format(DateTime(2026, 12, 1))), findsOneWidget);
      expect(find.text(day.format(DateTime(2026, 11, 28))), findsOneWidget);
    }, initial: prefs());

    testApp('search narrows the list, is kept in the address and remembered', (
      tester,
      env,
    ) async {
      await seed(tester, () async {
        await env.addSession('a', name: 'Morning drill');
        await env.addSession('b', name: 'Kata');
      });
      await pumpApp(tester, env, initialLocation: '/sessions');
      await tester.enterText(find.byType(TextField).first, 'kata');
      await settleFor(tester, 700);
      expect(find.text('Kata'), findsOneWidget);
      expect(find.text('Morning drill'), findsNothing);
      await containerOf(tester).read(prefsProvider.notifier).flush();
      final saved = loadPrefs(env.store);
      expect(saved.get(Prefs.sessionFilters), {'q': 'kata'});
      expect(saved.get(Prefs.lastRoute), '/sessions?q=kata');

      // A URL without parameters opens the view as it was last left.
      await tester.tap(find.text('Settings').last);
      await settleFor(tester);
      await tester.tap(find.text('Sessions').last);
      await settleFor(tester);
      expect(find.text('Kata'), findsOneWidget);
      expect(find.text('Morning drill'), findsNothing);

      // Nothing matches: say so and offer to clear.
      await tester.enterText(find.byType(TextField).first, 'zzz');
      await settleFor(tester, 700);
      expect(find.text('No session matches'), findsOneWidget);
      await tester.tap(find.text('Clear filters'));
      await settleFor(tester);
      expect(find.text('Morning drill'), findsOneWidget);
    }, initial: prefs());

    testApp('mode and gap chips filter, and the address carries them', (
      tester,
      env,
    ) async {
      await seed(tester, () async {
        await env.addSession('a', name: 'Free one');
        await env.addSession('b', name: 'Drill one', mode: 'drill');
        await env.addSession('c', name: 'Gappy', gapCount: 2);
      });
      await pumpApp(tester, env, initialLocation: '/sessions?mode=drill');
      expect(find.text('Drill one'), findsOneWidget);
      expect(find.text('Free one'), findsNothing);
      await tester.tap(find.widgetWithText(FilterChip, 'Thrust drill'));
      await settleFor(tester);
      expect(find.text('Free one'), findsOneWidget);
      await tester.tap(find.widgetWithText(FilterChip, 'Has gaps'));
      await settleFor(tester);
      expect(find.text('Gappy'), findsOneWidget);
      expect(find.text('Free one'), findsNothing);
    }, initial: prefs());

    testApp('invalid parameters in the address are ignored', (
      tester,
      env,
    ) async {
      await seed(tester, () => env.addSession('a', name: 'Still here'));
      await pumpApp(
        tester,
        env,
        initialLocation: '/sessions?mode=swordfight&sort=sideways&from=never',
      );
      expect(find.text('Still here'), findsOneWidget);
    }, initial: prefs());

    testApp('long press selects, delete hides with an undo that works', (
      tester,
      env,
    ) async {
      await seed(tester, () async {
        await env.addSession('a', name: 'Alpha');
        await env.addSession('b', name: 'Beta');
      });
      await pumpApp(tester, env, initialLocation: '/sessions');
      await tester.longPress(find.text('Alpha'));
      await tester.pumpAndSettle();
      expect(find.text('1 selected'), findsOneWidget);
      await tester.tap(find.text('Beta'));
      await tester.pumpAndSettle();
      expect(find.text('2 selected'), findsOneWidget);
      await tester.tap(find.byTooltip('Delete'));
      await tester.pumpAndSettle();
      expect(find.text('Alpha'), findsNothing);
      expect(find.text('Beta'), findsNothing);
      expect(find.text('Session deleted'), findsOneWidget);
      await tester.tap(find.text('Undo'));
      await tester.pumpAndSettle();
      expect(find.text('Alpha'), findsOneWidget);
      expect(find.text('Beta'), findsOneWidget);
      // Leave no purge timer behind.
      await tester.pump(const Duration(seconds: 11));
    }, initial: prefs());

    testApp('up to four selected sessions open together in Charts', (
      tester,
      env,
    ) async {
      await seed(tester, () async {
        await env.addSession('a', name: 'Alpha');
        await env.addSession('b', name: 'Beta');
      });
      await pumpApp(tester, env, initialLocation: '/sessions');
      await tester.longPress(find.text('Alpha'));
      await tester.pumpAndSettle();
      await tester.tap(find.text('Beta'));
      await tester.pumpAndSettle();
      await tester.tap(find.byTooltip('Compare in charts'));
      await tester.pumpAndSettle();
      expect(find.text('Charts'), findsWidgets);
      expect(find.widgetWithText(InputChip, 'Alpha'), findsOneWidget);
      expect(find.widgetWithText(InputChip, 'Beta'), findsOneWidget);
      expect(maxOverlaySessions, 4);
    }, initial: prefs());
  });

  group('session detail', () {
    testApp('a link to a session that is not here says so', (
      tester,
      env,
    ) async {
      await pumpApp(tester, env, initialLocation: '/sessions/not-here');
      expect(find.text('Not on this device'), findsWidgets);
      await tester.tap(find.text('Import').last);
      await tester.pumpAndSettle();
      expect(find.text('Import sessions'), findsWidgets);
    }, initial: prefs());

    testApp('name and notes save as you type, without a Save button', (
      tester,
      env,
    ) async {
      await seed(tester, () => env.addSession('a', name: 'Before'));
      await pumpApp(tester, env, initialLocation: '/sessions/a');
      expect(find.text('Save'), findsNothing);
      await tester.enterText(find.widgetWithText(TextField, 'Name'), ' After ');
      await tester.enterText(
        find.widgetWithText(TextField, 'Notes'),
        'worked on thrusts',
      );
      await tester.pump(const Duration(seconds: 1));
      final row = await tester.runAsync(() => env.db.sessionById('a'));
      expect(row!.name, 'After');
      expect(row.notes, 'worked on thrusts');
    }, initial: prefs());

    testApp('tabs are addresses of their own', (tester, env) async {
      await seed(tester, () => env.addSession('a', name: 'Alpha'));
      await pumpApp(tester, env, initialLocation: '/sessions/a');
      await tester.ensureVisible(find.widgetWithText(ChoiceChip, 'Timing'));
      await tester.tap(find.widgetWithText(ChoiceChip, 'Timing'));
      await tester.pumpAndSettle();
      expect(find.text('Coming next'), findsOneWidget);
      expect(find.textContaining('tab = timing'), findsOneWidget);
      await containerOf(tester).read(prefsProvider.notifier).flush();
      expect(loadPrefs(env.store).get(Prefs.lastRoute), '/sessions/a/timing');
      await tester.tap(find.widgetWithText(ChoiceChip, 'Overview'));
      await tester.pumpAndSettle();
      expect(find.widgetWithText(TextField, 'Name'), findsOneWidget);
    }, initial: prefs());

    testApp('a follow-up shows when its reference is missing', (
      tester,
      env,
    ) async {
      await seed(tester, () async {
        await env.addSession('a', name: 'Alpha', referenceUuid: 'gone');
        await env.addSession('b', name: 'Beta', followsId: 'a');
      });
      await pumpApp(tester, env, initialLocation: '/sessions/a');
      expect(find.text('Reference not on this device'), findsOneWidget);
      await tester.pageBack();
    }, initial: prefs());

    testApp('delete from the detail returns to the list with an undo', (
      tester,
      env,
    ) async {
      await seed(tester, () => env.addSession('a', name: 'Alpha'));
      await pumpApp(tester, env, initialLocation: '/sessions/a');
      await tester.tap(find.byTooltip('Delete').first);
      await tester.pumpAndSettle();
      expect(find.text('Session deleted'), findsOneWidget);
      expect(find.text('Record your first session'), findsOneWidget);
      await tester.tap(find.text('Undo'));
      await tester.pumpAndSettle();
      expect(find.text('Alpha'), findsOneWidget);
      await tester.pump(const Duration(seconds: 11));
    }, initial: prefs());

    testApp('wide windows show the list beside the detail', (
      tester,
      env,
    ) async {
      await seed(tester, () async {
        await env.addSession('a', name: 'Alpha');
        await env.addSession('b', name: 'Beta');
      });
      await pumpApp(
        tester,
        env,
        size: const Size(1400, 900),
        initialLocation: '/sessions/a',
      );
      expect(find.text('Beta'), findsOneWidget, reason: 'the list stays');
      expect(find.widgetWithText(TextField, 'Name'), findsOneWidget);
      await tester.tap(find.text('Beta'));
      await tester.pumpAndSettle();
      expect(find.text('Alpha'), findsOneWidget);
      expect(
        tester
            .widget<TextField>(find.widgetWithText(TextField, 'Name'))
            .controller!
            .text,
        'Beta',
      );
    }, initial: prefs());
  });

  group('settings', () {
    testApp('sections lead to their settings, which are saved at once', (
      tester,
      env,
    ) async {
      await pumpApp(tester, env, initialLocation: '/settings');
      for (final s in [
        'Training',
        'Stick',
        'Audio',
        'Display',
        'Units',
        'Charts',
        'Language',
        'Data',
      ]) {
        expect(find.widgetWithText(ListTile, s), findsOneWidget, reason: s);
      }
      await tester.tap(find.widgetWithText(ListTile, 'Units'));
      await tester.pumpAndSettle();
      await tester.tap(find.widgetWithText(ChoiceChip, 'rad'));
      await tester.pumpAndSettle();
      await containerOf(tester).read(prefsProvider.notifier).flush();
      expect(loadPrefs(env.store).get(Prefs.unitAngle), 'rad');
    }, initial: prefs());

    testApp('the accuracy slider stores the margin and shows both', (
      tester,
      env,
    ) async {
      await pumpApp(tester, env, initialLocation: '/settings/training');
      expect(find.text('50 % (±22.5°)'), findsOneWidget);
      tester.widget<Slider>(find.byType(Slider).first).onChanged!(80);
      await tester.pumpAndSettle();
      expect(containerOf(tester).read(prefsProvider).get(Prefs.marginPct), 20);
      expect(find.text('80 % (±9.0°)'), findsOneWidget);
    }, initial: prefs());

    testApp('search finds settings across sections in the current language', (
      tester,
      env,
    ) async {
      await pumpApp(tester, env, initialLocation: '/settings');
      await tester.enterText(find.byType(TextField), 'beep');
      await settleFor(tester);
      expect(find.text('Cue volume'), findsOneWidget);
      expect(find.text('Cue pitch'), findsOneWidget);
      expect(find.text('Theme'), findsNothing);
      await tester.enterText(find.byType(TextField), 'zzzzz');
      await settleFor(tester);
      expect(find.text('No setting matches'), findsOneWidget);
    }, initial: prefs());

    testApp('Finnish synonyms find settings when the app is Finnish', (
      tester,
      env,
    ) async {
      await pumpApp(tester, env, initialLocation: '/settings?q=akku');
      expect(find.text('Akun varoitusraja'), findsOneWidget);
    }, initial: prefs(language: 'fi'));

    testApp('an unknown section is ignored and shows the overview', (
      tester,
      env,
    ) async {
      await pumpApp(tester, env, initialLocation: '/settings/nonsense');
      expect(find.text('Training'), findsOneWidget);
    }, initial: prefs());

    testApp('the browser hides the stick-only sections', (tester, env) async {
      await pumpApp(tester, env, web: true, initialLocation: '/settings');
      expect(find.widgetWithText(ListTile, 'Stick'), findsNothing);
      expect(find.widgetWithText(ListTile, 'Audio'), findsNothing);
      expect(find.widgetWithText(ListTile, 'Units'), findsOneWidget);
    }, initial: prefs());

    testApp('data actions reset settings and clear remembered screens', (
      tester,
      env,
    ) async {
      await pumpApp(tester, env, initialLocation: '/settings/data');
      final c = containerOf(tester).read(prefsProvider.notifier)
        ..setValue(Prefs.theme, 'dark')
        ..setValue(Prefs.sessionFilters, {'q': 'x'});
      await tester.pumpAndSettle();
      await tester.tap(find.text('Reset settings to defaults'));
      await tester.pumpAndSettle();
      expect(
        containerOf(tester).read(prefsProvider).get(Prefs.theme),
        'system',
      );
      expect(
        containerOf(tester).read(prefsProvider).get(Prefs.sessionFilters),
        {'q': 'x'},
        reason: 'filters are UI state, not settings',
      );
      await tester.tap(find.text('Clear remembered screens and filters'));
      await tester.pumpAndSettle();
      expect(
        containerOf(tester).read(prefsProvider).get(Prefs.sessionFilters),
        isEmpty,
      );
      expect(c, isNotNull);
    }, initial: prefs());

    testApp('delete all data asks first and then removes everything', (
      tester,
      env,
    ) async {
      await seed(tester, () => env.addSession('a', name: 'Alpha'));
      await pumpApp(tester, env, initialLocation: '/settings/data');
      expect(find.text('1 sessions'), findsNothing);
      await tester.tap(find.text('Delete all data'));
      await tester.pumpAndSettle();
      expect(find.text('Delete all sessions and presets?'), findsOneWidget);
      await tester.tap(find.text('Cancel'));
      await tester.pumpAndSettle();
      expect(await tester.runAsync(env.db.sessionCount), 1);
      await tester.tap(find.text('Delete all data'));
      await tester.pumpAndSettle();
      await tester.tap(find.text('Delete everything'));
      await tester.pumpAndSettle();
      expect(await tester.runAsync(env.db.sessionCount), 0);
    }, initial: prefs());

    testApp('the dark theme can be chosen and is applied at once', (
      tester,
      env,
    ) async {
      await pumpApp(tester, env, initialLocation: '/settings/display');
      await tester.tap(find.widgetWithText(ChoiceChip, 'Dark'));
      await tester.pumpAndSettle();
      expect(
        Theme.of(tester.element(find.byType(Scaffold).first)).brightness,
        Brightness.dark,
      );
    }, initial: prefs());

    testApp('reduce motion on disables animations', (tester, env) async {
      await pumpApp(tester, env, initialLocation: '/settings/display');
      await tester.tap(find.widgetWithText(ChoiceChip, 'On').first);
      await tester.pumpAndSettle();
      expect(
        MediaQuery.of(tester.element(find.byType(Scaffold).first))
            .disableAnimations,
        isTrue,
      );
    }, initial: prefs());
  });

  group('about, help and links', () {
    testApp('about lists the versions of the app, core and protocol', (
      tester,
      env,
    ) async {
      await pumpApp(tester, env, initialLocation: '/about');
      expect(find.text('0.1.0'), findsWidgets);
      expect(find.text('1.0'), findsOneWidget);
      expect(
        find.text('Your sessions are stored only on this device.'),
        findsOneWidget,
      );
      await tester.tap(find.text('Licences'));
      await tester.pumpAndSettle();
      expect(find.byType(LicensePage), findsOneWidget);
    }, initial: prefs());

    testApp('about says when the core is not loaded', (tester, env) async {
      await pumpApp(tester, env, initialLocation: '/about', versions: null);
      expect(find.text('Not loaded'), findsNWidgets(2));
    }, initial: prefs());

    testApp('help explains every dojo term and can open one', (
      tester,
      env,
    ) async {
      await pumpApp(
        tester,
        env,
        size: const Size(400, 3000),
        initialLocation: '/help/floor-zero',
      );
      for (final term in [
        'Shomen',
        'Floor-zero',
        'Session-zero',
        'Heading hold',
        'Magnetic calibration',
        'Red and blue end',
        'Accuracy',
      ]) {
        expect(find.text(term), findsOneWidget, reason: term);
      }
    }, initial: prefs());

    testApp('copy link puts the address of the screen on the clipboard', (
      tester,
      env,
    ) async {
      String? copied;
      tester.binding.defaultBinaryMessenger.setMockMethodCallHandler(
        SystemChannels.platform,
        (call) async {
          if (call.method == 'Clipboard.setData') {
            copied = (call.arguments as Map)['text'] as String;
          }
          return null;
        },
      );
      addTearDown(
        () => tester.binding.defaultBinaryMessenger.setMockMethodCallHandler(
          SystemChannels.platform,
          null,
        ),
      );
      await pumpApp(tester, env, initialLocation: '/settings/units?q=ang');
      await tester.tap(find.byTooltip('Copy link'));
      await tester.pumpAndSettle();
      expect(copied, '/settings/units?q=ang');
      expect(find.text('Link copied'), findsOneWidget);
    }, initial: prefs());
  });

  group('placeholders keep the addresses alive', () {
    final routes = <String, String>{
      '/live?mode=drill&preset=abc': 'mode = drill',
      '/drills/xyz': 'preset = xyz',
      '/stick/mag-cal?step=2&return=%2Flive': 'step = 2',
      '/stick/floor-zero': 'Floor-zero calibration',
      '/stick/diagnostics': 'Diagnostics',
    };
    routes.forEach((route, text) {
      testApp(route, (tester, env) async {
        await pumpApp(tester, env, initialLocation: route);
        expect(find.textContaining(text), findsWidgets);
        expect(find.text('Coming next'), findsOneWidget);
      }, initial: prefs());
    });
  });
}
