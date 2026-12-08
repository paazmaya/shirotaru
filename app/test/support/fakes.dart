import 'dart:typed_data';

import 'package:shirotaru_app/core/files/file_service.dart';
import 'package:shirotaru_bridge/shirotaru_bridge.dart' as core;

/// File dialogs that answer from a script.
class FakeFileService implements FileService {
  /// Creates the fake; [picks] is what the user "chooses" next.
  FakeFileService({this.picks = const [], this.saveAnswers = const []});

  /// What [pickImportFiles] returns.
  List<PickedFile> picks;

  /// Answers of successive [saveFile] calls; `true` once the list runs out.
  List<bool> saveAnswers;

  /// Files saved so far, by name.
  final Map<String, Uint8List> saved = {};

  /// Number of picker openings.
  int pickCalls = 0;

  @override
  Future<List<PickedFile>> pickImportFiles() async {
    pickCalls++;
    return picks;
  }

  @override
  Future<bool> saveFile({
    required String fileName,
    required Uint8List bytes,
    required String mimeType,
  }) async {
    final answer = saved.length < saveAnswers.length
        ? saveAnswers[saved.length]
        : true;
    if (answer) saved[fileName] = bytes;
    return answer;
  }
}

/// An import result with sensible defaults.
core.ImportedSession importedSession(
  String id, {
  String name = 'Imported',
  bool approximate = false,
  bool schemaV1 = false,
  String ext = 'zip',
  String? startedAt = '2026-12-06T10:00:00+02:00',
  String? referenceUuid,
  double durationS = 12.5,
}) => core.ImportedSession(
  sessionId: id,
  approximate: approximate,
  schemaV1: schemaV1,
  name: name,
  notes: 'note',
  startedAt: startedAt,
  referenceUuid: referenceUuid,
  calibrationJson: '{"cal":1}',
  firmwareVersion: '0.3.1',
  durationS: durationS,
  gapCount: 2,
  canonicalBytes: Uint8List.fromList([9, 9, 9]),
  canonicalExtension: ext,
);
