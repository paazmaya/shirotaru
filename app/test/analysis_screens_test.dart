import 'dart:typed_data';

import 'package:fl_chart/fl_chart.dart';
import 'package:flutter/gestures.dart';
import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:shirotaru_app/app.dart';
import 'package:shirotaru_app/core/files/file_service.dart';
import 'package:shirotaru_app/core/router/router.dart';
import 'package:shirotaru_app/core/storage/preferences.dart';
import 'package:shirotaru_app/core/storage/providers.dart';
import 'package:shirotaru_bridge/shirotaru_bridge.dart' as core;
import 'package:shirotaru_app/features/analysis/analysis_providers.dart';
import 'package:shirotaru_app/widgets/stick_3d_view.dart';
import 'package:shirotaru_app/widgets/time_scrubber.dart';

import 'support/fake_analysis.dart';
import 'support/fakes.dart';
import 'support/harness.dart';

final _prefs = AppPrefs.defaults.set(Prefs.welcomeDone, true);

void testApp(
  String name,
  Future<void> Function(WidgetTester tester, TestEnv env) body, {
  AppPrefs? initial,
}) {
  testWidgets(name, (tester) async {
    final env = TestEnv(initial: initial ?? _prefs);
    try {
      await body(tester, env);
    } finally {
      await tester.pumpWidget(const SizedBox());
      await tester.pump(const Duration(seconds: 1));
      await tester.runAsync(env.dispose);
    }
  });
}

ProviderContainer containerOf(WidgetTester tester) =>
    ProviderScope.containerOf(tester.element(find.byType(ShirotaruApp)));

String locationOf(WidgetTester tester) {
  final router = containerOf(tester).read(routerProvider);
  return router.routerDelegate.currentConfiguration.uri.toString();
}

/// Bridge whose sessions are made of formulas; each id gets its own
/// [FakeAnalysis] from [make].
FakeRustBridge bridgeOf(
  Map<String, FakeAnalysis> sessions, {
  List<String>? opened,
}) => FakeRustBridge(
  onOpen: (id, bytes) async {
    opened?.add(id);
    return sessions[id] ?? FakeAnalysis(id: id);
  },
);

Future<void> seed(WidgetTester tester, TestEnv env, List<String> ids) =>
    tester.runAsync(() async {
      for (final id in ids) {
        await env.addSession(
          id,
          name: 'Session $id',
          raw: Uint8List.fromList([1, 2, 3]),
        );
      }
    });

/// Opens the sheet with the less used chart controls on a phone-sized window
/// (a wide window shows them in place).
Future<void> openOptions(WidgetTester tester) async {
  final tile = find.text('Options');
  if (tile.evaluate().isNotEmpty) {
    await tester.tap(tile);
    await tester.pumpAndSettle();
  }
}

/// The open-session futures complete on the real event loop.
Future<void> loaded(WidgetTester tester) async {
  await tester.runAsync(
    () => Future<void>.delayed(const Duration(milliseconds: 50)),
  );
  await tester.pumpAndSettle();
}

