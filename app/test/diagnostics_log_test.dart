import 'package:flutter_test/flutter_test.dart';
import 'package:shirotaru_app/core/logging/app_error.dart';
import 'package:shirotaru_app/core/logging/diagnostics_log.dart';
import 'package:shirotaru_bridge/shirotaru_bridge.dart';

void main() {
  test('keeps the newest 500 entries and dumps them as text', () {
    var tick = 0;
    final log = DiagnosticsLog(
      clock: () => DateTime.utc(2026, 12, 7, 0, 0, tick++),
    );
    var notified = 0;
    log.addListener(() => notified++);
    for (var i = 0; i < 520; i++) {
      log.info('test', 'entry $i');
    }
    expect(log.entries, hasLength(500));
    expect(log.entries.first.message, 'entry 20');
    expect(log.entries.last.message, 'entry 519');
    expect(notified, 520);
    log.warning('ble', 'slow', 'timeout');
    log.error('bridge', 'broken', StateError('x'));
    final text = log.dump();
    expect(text, contains('WARNING ble: slow (timeout)'));
    expect(text, contains('ERROR bridge: broken'));
    log.clear();
    expect(log.entries, isEmpty);
    expect(log.dump(), isEmpty);
  });

  test('entries are immutable views', () {
    final log = DiagnosticsLog()..info('a', 'b');
    expect(() => log.entries.clear(), throwsUnsupportedError);
  });

  test('errors describe themselves', () {
    expect(const BleError('off').description, contains('off'));
    expect(
      const ProtocolVersionMismatch(found: 2, expected: 1).toString(),
      contains('2'),
    );
    expect(const StorageError('disk').description, contains('disk'));
    expect(const ImportError('bad', line: 4).description, contains('line 4'));
    expect(const ImportError('bad').description, isNot(contains('line')));
    expect(AppError.from(const BleError('x')), isA<BleError>());
    expect(AppError.from(StateError('s')), isA<StorageError>());
    expect(AppError.from(const BridgeError.noPose()), isA<BridgeFailure>());
    expect(const BridgeFailure(BridgeError.noPose()).description, isNotEmpty);
  });
}
