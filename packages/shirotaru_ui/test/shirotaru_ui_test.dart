import 'dart:math' as math;

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:shirotaru_ui/shirotaru_ui.dart';

double luminance(Color c) {
  double channel(double v) =>
      v <= 0.03928 ? v / 12.92 : math.pow((v + 0.055) / 1.055, 2.4).toDouble();
  return 0.2126 * channel(c.r) + 0.7152 * channel(c.g) + 0.0722 * channel(c.b);
}

double contrast(Color a, Color b) {
  final la = luminance(a);
  final lb = luminance(b);
  return (math.max(la, lb) + 0.05) / (math.min(la, lb) + 0.05);
}

Widget host(Widget child, {Brightness brightness = Brightness.light}) =>
    MaterialApp(
      theme: buildShirotaruTheme(brightness),
      home: Scaffold(body: Center(child: child)),
    );

void main() {
  group('tokens (plan.md §4 and §15.8)', () {
    for (final (name, t) in [
      ('light', ShirotaruTokens.light),
      ('dark', ShirotaruTokens.dark),
    ]) {
      test('$name text and series colours are legible on both surfaces', () {
        for (final surface in [t.surface, t.surfaceRaised]) {
          expect(contrast(t.onSurface, surface), greaterThanOrEqualTo(4.5));
          expect(contrast(t.onSurfaceMuted, surface), greaterThanOrEqualTo(4.5));
          expect(contrast(t.stickRed, surface), greaterThanOrEqualTo(4.5));
          expect(contrast(t.stickBlue, surface), greaterThanOrEqualTo(4.5));
        }
      });

      test('$name overlay tints reach 4.5:1 on surfaceRaised', () {
        expect(t.overlays, hasLength(4));
        for (final c in t.overlays) {
          expect(contrast(c, t.surfaceRaised), greaterThanOrEqualTo(4.5));
        }
      });

      test('$name divider is decoration only', () {
        expect(contrast(t.divider, t.surfaceRaised), lessThan(1.5));
      });
    }

    test('red and blue are close in luminance, so identity is doubled', () {
      final t = ShirotaruTokens.light;
      expect((luminance(t.stickRed) - luminance(t.stickBlue)).abs(), lessThan(0.1));
    });

    test('the documented values are used', () {
      expect(ShirotaruTokens.light.surface, const Color(0xFFF7F7F7));
      expect(ShirotaruTokens.dark.surfaceRaised, const Color(0xFF1E1E1E));
      expect(ShirotaruTokens.light.stickRed, const Color(0xFFC62828));
      expect(ShirotaruTokens.dark.stickBlue, const Color(0xFF42A5F5));
    });

    test('they interpolate and copy', () {
      final mid = ShirotaruTokens.light.lerp(ShirotaruTokens.dark, 0.5);
      expect(mid.surface, isNot(ShirotaruTokens.light.surface));
      expect(mid.overlays, hasLength(4));
      expect(ShirotaruTokens.light.lerp(null, 0.5), ShirotaruTokens.light);
      expect(
        ShirotaruTokens.light.copyWith(accent: Colors.pink).accent,
        Colors.pink,
      );
      expect(ShirotaruTokens.light.copyWith().surface, ShirotaruTokens.light.surface);
    });

    testWidgets('the theme carries them and switches off press feedback', (
      tester,
    ) async {
      late ThemeData theme;
      await tester.pumpWidget(
        MaterialApp(
          theme: buildShirotaruTheme(Brightness.dark),
          home: Builder(
            builder: (context) {
              theme = Theme.of(context);
              expect(ShirotaruTokens.of(context), ShirotaruTokens.dark);
              return const SizedBox();
            },
          ),
        ),
      );
      expect(theme.brightness, Brightness.dark);
      expect(theme.listTileTheme.enableFeedback, isFalse);
      expect(theme.iconButtonTheme.style?.enableFeedback, isFalse);
      expect(theme.filledButtonTheme.style?.enableFeedback, isFalse);
      expect(theme.tooltipTheme.enableFeedback, isFalse);
      expect(theme.scaffoldBackgroundColor, ShirotaruTokens.dark.surface);
    });

    testWidgets('without the extension the light tokens are the fallback', (
      tester,
    ) async {
      late ShirotaruTokens tokens;
      await tester.pumpWidget(
        MaterialApp(
          home: Builder(
            builder: (context) {
              tokens = ShirotaruTokens.of(context);
              return const SizedBox();
            },
          ),
        ),
      );
      expect(tokens, ShirotaruTokens.light);
    });
  });

  group('breakpoints (plan.md §15.5)', () {
    test('the window classes start where Material 3 puts them', () {
      expect(Breakpoints.of(319), WindowClass.compact);
      expect(Breakpoints.of(599.9), WindowClass.compact);
      expect(Breakpoints.of(600), WindowClass.medium);
      expect(Breakpoints.of(839), WindowClass.medium);
      expect(Breakpoints.of(840), WindowClass.expanded);
      expect(Breakpoints.of(1199), WindowClass.expanded);
      expect(Breakpoints.of(1200), WindowClass.large);
      expect(Breakpoints.of(1599), WindowClass.large);
      expect(Breakpoints.of(1600), WindowClass.extraLarge);
    });

    test('each class says what it allows', () {
      expect(WindowClass.compact.usesRail, isFalse);
      expect(WindowClass.medium.usesRail, isTrue);
      expect(WindowClass.medium.hasPanes, isFalse);
      expect(WindowClass.expanded.hasPanes, isTrue);
      expect(WindowClass.expanded.labelledRail, isFalse);
      expect(WindowClass.large.labelledRail, isTrue);
      expect(WindowClass.extraLarge.labelledRail, isTrue);
    });

    testWidgets('the class of the window comes from its width', (tester) async {
      tester.view.physicalSize = const Size(900, 600);
      tester.view.devicePixelRatio = 1;
      addTearDown(tester.view.reset);
      late WindowClass seen;
      await tester.pumpWidget(
        MaterialApp(
          home: Builder(
            builder: (context) {
              seen = Breakpoints.ofContext(context);
              return const SizedBox();
            },
          ),
        ),
      );
      expect(seen, WindowClass.expanded);
    });
  });

  group('end identity is never colour alone', () {
    testWidgets('a badge has a letter, a marker shape and a name', (tester) async {
      final handle = tester.ensureSemantics();
      await tester.pumpWidget(
        host(
          const Column(
            children: [
              EndBadge(end: StickEnd.red, letter: 'R', name: 'Red end'),
              EndBadge(end: StickEnd.blue, letter: 'B', name: 'Blue end'),
            ],
          ),
        ),
      );
      expect(find.text('R'), findsOneWidget);
      expect(find.text('B'), findsOneWidget);
      expect(find.bySemanticsLabel('Red end'), findsOneWidget);
      // ● filled for red, ○ outlined for blue.
      final boxes = tester
          .widgetList<Container>(find.byType(Container))
          .map((c) => c.decoration)
          .whereType<BoxDecoration>()
          .where((d) => d.shape == BoxShape.circle)
          .toList();
      expect(boxes[0].color, ShirotaruTokens.light.stickRed);
      expect(boxes[1].color, Colors.transparent);
      handle.dispose();
    });

    testWidgets('the legend spells both ends out', (tester) async {
      await tester.pumpWidget(
        host(
          const EndLegend(
            redLetter: '赤',
            redName: '赤側',
            blueLetter: '青',
            blueName: '青側',
          ),
        ),
      );
      expect(find.text('赤 · 赤側'), findsOneWidget);
      expect(find.text('青 · 青側'), findsOneWidget);
    });
  });

  group('shared widgets', () {
    testWidgets('a banner shows its text and runs its one action', (tester) async {
      var pressed = 0;
      await tester.pumpWidget(
        host(
          AppBanner(
            icon: Icons.warning_amber,
            message: 'Phone link interrupted.',
            actionLabel: 'Open',
            onAction: () => pressed++,
          ),
        ),
      );
      expect(find.text('Phone link interrupted.'), findsOneWidget);
      await tester.tap(find.text('Open'));
      expect(pressed, 1);
    });

    testWidgets('a banner without an action has no button', (tester) async {
      await tester.pumpWidget(
        host(const AppBanner(icon: Icons.info_outline, message: 'Hello')),
      );
      expect(find.byType(TextButton), findsNothing);
    });

    testWidgets('empty, error and loading states say what to do', (tester) async {
      var retried = 0;
      await tester.pumpWidget(
        host(
          Column(
            children: [
              const SizedBox(height: 200, child: EmptyState(title: 'Nothing', message: 'Add one')),
              SizedBox(
                height: 200,
                child: ErrorState(
                  title: 'Failed',
                  message: 'Try again',
                  actionLabel: 'Retry',
                  onAction: () => retried++,
                ),
              ),
              const SizedBox(height: 100, child: LoadingState(label: 'Loading…')),
            ],
          ),
        ),
      );
      expect(find.text('Nothing'), findsOneWidget);
      expect(find.text('Add one'), findsOneWidget);
      await tester.tap(find.text('Retry'));
      expect(retried, 1);
      expect(find.byType(CircularProgressIndicator), findsOneWidget);
      expect(find.text('Loading…'), findsOneWidget);
    });

    testWidgets('the big action button is at least 72 dp tall', (tester) async {
      var pressed = false;
      await tester.pumpWidget(
        host(
          BigActionButton(
            label: 'Record',
            icon: Icons.fiber_manual_record,
            onPressed: () => pressed = true,
          ),
        ),
      );
      expect(tester.getSize(find.byType(FilledButton)).height, greaterThanOrEqualTo(72));
      await tester.tap(find.text('Record'));
      expect(pressed, isTrue);
    });

    testWidgets('the quiet variant is an outlined button, disabled without a handler', (
      tester,
    ) async {
      await tester.pumpWidget(
        host(const BigActionButton(label: 'Cancel', onPressed: null, tonal: true)),
      );
      expect(find.byType(OutlinedButton), findsOneWidget);
      expect(
        tester.widget<OutlinedButton>(find.byType(OutlinedButton)).onPressed,
        isNull,
      );
    });
  });

  group('setting tiles', () {
    testWidgets('a switch reports its new value', (tester) async {
      bool? value;
      await tester.pumpWidget(
        host(
          SwitchSettingTile(
            title: 'Auto',
            help: 'Help text',
            value: false,
            onChanged: (v) => value = v,
          ),
        ),
      );
      expect(find.text('Help text'), findsOneWidget);
      await tester.tap(find.byType(SwitchListTile));
      expect(value, isTrue);
    });

    testWidgets('a slider shows its value as text and clamps it', (tester) async {
      double? moved;
      await tester.pumpWidget(
        host(
          SliderSettingTile(
            title: 'Volume',
            help: 'Quiet to loud',
            value: 5,
            min: 0,
            max: 1,
            valueLabel: '100 %',
            onChanged: (v) => moved = v,
          ),
        ),
      );
      expect(find.text('100 %'), findsWidgets);
      expect(tester.widget<Slider>(find.byType(Slider)).value, 1);
      tester.widget<Slider>(find.byType(Slider)).onChanged!(0.4);
      expect(moved, 0.4);
    });

    testWidgets('a choice marks the selected value and changes it', (tester) async {
      String? chosen;
      await tester.pumpWidget(
        host(
          ChoiceSettingTile<String>(
            title: 'Theme',
            help: 'Pick one',
            value: 'a',
            choices: const [SettingChoice('a', 'A'), SettingChoice('b', 'B')],
            onChanged: (v) => chosen = v,
          ),
        ),
      );
      expect(
        tester.widget<ChoiceChip>(find.widgetWithText(ChoiceChip, 'A')).selected,
        isTrue,
      );
      await tester.tap(find.text('B'));
      expect(chosen, 'b');
    });

    testWidgets('a navigation tile opens its page', (tester) async {
      var opened = false;
      await tester.pumpWidget(
        host(
          NavSettingTile(
            icon: Icons.info,
            title: 'About',
            help: 'Versions',
            onTap: () => opened = true,
          ),
        ),
      );
      await tester.tap(find.text('About'));
      expect(opened, isTrue);
      expect(find.byIcon(Icons.chevron_right), findsOneWidget);
    });
  });
}