void main() {
  group('import screen', () {
    testApp('a single file is stored and opened', (tester, env) async {
      final files = FakeFileService(picks: [PickedFile('a.zip', Uint8List(4))]);
      final bridge = FakeRustBridge(
        onImport: (_, _, _) async => importedSession('s1', name: 'From file'),
      );
      await pumpApp(
        tester,
        env,
        initialLocation: '/sessions/import',
        bridge: bridge,
        overrides: [fileServiceProvider.overrideWithValue(files)],
      );
      expect(find.text('Import sessions'), findsWidgets);
      expect(find.text('Drop files here'), findsWidgets);
      await tester.tap(find.text('Choose files'));
      await tester.runAsync(
        () => Future<void>.delayed(const Duration(milliseconds: 20)),
      );
      await tester.pumpAndSettle();
      expect(locationOf(tester), '/sessions/s1');
      expect(files.pickCalls, 1);
      expect(find.text('From file'), findsWidgets);
    });

    testApp('several files list one result each with their reasons', (
      tester,
      env,
    ) async {
      final files = FakeFileService(
        picks: [
          PickedFile('good.zip', Uint8List.fromList([1])),
          PickedFile('bad.csv', Uint8List.fromList([2])),
          PickedFile('plain.zip', Uint8List.fromList([3])),
        ],
      );
      final bridge = FakeRustBridge(
        onImport: (bytes, _, _) async {
          switch (bytes.first) {
            case 1:
              return importedSession('g1');
            case 2:
              throw const core.BridgeError.import_(
                message: 'bad cell',
                line: 12,
              );
            default:
              return importedSession('g3', approximate: true, schemaV1: true);
          }
        },
      );
      await pumpApp(
        tester,
        env,
        initialLocation: '/sessions/import',
        bridge: bridge,
        overrides: [fileServiceProvider.overrideWithValue(files)],
      );
      await tester.tap(find.text('Choose files'));
      await tester.runAsync(
        () => Future<void>.delayed(const Duration(milliseconds: 20)),
      );
      await tester.pumpAndSettle();
      expect(locationOf(tester), '/sessions/import');
      expect(find.text('Imported: good.zip'), findsOneWidget);
      expect(find.text('Could not import: bad.csv'), findsOneWidget);
      expect(find.text('Line 12: bad cell'), findsOneWidget);
      expect(
        find.text('No metadata: the replay is approximate.'),
        findsOneWidget,
      );
      expect(
        find.text('Old format without magnetometer data: gyro only.'),
        findsOneWidget,
      );
      expect(find.text('Open'), findsNWidgets(2));
      expect(find.text('Import more'), findsOneWidget);
    });

    testApp('cancelling the dialog changes nothing', (tester, env) async {
      final files = FakeFileService();
      await pumpApp(
        tester,
        env,
        initialLocation: '/sessions/import',
        overrides: [fileServiceProvider.overrideWithValue(files)],
      );
      await tester.tap(find.text('Choose files'));
      await tester.pumpAndSettle();
      expect(files.pickCalls, 1);
      expect(find.text('Import more'), findsNothing);
    });
  });

  group('export', () {
    testApp('Export asks for the format and saves the CSV with its metadata', (
      tester,
      env,
    ) async {
      await seed(tester, env, ['s1']);
      final a = FakeAnalysis(id: 's1');
      final files = FakeFileService();
      await pumpApp(
        tester,
        env,
        initialLocation: '/sessions/s1',
        bridge: bridgeOf({'s1': a}),
        overrides: [fileServiceProvider.overrideWithValue(files)],
      );
      await tester.tap(find.byTooltip('Export'));
      await tester.pumpAndSettle();
      expect(find.text('ZIP with metadata'), findsOneWidget);
      expect(
        find.text('The metadata file is saved next to the CSV.'),
        findsOneWidget,
      );
      await tester.tap(find.text('Plain CSV'));
      await tester.runAsync(
        () => Future<void>.delayed(const Duration(milliseconds: 20)),
      );
      await tester.pumpAndSettle();
      expect(files.saved.keys, ['shirotaru_x.csv', 'shirotaru_x_meta.json']);
      expect(find.text('Export saved'), findsOneWidget);
      expect(a.lastExport!.format.name, 'csv');
    });

    testApp('the default format of Settings is pre-selected', (
      tester,
      env,
    ) async {
      await seed(tester, env, ['s1']);
      await pumpApp(
        tester,
        env,
        initialLocation: '/sessions/s1',
        bridge: bridgeOf({}),
      );
      await tester.tap(find.byTooltip('Export'));
      await tester.pumpAndSettle();
      final zip = tester.widget<ListTile>(
        find.widgetWithText(ListTile, 'ZIP with metadata'),
      );
      expect(zip.selected, isTrue);
    });

    testApp('cancelling the save dialog ends quietly', (tester, env) async {
      await seed(tester, env, ['s1']);
      final files = FakeFileService(saveAnswers: [false]);
      await pumpApp(
        tester,
        env,
        initialLocation: '/sessions/s1',
        bridge: bridgeOf({}),
        overrides: [fileServiceProvider.overrideWithValue(files)],
      );
      await tester.tap(find.byTooltip('Export'));
      await tester.pumpAndSettle();
      await tester.tap(find.text('ZIP with metadata'));
      await tester.runAsync(
        () => Future<void>.delayed(const Duration(milliseconds: 20)),
      );
      await tester.pumpAndSettle();
      expect(files.saved, isEmpty);
      expect(find.text('Export saved'), findsNothing);
      expect(find.text('Could not export this session'), findsNothing);
    });

    testApp('a failing export says so', (tester, env) async {
      await seed(tester, env, ['s1']);
      await pumpApp(
        tester,
        env,
        initialLocation: '/sessions/s1',
        bridge: FakeRustBridge(onOpen: (_, _) async => throw StateError('no')),
      );
      await tester.tap(find.byTooltip('Export'));
      await tester.pumpAndSettle();
      await tester.tap(find.text('ZIP with metadata'));
      await tester.runAsync(
        () => Future<void>.delayed(const Duration(milliseconds: 20)),
      );
      await tester.pumpAndSettle();
      expect(find.text('Could not export this session'), findsOneWidget);
    });

    testApp('selected sessions are exported one after the other', (
      tester,
      env,
    ) async {
      await seed(tester, env, ['s1', 's2']);
      final files = FakeFileService();
      await pumpApp(
        tester,
        env,
        initialLocation: '/sessions',
        bridge: bridgeOf({}),
        overrides: [fileServiceProvider.overrideWithValue(files)],
      );
      await tester.longPress(find.text('Session s1'));
      await tester.pumpAndSettle();
      await tester.tap(find.text('Session s2'));
      await tester.pumpAndSettle();
      expect(find.text('2 selected'), findsOneWidget);
      await tester.tap(find.byTooltip('Export'));
      await tester.pumpAndSettle();
      await tester.tap(find.text('ZIP with metadata'));
      await tester.runAsync(
        () => Future<void>.delayed(const Duration(milliseconds: 50)),
      );
      await tester.pumpAndSettle();
      // Both exports are named alike by the fake, so one entry remains, but
      // the success message proves the loop finished.
      expect(find.text('Export saved'), findsOneWidget);
    });
  });

  group('replay', () {
    testApp('shows the stick, its numbers and the approximate-trail label', (
      tester,
      env,
    ) async {
      await seed(tester, env, ['s1']);
      await pumpApp(
        tester,
        env,
        initialLocation: '/sessions/s1/replay',
        bridge: bridgeOf({'s1': FakeAnalysis(id: 's1')}),
      );
      await loaded(tester);
      expect(find.byType(Stick3DView), findsOneWidget);
      expect(find.text('Approximate tip path'), findsOneWidget);
      expect(find.text('Elevation'), findsOneWidget);
      // t = 0 is the start of a swing, so the elevation is zero.
      expect(find.text('0.00°'), findsWidgets);
      expect(find.text('00:00 of 00:09'), findsOneWidget);
      expect(find.text('Held by the magnetic field'), findsOneWidget);
    });

    testApp(
      'an imported session without metadata says the replay is approximate',
      (tester, env) async {
        await seed(tester, env, ['s1']);
        await pumpApp(
          tester,
          env,
          initialLocation: '/sessions/s1/replay',
          bridge: bridgeOf({'s1': FakeAnalysis(id: 's1', approximate: true)}),
        );
        await loaded(tester);
        expect(
          find.textContaining(
            'Imported without metadata: replay is approximate.',
          ),
          findsOneWidget,
        );
      },
    );

    testApp('Play moves the cursor and Pause stops it', (tester, env) async {
      await seed(tester, env, ['s1']);
      await pumpApp(
        tester,
        env,
        initialLocation: '/sessions/s1/replay',
        bridge: bridgeOf({'s1': FakeAnalysis(id: 's1')}),
      );
      await loaded(tester);
      final c = containerOf(tester);
      await tester.tap(find.byTooltip('Play'));
      await tester.pump();
      await tester.pump(const Duration(seconds: 2));
      final moved = c.read(cursorProvider('s1'));
      expect(moved, greaterThan(1.5));
      expect(find.byTooltip('Pause'), findsOneWidget);
      await tester.tap(find.byTooltip('Pause'));
      await tester.pump();
      final at = c.read(cursorProvider('s1'));
      await tester.pump(const Duration(seconds: 1));
      expect(c.read(cursorProvider('s1')), at);
      expect(find.byTooltip('Play'), findsOneWidget);
    });

    testApp('playback stops at the end and starts over from there', (
      tester,
      env,
    ) async {
      await seed(tester, env, ['s1']);
      await pumpApp(
        tester,
        env,
        initialLocation: '/sessions/s1/replay',
        bridge: bridgeOf({'s1': FakeAnalysis(id: 's1', startS: 0, endS: 2)}),
      );
      await loaded(tester);
      final c = containerOf(tester);
      await tester.tap(find.text('2×'));
      await tester.tap(find.byTooltip('Play'));
      await tester.pump();
      await tester.pump(const Duration(seconds: 3));
      await tester.pump(const Duration(seconds: 1));
      expect(c.read(cursorProvider('s1')), 2);
      expect(find.byTooltip('Play'), findsOneWidget);
      await tester.tap(find.byTooltip('Play'));
      await tester.pump();
      await tester.pump(const Duration(milliseconds: 500));
      expect(c.read(cursorProvider('s1')), lessThan(2));
      await tester.tap(find.byTooltip('Pause'));
      await tester.pump();
    });

    testApp('the scrubber seeks and the readouts follow', (tester, env) async {
      await seed(tester, env, ['s1']);
      await pumpApp(
        tester,
        env,
        initialLocation: '/sessions/s1/replay',
        bridge: bridgeOf({'s1': FakeAnalysis(id: 's1', startS: 0, endS: 8)}),
      );
      await loaded(tester);
      final c = containerOf(tester);
      c.read(cursorProvider('s1').notifier).set(0.25);
      await tester.pumpAndSettle();
      // sin(2π·0.25)·0.5 rad = 28.6° up.
      expect(find.text('28.6°'), findsWidgets);
      expect(find.text('00:00 of 00:08'), findsOneWidget);
    });

    testApp('a gap in the data shows no pose', (tester, env) async {
      await seed(tester, env, ['s1']);
      await pumpApp(
        tester,
        env,
        initialLocation: '/sessions/s1/replay',
        bridge: bridgeOf({
          's1': FakeAnalysis(id: 's1', startS: 0, endS: 8, gaps: [2, 3]),
        }),
      );
      await loaded(tester);
      containerOf(tester).read(cursorProvider('s1').notifier).set(2.5);
      await tester.pumpAndSettle();
      expect(find.text('–'), findsWidgets);
      expect(
        find.bySemanticsLabel('No pose at this moment (a gap in the data).'),
        findsOneWidget,
      );
    });

    testApp('camera presets can be chosen and dragging switches to Free', (
      tester,
      env,
    ) async {
      await seed(tester, env, ['s1']);
      await pumpApp(
        tester,
        env,
        initialLocation: '/sessions/s1/replay',
        bridge: bridgeOf({'s1': FakeAnalysis(id: 's1')}),
      );
      await loaded(tester);
      ChoiceChip chip(String label) =>
          tester.widget<ChoiceChip>(find.widgetWithText(ChoiceChip, label));
      expect(chip('Free').selected, isTrue);
      await tester.tap(find.text('Top'));
      await tester.pumpAndSettle();
      expect(chip('Top').selected, isTrue);
      expect(chip('Free').selected, isFalse);
      final view = tester.widget<Stick3DView>(find.byType(Stick3DView));
      expect(view.camera.elevationDeg, 89);
      await tester.drag(find.byType(Stick3DView), const Offset(60, 20));
      await tester.pumpAndSettle();
      expect(chip('Free').selected, isTrue);
      final turned = tester.widget<Stick3DView>(find.byType(Stick3DView));
      expect(turned.camera.azimuthDeg, isNot(180));
    });

    testApp('a session whose file is missing shows an empty state', (
      tester,
      env,
    ) async {
      await tester.runAsync(() => env.addSession('s1'));
      await pumpApp(
        tester,
        env,
        initialLocation: '/sessions/s1/replay',
        bridge: bridgeOf({}),
      );
      await loaded(tester);
      expect(
        find.text('This session has no usable motion data.'),
        findsOneWidget,
      );
    });

    testApp('wide windows put the numbers in a side panel', (
      tester,
      env,
    ) async {
      await seed(tester, env, ['s1']);
      await pumpApp(
        tester,
        env,
        size: const Size(1400, 900),
        initialLocation: '/sessions/s1/replay',
        bridge: bridgeOf({'s1': FakeAnalysis(id: 's1')}),
      );
      await loaded(tester);
      expect(find.byType(Stick3DView), findsOneWidget);
      expect(find.text('Camera'), findsOneWidget);
      expect(find.text('Elevation'), findsOneWidget);
    });

    testApp('a large trail is drawn within the detail level of Settings', (
      tester,
      env,
    ) async {
      await seed(tester, env, ['s1']);
      await pumpApp(
        tester,
        env,
        initialLocation: '/sessions/s1/replay',
        bridge: bridgeOf({'s1': FakeAnalysis(id: 's1')}),
      );
      await loaded(tester);
      expect(
        tester.widget<Stick3DView>(find.byType(Stick3DView)).trailPoints,
        600,
      );
      containerOf(tester)
          .read(prefsProvider.notifier)
          .setValue(Prefs.detail3d, 'low');
      await tester.pumpAndSettle();
      expect(
        tester.widget<Stick3DView>(find.byType(Stick3DView)).trailPoints,
        200,
      );
    });

    testApp('the scrubber marks gaps and offers four speeds', (
      tester,
      env,
    ) async {
      await seed(tester, env, ['s1']);
      await pumpApp(
        tester,
        env,
        initialLocation: '/sessions/s1/replay',
        bridge: bridgeOf({
          's1': FakeAnalysis(id: 's1', gaps: [2, 3]),
        }),
      );
      await loaded(tester);
      final scrubber = tester.widget<TimeScrubber>(find.byType(TimeScrubber));
      expect(scrubber.gaps, [2, 3]);
      expect(scrubber.events.single.kind, 'session_zero');
      for (final s in ['0.25×', '0.5×', '1×', '2×']) {
        expect(find.text(s), findsOneWidget);
      }
    });
  });

  group('charts', () {
    testApp('without sessions the workspace explains how to start', (
      tester,
      env,
    ) async {
      await pumpApp(tester, env, initialLocation: '/charts');
      expect(find.text('Pick sessions to chart'), findsOneWidget);
      expect(find.text('Add a session'), findsOneWidget);
    });

    testApp('a session in the URL is charted with a spelled-out legend', (
      tester,
      env,
    ) async {
      await seed(tester, env, ['s1']);
      await pumpApp(
        tester,
        env,
        initialLocation: '/charts?s=s1&y=stick.gyro_si.mag',
        bridge: bridgeOf({'s1': FakeAnalysis(id: 's1')}),
      );
      await loaded(tester);
      expect(find.byType(LineChart), findsOneWidget);
      expect(
        find.textContaining('Angular rate magnitude (combined)'),
        findsWidgets,
      );
      expect(find.text('°/s'), findsWidgets, reason: 'unit of the axis');
    });

    testApp('with nothing picked the starting series is shown', (
      tester,
      env,
    ) async {
      await seed(tester, env, ['s1']);
      await pumpApp(
        tester,
        env,
        initialLocation: '/charts?s=s1',
        bridge: bridgeOf({}),
      );
      await loaded(tester);
      expect(find.byType(LineChart), findsOneWidget);
    });

    testApp('overlaid sessions are told apart in the legend by name and end', (
      tester,
      env,
    ) async {
      await seed(tester, env, ['s1', 's2']);
      await pumpApp(
        tester,
        env,
        size: const Size(1400, 900),
        initialLocation:
            '/charts?s=s1,s2&y=red.gyro_si.x,blue.gyro_si.x&tips=separate',
        bridge: bridgeOf({}),
      );
      await loaded(tester);
      expect(
        find.textContaining('Session s1 · Angular rate X (Red end)'),
        findsWidgets,
      );
      expect(
        find.textContaining('Session s2 · Angular rate X (Blue end)'),
        findsWidgets,
      );
      final chart = tester.widget<LineChart>(find.byType(LineChart));
      expect(chart.data.lineBarsData.length, 4);
      // Overlay colours are the session tints, ends are markers.
      expect(chart.data.lineBarsData.every((b) => b.dotData.show), isTrue);
    });

    testApp('the data table repeats the numbers as text', (tester, env) async {
      await seed(tester, env, ['s1']);
      await pumpApp(
        tester,
        env,
        initialLocation: '/charts?s=s1&y=stick.accuracy',
        bridge: bridgeOf({'s1': FakeAnalysis(id: 's1')}),
      );
      await loaded(tester);
      await tester.tap(find.text('Data table'));
      await tester.pumpAndSettle();
      expect(find.byType(DataTable), findsOneWidget);
      expect(find.text('Lowest'), findsOneWidget);
      expect(find.text('Mean'), findsOneWidget);
      expect(
        find.textContaining('Session s1 · Accuracy (combined)'),
        findsWidgets,
      );
    });

    testApp('every change of the chart is written to the address', (
      tester,
      env,
    ) async {
      await seed(tester, env, ['s1']);
      await pumpApp(
        tester,
        env,
        initialLocation: '/charts?s=s1&y=stick.gyro_si.mag&tips=combined',
        bridge: bridgeOf({}),
      );
      await loaded(tester);
      await openOptions(tester);
      await tester.tap(find.text('Both'));
      await tester.pumpAndSettle();
      expect(locationOf(tester), contains('tips=both'));
      await tester.tap(find.text('Separate'));
      await tester.pumpAndSettle();
      expect(locationOf(tester), contains('tips=separate'));
      // Close the sheet, then remove the session: the empty state remains.
      await tester.tapAt(const Offset(200, 20));
      await tester.pumpAndSettle();
      await tester.tap(find.byTooltip('Remove Session s1'));
      await tester.pumpAndSettle();
      expect(locationOf(tester), isNot(contains('s=s1')));
      expect(find.text('Pick sessions to chart'), findsOneWidget);
    });

    testApp('the defaults of Settings › Charts apply to a bare address', (
      tester,
      env,
    ) async {
      await seed(tester, env, ['s1']);
      await pumpApp(
        tester,
        env,
        initialLocation: '/charts?s=s1&y=red.gyro_si.x',
        bridge: bridgeOf({}),
      );
      await loaded(tester);
      expect(find.textContaining('Angular rate X (Red end)'), findsWidgets);
      expect(find.textContaining('(combined)'), findsNothing);
    }, initial: _prefs.set(Prefs.tipsMode, 'separate'));

    testApp('Combined, the default, maps a tip series to the stick', (
      tester,
      env,
    ) async {
      await seed(tester, env, ['s1']);
      await pumpApp(
        tester,
        env,
        initialLocation: '/charts?s=s1&y=red.gyro_si.x',
        bridge: bridgeOf({}),
      );
      await loaded(tester);
      expect(find.textContaining('Angular rate X (combined)'), findsWidgets);
    });

    testApp('the series picker refuses a third unit with an explanation', (
      tester,
      env,
    ) async {
      await seed(tester, env, ['s1']);
      await pumpApp(
        tester,
        env,
        initialLocation:
            '/charts?s=s1&y=red.accel_si.x,red.gyro_si.x&tips=separate',
        bridge: bridgeOf({}),
      );
      await loaded(tester);
      await tester.tap(find.text('Choose series'));
      await tester.pumpAndSettle();
      final target = find.byKey(const ValueKey('pick-red.mag_si.x'));
      await tester.scrollUntilVisible(
        target,
        200,
        scrollable: find
            .descendant(
              of: find.byType(BottomSheet),
              matching: find.byType(Scrollable),
            )
            .first,
      );
      await tester.tap(target);
      await tester.pumpAndSettle();
      expect(
        find.text('A chart can show two different units at most.'),
        findsOneWidget,
      );
      expect(tester.widget<FilterChip>(target).selected, isFalse);
    });

    testApp('a series can be added and removed in the picker', (
      tester,
      env,
    ) async {
      await seed(tester, env, ['s1']);
      await pumpApp(
        tester,
        env,
        initialLocation: '/charts?s=s1&y=red.accel_si.x&tips=separate',
        bridge: bridgeOf({}),
      );
      await loaded(tester);
      await tester.tap(find.text('Choose series'));
      await tester.pumpAndSettle();
      final y = find.byKey(const ValueKey('pick-red.accel_si.y'));
      await tester.scrollUntilVisible(
        y,
        200,
        scrollable: find
            .descendant(
              of: find.byType(BottomSheet),
              matching: find.byType(Scrollable),
            )
            .first,
      );
      await tester.tap(y);
      await tester.pumpAndSettle();
      expect(tester.widget<FilterChip>(y).selected, isTrue);
      await tester.tap(y);
      await tester.pumpAndSettle();
      expect(tester.widget<FilterChip>(y).selected, isFalse);
    });

    testApp('a preset is saved by name and reopens on other sessions', (
      tester,
      env,
    ) async {
      await seed(tester, env, ['s1', 's2']);
      await pumpApp(
        tester,
        env,
        initialLocation: '/charts?s=s1&y=stick.gyro_si.mag&tips=both',
        bridge: bridgeOf({}),
      );
      await loaded(tester);
      await openOptions(tester);
      await tester.tap(find.text('Save as preset'));
      await tester.pumpAndSettle();
      await tester.enterText(find.byType(TextField).last, 'Swing rate');
      await tester.tap(find.text('Done'));
      await tester.pumpAndSettle();
      expect(find.text('Preset saved'), findsOneWidget);
      await tester.tapAt(const Offset(200, 20));
      await tester.pumpAndSettle();
      final presets = (await tester.runAsync(
        () => env.db.watchChartPresets().first,
      ))!;
      expect(presets.single.name, 'Swing rate');
      final router = containerOf(tester).read(routerProvider);
      router.go('/charts/presets/${presets.single.id}?s=s2');
      await loaded(tester);
      expect(find.byType(LineChart), findsOneWidget);
      expect(find.textContaining('Session s2'), findsWidgets);
      // Both: the combined series and nothing else here, because the pick
      // was already a stick series.
      expect(
        find.textContaining('Angular rate magnitude (combined)'),
        findsWidgets,
      );
    });

    testApp('an unknown preset is explained', (tester, env) async {
      await pumpApp(tester, env, initialLocation: '/charts/presets/none');
      await tester.pumpAndSettle();
      expect(find.text('This preset is not on this device.'), findsOneWidget);
      await tester.tap(find.text('Charts').last);
      await tester.pumpAndSettle();
      expect(locationOf(tester), '/charts');
    });

    testApp('the presets menu appears once one exists and opens it', (
      tester,
      env,
    ) async {
      await seed(tester, env, ['s1']);
      await tester.runAsync(
        () => env.db.putChartPreset(
          id: 'p1',
          name: 'Mine',
          json: '{"y":["stick.accuracy"],"tips":"both"}',
          nowMs: 1,
        ),
      );
      await pumpApp(
        tester,
        env,
        initialLocation: '/charts?s=s1&y=stick.gyro_si.mag',
        bridge: bridgeOf({}),
      );
      await loaded(tester);
      await openOptions(tester);
      await tester.tap(find.text('Presets'));
      await tester.pumpAndSettle();
      await tester.tap(find.text('Mine'));
      await tester.pumpAndSettle();
      expect(locationOf(tester), '/charts/presets/p1?s=s1');
    });

    testApp('a refused series shows an error instead of a chart', (
      tester,
      env,
    ) async {
      await seed(tester, env, ['s1']);
      await pumpApp(
        tester,
        env,
        initialLocation: '/charts?s=s1&y=stick.accuracy',
        bridge: FakeRustBridge(onOpen: (id, _) async => _RefusingAnalysis()),
      );
      await loaded(tester);
      expect(find.text('These series could not be read.'), findsOneWidget);
    });

    testApp('two sessions get a time offset field for the second', (
      tester,
      env,
    ) async {
      await seed(tester, env, ['s1', 's2']);
      final second = FakeAnalysis(id: 's2');
      await pumpApp(
        tester,
        env,
        size: const Size(1400, 900),
        initialLocation: '/charts?s=s1,s2&y=stick.accuracy',
        bridge: bridgeOf({'s2': second}),
      );
      await loaded(tester);
      final field = find.byKey(const ValueKey('offset-s2'));
      expect(field, findsOneWidget);
      await tester.enterText(field, '1,5');
      await tester.testTextInput.receiveAction(TextInputAction.done);
      await tester.pumpAndSettle();
      expect(locationOf(tester), contains('off=s2%3A1.5'));
    });

    testApp('the X axis can be another series, which makes a scatter', (
      tester,
      env,
    ) async {
      await seed(tester, env, ['s1']);
      await pumpApp(
        tester,
        env,
        initialLocation: '/charts?s=s1&y=stick.gyro_si.mag,stick.yaw_sigma&tips=combined&x=stick.yaw_sigma',
        bridge: bridgeOf({}),
      );
      await loaded(tester);
      final chart = tester.widget<LineChart>(find.byType(LineChart));
      expect(chart.data.lineBarsData.first.barWidth, 0);
      expect(chart.data.lineBarsData.first.dotData.show, isTrue);
      // No range slider in a scatter: the whole data set is drawn.
      expect(find.byType(RangeSlider), findsNothing);
    });

    testApp('the range handles zoom the chart and Show everything resets it', (
      tester,
      env,
    ) async {
      await seed(tester, env, ['s1']);
      final a = FakeAnalysis(id: 's1', startS: 0, endS: 10);
      await pumpApp(
        tester,
        env,
        initialLocation: '/charts?s=s1&y=stick.accuracy',
        bridge: bridgeOf({'s1': a}),
      );
      await loaded(tester);
      expect(a.queries.last.from, 0);
      expect(a.queries.last.to, 10);
      final slider = tester.widget<RangeSlider>(find.byType(RangeSlider));
      slider.onChanged!(const RangeValues(2, 5));
      await tester.pumpAndSettle();
      expect(a.queries.last.from, closeTo(2, 1e-9));
      expect(a.queries.last.to, closeTo(5, 1e-9));
      final chart = tester.widget<LineChart>(find.byType(LineChart));
      expect((chart.data.minX, chart.data.maxX), (2, 5));
      await tester.tap(find.byTooltip('Show everything'));
      await tester.pumpAndSettle();
      expect(a.queries.last.to, 10);
    });

    testApp('a scroll wheel zooms around the pointer', (tester, env) async {
      await seed(tester, env, ['s1']);
      final a = FakeAnalysis(id: 's1', startS: 0, endS: 10);
      await pumpApp(
        tester,
        env,
        initialLocation: '/charts?s=s1&y=stick.accuracy',
        bridge: bridgeOf({'s1': a}),
      );
      await loaded(tester);
      final centre = tester.getCenter(find.byType(LineChart));
      final pointer = TestPointer(1, PointerDeviceKind.mouse);
      await tester.sendEventToBinding(pointer.hover(centre));
      await tester.sendEventToBinding(pointer.scroll(const Offset(0, -400)));
      await tester.pumpAndSettle();
      final span = a.queries.last.to - a.queries.last.from;
      expect(span, lessThan(10));
      expect(span, greaterThan(1));
    });

    testApp('dragging pans the visible window', (tester, env) async {
      await seed(tester, env, ['s1']);
      final a = FakeAnalysis(id: 's1', startS: 0, endS: 10);
      await pumpApp(
        tester,
        env,
        initialLocation: '/charts?s=s1&y=stick.accuracy',
        bridge: bridgeOf({'s1': a}),
      );
      await loaded(tester);
      tester.widget<RangeSlider>(find.byType(RangeSlider)).onChanged!(
        const RangeValues(4, 6),
      );
      await tester.pumpAndSettle();
      await tester.drag(find.byType(LineChart), const Offset(-100, 0));
      await tester.pumpAndSettle();
      expect(a.queries.last.from, greaterThan(4));
      expect(a.queries.last.to - a.queries.last.from, closeTo(2, 1e-6));
    });
  });

  accessibilityTests();

  group('session chart tab', () {
    testApp('has this session selected and shares the cursor with the replay', (
      tester,
      env,
    ) async {
      await seed(tester, env, ['s1']);
      final a = FakeAnalysis(id: 's1', startS: 0, endS: 10);
      await pumpApp(
        tester,
        env,
        initialLocation: '/sessions/s1/chart',
        bridge: bridgeOf({'s1': a}),
      );
      await loaded(tester);
      expect(find.byType(LineChart), findsOneWidget);
      // The session cannot be swapped here.
      expect(find.text('Add a session'), findsNothing);
      final box = tester.getRect(find.byType(LineChart));
      await tester.tapAt(
        Offset(box.left + 56 + (box.width - 56 - 12) / 2, box.center.dy),
      );
      await tester.pumpAndSettle();
      expect(containerOf(tester).read(cursorProvider('s1')), closeTo(5, 0.2));
      // The replay shows the same instant.
      containerOf(tester).read(routerProvider).go('/sessions/s1/replay');
      await loaded(tester);
      expect(find.text('00:05 of 00:10'), findsOneWidget);
    });

    testApp('one fusion serves every tab', (tester, env) async {
      await seed(tester, env, ['s1']);
      final opened = <String>[];
      await pumpApp(
        tester,
        env,
        initialLocation: '/sessions/s1/replay',
        bridge: bridgeOf({}, opened: opened),
      );
      await loaded(tester);
      await tester.tap(find.text('Chart'));
      await loaded(tester);
      expect(opened, ['s1']);
    });
  });
}

