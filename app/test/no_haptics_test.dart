import 'dart:io';

import 'package:flutter_test/flutter_test.dart';

/// Decision D34: there are no haptics anywhere, not even a call that could be
/// switched on later. This test, and the matching CI grep, guard it.
void main() {
  test('no source file calls a haptic or vibration API', () {
    final banned = RegExp(
      r'HapticFeedback|Vibration|vibrate\(|VIBRATE|Vibrator',
    );
    final roots = [Directory('lib'), Directory('../packages/shirotaru_ui/lib')];
    final offenders = <String>[];
    for (final root in roots.where((d) => d.existsSync())) {
      for (final f in root.listSync(recursive: true).whereType<File>()) {
        if (!f.path.endsWith('.dart')) continue;
        final text = f.readAsStringSync();
        // Comments may explain the rule.
        final code = text
            .split('\n')
            .where((l) => !l.trimLeft().startsWith('//'))
            .join('\n');
        if (banned.hasMatch(code)) offenders.add(f.path);
      }
    }
    expect(offenders, isEmpty);
  });

  test('the manifest requests no vibration permission', () {
    final manifests = [
      File('android/app/src/main/AndroidManifest.xml'),
      File('android/app/src/debug/AndroidManifest.xml'),
      File('android/app/src/profile/AndroidManifest.xml'),
    ].where((f) => f.existsSync());
    for (final m in manifests) {
      expect(m.readAsStringSync(), isNot(contains('VIBRATE')), reason: m.path);
    }
  });
}
