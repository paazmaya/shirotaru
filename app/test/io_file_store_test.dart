import 'dart:io';
import 'dart:typed_data';

import 'package:flutter_test/flutter_test.dart';
import 'package:shirotaru_app/core/storage/file_store_factory_io.dart';

void main() {
  late Directory dir;
  late IoFileStore fs;
  setUp(() {
    dir = Directory.systemTemp.createTempSync('shirotaru_files_');
    fs = IoFileStore(Directory('${dir.path}/sessions'));
  });
  tearDown(() => dir.deleteSync(recursive: true));

  test(
    'append-only files survive append, truncate, replace and delete',
    () async {
      expect(await fs.read('a.sbo'), isNull);
      expect(await fs.length('a.sbo'), 0);
      expect(await fs.totalBytes(), 0);
      await fs.append('a.sbo', Uint8List.fromList([1, 2, 3]));
      await fs.append('a.sbo', Uint8List.fromList([4, 5]));
      expect(await fs.read('a.sbo'), [1, 2, 3, 4, 5]);
      expect(await fs.length('a.sbo'), 5);
      expect(await fs.totalBytes(), 5);
      await fs.truncate('a.sbo', 3);
      expect(await fs.read('a.sbo'), [1, 2, 3]);
      await fs.truncate('a.sbo', 10);
      expect(await fs.read('a.sbo'), [1, 2, 3]);
      await fs.truncate('nothing.sbo', 1);
      await fs.write('a.sbo', Uint8List.fromList([9]));
      expect(await fs.read('a.sbo'), [9]);
      await fs.delete('a.sbo');
      await fs.delete('a.sbo');
      expect(await fs.read('a.sbo'), isNull);
    },
  );

  test('only plain file names are accepted', () async {
    for (final bad in ['../x', 'a/b', r'a\b']) {
      await expectLater(fs.read(bad), throwsArgumentError, reason: bad);
    }
  });
}