/// Plan.md §15.8: the new screens meet the same guidelines as the rest, in
/// both themes and at 200 % text.
void accessibilityTests() {
  const routes = <String>[
    '/sessions/import',
    '/sessions/s1/replay',
    '/sessions/s1/chart',
    '/charts?s=s1,s2&y=red.gyro_si.x,stick.accuracy&tips=separate',
  ];
  for (final theme in ['light', 'dark']) {
    for (final route in routes) {
      testWidgets('$route in the $theme theme meets the guidelines', (
        tester,
      ) async {
        final handle = tester.ensureSemantics();
        final env = TestEnv(initial: _prefs.set(Prefs.theme, theme));
        try {
          await seed(tester, env, ['s1', 's2']);
          await pumpApp(
            tester,
            env,
            initialLocation: route,
            bridge: bridgeOf({
              's1': FakeAnalysis(id: 's1', gaps: [2, 3]),
            }),
          );
          await loaded(tester);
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

  for (final route in routes) {
    testWidgets('$route does not overflow at 200 % text on 320 dp', (
      tester,
    ) async {
      final env = TestEnv(initial: _prefs);
      try {
        await seed(tester, env, ['s1', 's2']);
        tester.platformDispatcher.textScaleFactorTestValue = 2;
        addTearDown(tester.platformDispatcher.clearTextScaleFactorTestValue);
        await pumpApp(
          tester,
          env,
          size: const Size(320, 640),
          initialLocation: route,
          bridge: bridgeOf({}),
        );
        await loaded(tester);
        expect(tester.takeException(), isNull);
      } finally {
        await tester.pumpWidget(const SizedBox());
        await tester.pump(const Duration(seconds: 1));
        await tester.runAsync(env.dispose);
      }
    });
  }
}

class _RefusingAnalysis extends FakeAnalysis {
  @override
  List<core.ChartSeriesData> series({
    required List<String> keys,
    required core.FrameDto frame,
    required double fromS,
    required double toS,
    required int maxPoints,
  }) => throw core.BridgeError.unknownSeries(keys.first);
}
