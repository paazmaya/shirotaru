// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'database.dart';

// ignore_for_file: type=lint
class $SessionsTable extends Sessions with TableInfo<$SessionsTable, Session> {
  @override
  final GeneratedDatabase attachedDatabase;
  final String? _alias;
  $SessionsTable(this.attachedDatabase, [this._alias]);
  static const VerificationMeta _idMeta = const VerificationMeta('id');
  @override
  late final GeneratedColumn<String> id = GeneratedColumn<String>(
    'id',
    aliasedName,
    false,
    type: DriftSqlType.string,
    requiredDuringInsert: true,
  );
  static const VerificationMeta _ownerIdMeta = const VerificationMeta(
    'ownerId',
  );
  @override
  late final GeneratedColumn<String> ownerId = GeneratedColumn<String>(
    'owner_id',
    aliasedName,
    true,
    type: DriftSqlType.string,
    requiredDuringInsert: false,
  );
  static const VerificationMeta _nameMeta = const VerificationMeta('name');
  @override
  late final GeneratedColumn<String> name = GeneratedColumn<String>(
    'name',
    aliasedName,
    false,
    type: DriftSqlType.string,
    requiredDuringInsert: false,
    defaultValue: const Constant(''),
  );
  static const VerificationMeta _notesMeta = const VerificationMeta('notes');
  @override
  late final GeneratedColumn<String> notes = GeneratedColumn<String>(
    'notes',
    aliasedName,
    false,
    type: DriftSqlType.string,
    requiredDuringInsert: false,
    defaultValue: const Constant(''),
  );
  static const VerificationMeta _startedAtMeta = const VerificationMeta(
    'startedAt',
  );
  @override
  late final GeneratedColumn<int> startedAt = GeneratedColumn<int>(
    'started_at',
    aliasedName,
    false,
    type: DriftSqlType.int,
    requiredDuringInsert: true,
  );
  static const VerificationMeta _durationMsMeta = const VerificationMeta(
    'durationMs',
  );
  @override
  late final GeneratedColumn<int> durationMs = GeneratedColumn<int>(
    'duration_ms',
    aliasedName,
    false,
    type: DriftSqlType.int,
    requiredDuringInsert: false,
    defaultValue: const Constant(0),
  );
  static const VerificationMeta _modeMeta = const VerificationMeta('mode');
  @override
  late final GeneratedColumn<String> mode = GeneratedColumn<String>(
    'mode',
    aliasedName,
    false,
    type: DriftSqlType.string,
    requiredDuringInsert: false,
    defaultValue: const Constant('free'),
  );
  static const VerificationMeta _followsIdMeta = const VerificationMeta(
    'followsId',
  );
  @override
  late final GeneratedColumn<String> followsId = GeneratedColumn<String>(
    'follows_id',
    aliasedName,
    true,
    type: DriftSqlType.string,
    requiredDuringInsert: false,
    defaultConstraints: GeneratedColumn.constraintIsAlways(
      'REFERENCES sessions (id) ON DELETE SET NULL',
    ),
  );
  static const VerificationMeta _timingSnapshotJsonMeta =
      const VerificationMeta('timingSnapshotJson');
  @override
  late final GeneratedColumn<String> timingSnapshotJson =
      GeneratedColumn<String>(
        'timing_snapshot_json',
        aliasedName,
        true,
        type: DriftSqlType.string,
        requiredDuringInsert: false,
      );
  static const VerificationMeta _scoringSnapshotJsonMeta =
      const VerificationMeta('scoringSnapshotJson');
  @override
  late final GeneratedColumn<String> scoringSnapshotJson =
      GeneratedColumn<String>(
        'scoring_snapshot_json',
        aliasedName,
        true,
        type: DriftSqlType.string,
        requiredDuringInsert: false,
      );
  static const VerificationMeta _calibrationJsonMeta = const VerificationMeta(
    'calibrationJson',
  );
  @override
  late final GeneratedColumn<String> calibrationJson = GeneratedColumn<String>(
    'calibration_json',
    aliasedName,
    false,
    type: DriftSqlType.string,
    requiredDuringInsert: false,
    defaultValue: const Constant('{}'),
  );
  static const VerificationMeta _firmwareVersionMeta = const VerificationMeta(
    'firmwareVersion',
  );
  @override
  late final GeneratedColumn<String> firmwareVersion = GeneratedColumn<String>(
    'firmware_version',
    aliasedName,
    false,
    type: DriftSqlType.string,
    requiredDuringInsert: false,
    defaultValue: const Constant(''),
  );
  static const VerificationMeta _topologyMeta = const VerificationMeta(
    'topology',
  );
  @override
  late final GeneratedColumn<String> topology = GeneratedColumn<String>(
    'topology',
    aliasedName,
    false,
    type: DriftSqlType.string,
    requiredDuringInsert: false,
    defaultValue: const Constant(''),
  );
  static const VerificationMeta _gapCountMeta = const VerificationMeta(
    'gapCount',
  );
  @override
  late final GeneratedColumn<int> gapCount = GeneratedColumn<int>(
    'gap_count',
    aliasedName,
    false,
    type: DriftSqlType.int,
    requiredDuringInsert: false,
    defaultValue: const Constant(0),
  );
  static const VerificationMeta _interruptedMeta = const VerificationMeta(
    'interrupted',
  );
  @override
  late final GeneratedColumn<bool> interrupted = GeneratedColumn<bool>(
    'interrupted',
    aliasedName,
    false,
    type: DriftSqlType.bool,
    requiredDuringInsert: false,
    defaultConstraints: GeneratedColumn.constraintIsAlways(
      'CHECK ("interrupted" IN (0, 1))',
    ),
    defaultValue: const Constant(false),
  );
  static const VerificationMeta _importedAtMeta = const VerificationMeta(
    'importedAt',
  );
  @override
  late final GeneratedColumn<int> importedAt = GeneratedColumn<int>(
    'imported_at',
    aliasedName,
    true,
    type: DriftSqlType.int,
    requiredDuringInsert: false,
  );
  static const VerificationMeta _accuracySummaryMeta = const VerificationMeta(
    'accuracySummary',
  );
  @override
  late final GeneratedColumn<double> accuracySummary = GeneratedColumn<double>(
    'accuracy_summary',
    aliasedName,
    true,
    type: DriftSqlType.double,
    requiredDuringInsert: false,
  );
  static const VerificationMeta _deletedAtMeta = const VerificationMeta(
    'deletedAt',
  );
  @override
  late final GeneratedColumn<int> deletedAt = GeneratedColumn<int>(
    'deleted_at',
    aliasedName,
    true,
    type: DriftSqlType.int,
    requiredDuringInsert: false,
  );
  static const VerificationMeta _referenceUuidMeta = const VerificationMeta(
    'referenceUuid',
  );
  @override
  late final GeneratedColumn<String> referenceUuid = GeneratedColumn<String>(
    'reference_uuid',
    aliasedName,
    true,
    type: DriftSqlType.string,
    requiredDuringInsert: false,
  );
  static const VerificationMeta _savedScoresJsonMeta = const VerificationMeta(
    'savedScoresJson',
  );
  @override
  late final GeneratedColumn<String> savedScoresJson = GeneratedColumn<String>(
    'saved_scores_json',
    aliasedName,
    true,
    type: DriftSqlType.string,
    requiredDuringInsert: false,
  );
  static const VerificationMeta _approximateReplayMeta = const VerificationMeta(
    'approximateReplay',
  );
  @override
  late final GeneratedColumn<bool> approximateReplay = GeneratedColumn<bool>(
    'approximate_replay',
    aliasedName,
    false,
    type: DriftSqlType.bool,
    requiredDuringInsert: false,
    defaultConstraints: GeneratedColumn.constraintIsAlways(
      'CHECK ("approximate_replay" IN (0, 1))',
    ),
    defaultValue: const Constant(false),
  );
  static const VerificationMeta _rawFileMeta = const VerificationMeta(
    'rawFile',
  );
  @override
  late final GeneratedColumn<String> rawFile = GeneratedColumn<String>(
    'raw_file',
    aliasedName,
    false,
    type: DriftSqlType.string,
    requiredDuringInsert: false,
    defaultValue: const Constant(''),
  );
  @override
  List<GeneratedColumn> get $columns => [
    id,
    ownerId,
    name,
    notes,
    startedAt,
    durationMs,
    mode,
    followsId,
    timingSnapshotJson,
    scoringSnapshotJson,
    calibrationJson,
    firmwareVersion,
    topology,
    gapCount,
    interrupted,
    importedAt,
    accuracySummary,
    deletedAt,
    referenceUuid,
    savedScoresJson,
    approximateReplay,
    rawFile,
  ];
  @override
  String get aliasedName => _alias ?? actualTableName;
  @override
  String get actualTableName => $name;
  static const String $name = 'sessions';
  @override
  VerificationContext validateIntegrity(
    Insertable<Session> instance, {
    bool isInserting = false,
  }) {
    final context = VerificationContext();
    final data = instance.toColumns(true);
    if (data.containsKey('id')) {
      context.handle(_idMeta, id.isAcceptableOrUnknown(data['id']!, _idMeta));
    } else if (isInserting) {
      context.missing(_idMeta);
    }
    if (data.containsKey('owner_id')) {
      context.handle(
        _ownerIdMeta,
        ownerId.isAcceptableOrUnknown(data['owner_id']!, _ownerIdMeta),
      );
    }
    if (data.containsKey('name')) {
      context.handle(
        _nameMeta,
        name.isAcceptableOrUnknown(data['name']!, _nameMeta),
      );
    }
    if (data.containsKey('notes')) {
      context.handle(
        _notesMeta,
        notes.isAcceptableOrUnknown(data['notes']!, _notesMeta),
      );
    }
    if (data.containsKey('started_at')) {
      context.handle(
        _startedAtMeta,
        startedAt.isAcceptableOrUnknown(data['started_at']!, _startedAtMeta),
      );
    } else if (isInserting) {
      context.missing(_startedAtMeta);
    }
    if (data.containsKey('duration_ms')) {
      context.handle(
        _durationMsMeta,
        durationMs.isAcceptableOrUnknown(data['duration_ms']!, _durationMsMeta),
      );
    }
    if (data.containsKey('mode')) {
      context.handle(
        _modeMeta,
        mode.isAcceptableOrUnknown(data['mode']!, _modeMeta),
      );
    }
    if (data.containsKey('follows_id')) {
      context.handle(
        _followsIdMeta,
        followsId.isAcceptableOrUnknown(data['follows_id']!, _followsIdMeta),
      );
    }
    if (data.containsKey('timing_snapshot_json')) {
      context.handle(
        _timingSnapshotJsonMeta,
        timingSnapshotJson.isAcceptableOrUnknown(
          data['timing_snapshot_json']!,
          _timingSnapshotJsonMeta,
        ),
      );
    }
    if (data.containsKey('scoring_snapshot_json')) {
      context.handle(
        _scoringSnapshotJsonMeta,
        scoringSnapshotJson.isAcceptableOrUnknown(
          data['scoring_snapshot_json']!,
          _scoringSnapshotJsonMeta,
        ),
      );
    }
    if (data.containsKey('calibration_json')) {
      context.handle(
        _calibrationJsonMeta,
        calibrationJson.isAcceptableOrUnknown(
          data['calibration_json']!,
          _calibrationJsonMeta,
        ),
      );
    }
    if (data.containsKey('firmware_version')) {
      context.handle(
        _firmwareVersionMeta,
        firmwareVersion.isAcceptableOrUnknown(
          data['firmware_version']!,
          _firmwareVersionMeta,
        ),
      );
    }
    if (data.containsKey('topology')) {
      context.handle(
        _topologyMeta,
        topology.isAcceptableOrUnknown(data['topology']!, _topologyMeta),
      );
    }
    if (data.containsKey('gap_count')) {
      context.handle(
        _gapCountMeta,
        gapCount.isAcceptableOrUnknown(data['gap_count']!, _gapCountMeta),
      );
    }
    if (data.containsKey('interrupted')) {
      context.handle(
        _interruptedMeta,
        interrupted.isAcceptableOrUnknown(
          data['interrupted']!,
          _interruptedMeta,
        ),
      );
    }
    if (data.containsKey('imported_at')) {
      context.handle(
        _importedAtMeta,
        importedAt.isAcceptableOrUnknown(data['imported_at']!, _importedAtMeta),
      );
    }
    if (data.containsKey('accuracy_summary')) {
      context.handle(
        _accuracySummaryMeta,
        accuracySummary.isAcceptableOrUnknown(
          data['accuracy_summary']!,
          _accuracySummaryMeta,
        ),
      );
    }
    if (data.containsKey('deleted_at')) {
      context.handle(
        _deletedAtMeta,
        deletedAt.isAcceptableOrUnknown(data['deleted_at']!, _deletedAtMeta),
      );
    }
    if (data.containsKey('reference_uuid')) {
      context.handle(
        _referenceUuidMeta,
        referenceUuid.isAcceptableOrUnknown(
          data['reference_uuid']!,
          _referenceUuidMeta,
        ),
      );
    }
    if (data.containsKey('saved_scores_json')) {
      context.handle(
        _savedScoresJsonMeta,
        savedScoresJson.isAcceptableOrUnknown(
          data['saved_scores_json']!,
          _savedScoresJsonMeta,
        ),
      );
    }
    if (data.containsKey('approximate_replay')) {
      context.handle(
        _approximateReplayMeta,
        approximateReplay.isAcceptableOrUnknown(
          data['approximate_replay']!,
          _approximateReplayMeta,
        ),
      );
    }
    if (data.containsKey('raw_file')) {
      context.handle(
        _rawFileMeta,
        rawFile.isAcceptableOrUnknown(data['raw_file']!, _rawFileMeta),
      );
    }
    return context;
  }

  @override
  Set<GeneratedColumn> get $primaryKey => {id};
  @override
  Session map(Map<String, dynamic> data, {String? tablePrefix}) {
    final effectivePrefix = tablePrefix != null ? '$tablePrefix.' : '';
    return Session(
      id: attachedDatabase.typeMapping.read(
        DriftSqlType.string,
        data['${effectivePrefix}id'],
      )!,
      ownerId: attachedDatabase.typeMapping.read(
        DriftSqlType.string,
        data['${effectivePrefix}owner_id'],
      ),
      name: attachedDatabase.typeMapping.read(
        DriftSqlType.string,
        data['${effectivePrefix}name'],
      )!,
      notes: attachedDatabase.typeMapping.read(
        DriftSqlType.string,
        data['${effectivePrefix}notes'],
      )!,
      startedAt: attachedDatabase.typeMapping.read(
        DriftSqlType.int,
        data['${effectivePrefix}started_at'],
      )!,
      durationMs: attachedDatabase.typeMapping.read(
        DriftSqlType.int,
        data['${effectivePrefix}duration_ms'],
      )!,
      mode: attachedDatabase.typeMapping.read(
        DriftSqlType.string,
        data['${effectivePrefix}mode'],
      )!,
      followsId: attachedDatabase.typeMapping.read(
        DriftSqlType.string,
        data['${effectivePrefix}follows_id'],
      ),
      timingSnapshotJson: attachedDatabase.typeMapping.read(
        DriftSqlType.string,
        data['${effectivePrefix}timing_snapshot_json'],
      ),
      scoringSnapshotJson: attachedDatabase.typeMapping.read(
        DriftSqlType.string,
        data['${effectivePrefix}scoring_snapshot_json'],
      ),
      calibrationJson: attachedDatabase.typeMapping.read(
        DriftSqlType.string,
        data['${effectivePrefix}calibration_json'],
      )!,
      firmwareVersion: attachedDatabase.typeMapping.read(
        DriftSqlType.string,
        data['${effectivePrefix}firmware_version'],
      )!,
      topology: attachedDatabase.typeMapping.read(
        DriftSqlType.string,
        data['${effectivePrefix}topology'],
      )!,
      gapCount: attachedDatabase.typeMapping.read(
        DriftSqlType.int,
        data['${effectivePrefix}gap_count'],
      )!,
      interrupted: attachedDatabase.typeMapping.read(
        DriftSqlType.bool,
        data['${effectivePrefix}interrupted'],
      )!,
      importedAt: attachedDatabase.typeMapping.read(
        DriftSqlType.int,
        data['${effectivePrefix}imported_at'],
      ),
      accuracySummary: attachedDatabase.typeMapping.read(
        DriftSqlType.double,
        data['${effectivePrefix}accuracy_summary'],
      ),
      deletedAt: attachedDatabase.typeMapping.read(
        DriftSqlType.int,
        data['${effectivePrefix}deleted_at'],
      ),
      referenceUuid: attachedDatabase.typeMapping.read(
        DriftSqlType.string,
        data['${effectivePrefix}reference_uuid'],
      ),
      savedScoresJson: attachedDatabase.typeMapping.read(
        DriftSqlType.string,
        data['${effectivePrefix}saved_scores_json'],
      ),
      approximateReplay: attachedDatabase.typeMapping.read(
        DriftSqlType.bool,
        data['${effectivePrefix}approximate_replay'],
      )!,
      rawFile: attachedDatabase.typeMapping.read(
        DriftSqlType.string,
        data['${effectivePrefix}raw_file'],
      )!,
    );
  }

  @override
  $SessionsTable createAlias(String alias) {
    return $SessionsTable(attachedDatabase, alias);
  }
}

class Session extends DataClass implements Insertable<Session> {
  /// UUID v4; part of every URL.
  final String id;

  /// Reserved for profiles; always null now.
  final String? ownerId;

  /// User-visible name.
  final String name;

  /// Notes.
  final String notes;

  /// Start, milliseconds since the epoch.
  final int startedAt;

  /// Duration in milliseconds.
  final int durationMs;

  /// `free`, `drill` or `follow`.
  final String mode;

  /// The resolved local reference; cleared when it is deleted.
  final String? followsId;

  /// Frozen time warp of a follow-up.
  final String? timingSnapshotJson;

  /// Frozen scoring options of a follow-up.
  final String? scoringSnapshotJson;

  /// The calibration the session was recorded with.
  final String calibrationJson;

  /// Gateway firmware.
  final String firmwareVersion;

  /// `single` or `paired`.
  final String topology;

  /// Number of gaps.
  final int gapCount;

  /// Recording ended without Stop.
  final bool interrupted;

  /// When it was imported; null for own recordings.
  final int? importedAt;

  /// Accuracy score for the list.
  final double? accuracySummary;

  /// Soft delete: hidden at once, purged after the undo window.
  final int? deletedAt;

  /// UUID of the reference followed, even if it is not on this device.
  final String? referenceUuid;

  /// Saved scores and coverage.
  final String? savedScoresJson;

  /// Imported without metadata.
  final bool approximateReplay;

  /// File name in the file store: `<id>.sbo`, or `<id>.zip` / `<id>.csv`.
  final String rawFile;
  const Session({
    required this.id,
    this.ownerId,
    required this.name,
    required this.notes,
    required this.startedAt,
    required this.durationMs,
    required this.mode,
    this.followsId,
    this.timingSnapshotJson,
    this.scoringSnapshotJson,
    required this.calibrationJson,
    required this.firmwareVersion,
    required this.topology,
    required this.gapCount,
    required this.interrupted,
    this.importedAt,
    this.accuracySummary,
    this.deletedAt,
    this.referenceUuid,
    this.savedScoresJson,
    required this.approximateReplay,
    required this.rawFile,
  });
  @override
  Map<String, Expression> toColumns(bool nullToAbsent) {
    final map = <String, Expression>{};
    map['id'] = Variable<String>(id);
    if (!nullToAbsent || ownerId != null) {
      map['owner_id'] = Variable<String>(ownerId);
    }
    map['name'] = Variable<String>(name);
    map['notes'] = Variable<String>(notes);
    map['started_at'] = Variable<int>(startedAt);
    map['duration_ms'] = Variable<int>(durationMs);
    map['mode'] = Variable<String>(mode);
    if (!nullToAbsent || followsId != null) {
      map['follows_id'] = Variable<String>(followsId);
    }
    if (!nullToAbsent || timingSnapshotJson != null) {
      map['timing_snapshot_json'] = Variable<String>(timingSnapshotJson);
    }
    if (!nullToAbsent || scoringSnapshotJson != null) {
      map['scoring_snapshot_json'] = Variable<String>(scoringSnapshotJson);
    }
    map['calibration_json'] = Variable<String>(calibrationJson);
    map['firmware_version'] = Variable<String>(firmwareVersion);
    map['topology'] = Variable<String>(topology);
    map['gap_count'] = Variable<int>(gapCount);
    map['interrupted'] = Variable<bool>(interrupted);
    if (!nullToAbsent || importedAt != null) {
      map['imported_at'] = Variable<int>(importedAt);
    }
    if (!nullToAbsent || accuracySummary != null) {
      map['accuracy_summary'] = Variable<double>(accuracySummary);
    }
    if (!nullToAbsent || deletedAt != null) {
      map['deleted_at'] = Variable<int>(deletedAt);
    }
    if (!nullToAbsent || referenceUuid != null) {
      map['reference_uuid'] = Variable<String>(referenceUuid);
    }
    if (!nullToAbsent || savedScoresJson != null) {
      map['saved_scores_json'] = Variable<String>(savedScoresJson);
    }
    map['approximate_replay'] = Variable<bool>(approximateReplay);
    map['raw_file'] = Variable<String>(rawFile);
    return map;
  }

  SessionsCompanion toCompanion(bool nullToAbsent) {
    return SessionsCompanion(
      id: Value(id),
      ownerId: ownerId == null && nullToAbsent
          ? const Value.absent()
          : Value(ownerId),
      name: Value(name),
      notes: Value(notes),
      startedAt: Value(startedAt),
      durationMs: Value(durationMs),
      mode: Value(mode),
      followsId: followsId == null && nullToAbsent
          ? const Value.absent()
          : Value(followsId),
      timingSnapshotJson: timingSnapshotJson == null && nullToAbsent
          ? const Value.absent()
          : Value(timingSnapshotJson),
      scoringSnapshotJson: scoringSnapshotJson == null && nullToAbsent
          ? const Value.absent()
          : Value(scoringSnapshotJson),
      calibrationJson: Value(calibrationJson),
      firmwareVersion: Value(firmwareVersion),
      topology: Value(topology),
      gapCount: Value(gapCount),
      interrupted: Value(interrupted),
      importedAt: importedAt == null && nullToAbsent
          ? const Value.absent()
          : Value(importedAt),
      accuracySummary: accuracySummary == null && nullToAbsent
          ? const Value.absent()
          : Value(accuracySummary),
      deletedAt: deletedAt == null && nullToAbsent
          ? const Value.absent()
          : Value(deletedAt),
      referenceUuid: referenceUuid == null && nullToAbsent
          ? const Value.absent()
          : Value(referenceUuid),
      savedScoresJson: savedScoresJson == null && nullToAbsent
          ? const Value.absent()
          : Value(savedScoresJson),
      approximateReplay: Value(approximateReplay),
      rawFile: Value(rawFile),
    );
  }

  factory Session.fromJson(
    Map<String, dynamic> json, {
    ValueSerializer? serializer,
  }) {
    serializer ??= driftRuntimeOptions.defaultSerializer;
    return Session(
      id: serializer.fromJson<String>(json['id']),
      ownerId: serializer.fromJson<String?>(json['ownerId']),
      name: serializer.fromJson<String>(json['name']),
      notes: serializer.fromJson<String>(json['notes']),
      startedAt: serializer.fromJson<int>(json['startedAt']),
      durationMs: serializer.fromJson<int>(json['durationMs']),
      mode: serializer.fromJson<String>(json['mode']),
      followsId: serializer.fromJson<String?>(json['followsId']),
      timingSnapshotJson: serializer.fromJson<String?>(
        json['timingSnapshotJson'],
      ),
      scoringSnapshotJson: serializer.fromJson<String?>(
        json['scoringSnapshotJson'],
      ),
      calibrationJson: serializer.fromJson<String>(json['calibrationJson']),
      firmwareVersion: serializer.fromJson<String>(json['firmwareVersion']),
      topology: serializer.fromJson<String>(json['topology']),
      gapCount: serializer.fromJson<int>(json['gapCount']),
      interrupted: serializer.fromJson<bool>(json['interrupted']),
      importedAt: serializer.fromJson<int?>(json['importedAt']),
      accuracySummary: serializer.fromJson<double?>(json['accuracySummary']),
      deletedAt: serializer.fromJson<int?>(json['deletedAt']),
      referenceUuid: serializer.fromJson<String?>(json['referenceUuid']),
      savedScoresJson: serializer.fromJson<String?>(json['savedScoresJson']),
      approximateReplay: serializer.fromJson<bool>(json['approximateReplay']),
      rawFile: serializer.fromJson<String>(json['rawFile']),
    );
  }
  @override
  Map<String, dynamic> toJson({ValueSerializer? serializer}) {
    serializer ??= driftRuntimeOptions.defaultSerializer;
    return <String, dynamic>{
      'id': serializer.toJson<String>(id),
      'ownerId': serializer.toJson<String?>(ownerId),
      'name': serializer.toJson<String>(name),
      'notes': serializer.toJson<String>(notes),
      'startedAt': serializer.toJson<int>(startedAt),
      'durationMs': serializer.toJson<int>(durationMs),
      'mode': serializer.toJson<String>(mode),
      'followsId': serializer.toJson<String?>(followsId),
      'timingSnapshotJson': serializer.toJson<String?>(timingSnapshotJson),
      'scoringSnapshotJson': serializer.toJson<String?>(scoringSnapshotJson),
      'calibrationJson': serializer.toJson<String>(calibrationJson),
      'firmwareVersion': serializer.toJson<String>(firmwareVersion),
      'topology': serializer.toJson<String>(topology),
      'gapCount': serializer.toJson<int>(gapCount),
      'interrupted': serializer.toJson<bool>(interrupted),
      'importedAt': serializer.toJson<int?>(importedAt),
      'accuracySummary': serializer.toJson<double?>(accuracySummary),
      'deletedAt': serializer.toJson<int?>(deletedAt),
      'referenceUuid': serializer.toJson<String?>(referenceUuid),
      'savedScoresJson': serializer.toJson<String?>(savedScoresJson),
      'approximateReplay': serializer.toJson<bool>(approximateReplay),
      'rawFile': serializer.toJson<String>(rawFile),
    };
  }

  Session copyWith({
    String? id,
    Value<String?> ownerId = const Value.absent(),
    String? name,
    String? notes,
    int? startedAt,
    int? durationMs,
    String? mode,
    Value<String?> followsId = const Value.absent(),
    Value<String?> timingSnapshotJson = const Value.absent(),
    Value<String?> scoringSnapshotJson = const Value.absent(),
    String? calibrationJson,
    String? firmwareVersion,
    String? topology,
    int? gapCount,
    bool? interrupted,
    Value<int?> importedAt = const Value.absent(),
    Value<double?> accuracySummary = const Value.absent(),
    Value<int?> deletedAt = const Value.absent(),
    Value<String?> referenceUuid = const Value.absent(),
    Value<String?> savedScoresJson = const Value.absent(),
    bool? approximateReplay,
    String? rawFile,
  }) => Session(
    id: id ?? this.id,
    ownerId: ownerId.present ? ownerId.value : this.ownerId,
    name: name ?? this.name,
    notes: notes ?? this.notes,
    startedAt: startedAt ?? this.startedAt,
    durationMs: durationMs ?? this.durationMs,
    mode: mode ?? this.mode,
    followsId: followsId.present ? followsId.value : this.followsId,
    timingSnapshotJson: timingSnapshotJson.present
        ? timingSnapshotJson.value
        : this.timingSnapshotJson,
    scoringSnapshotJson: scoringSnapshotJson.present
        ? scoringSnapshotJson.value
        : this.scoringSnapshotJson,
    calibrationJson: calibrationJson ?? this.calibrationJson,
    firmwareVersion: firmwareVersion ?? this.firmwareVersion,
    topology: topology ?? this.topology,
    gapCount: gapCount ?? this.gapCount,
    interrupted: interrupted ?? this.interrupted,
    importedAt: importedAt.present ? importedAt.value : this.importedAt,
    accuracySummary: accuracySummary.present
        ? accuracySummary.value
        : this.accuracySummary,
    deletedAt: deletedAt.present ? deletedAt.value : this.deletedAt,
    referenceUuid: referenceUuid.present
        ? referenceUuid.value
        : this.referenceUuid,
    savedScoresJson: savedScoresJson.present
        ? savedScoresJson.value
        : this.savedScoresJson,
    approximateReplay: approximateReplay ?? this.approximateReplay,
    rawFile: rawFile ?? this.rawFile,
  );
  Session copyWithCompanion(SessionsCompanion data) {
    return Session(
      id: data.id.present ? data.id.value : this.id,
      ownerId: data.ownerId.present ? data.ownerId.value : this.ownerId,
      name: data.name.present ? data.name.value : this.name,
      notes: data.notes.present ? data.notes.value : this.notes,
      startedAt: data.startedAt.present ? data.startedAt.value : this.startedAt,
      durationMs: data.durationMs.present
          ? data.durationMs.value
          : this.durationMs,
      mode: data.mode.present ? data.mode.value : this.mode,
      followsId: data.followsId.present ? data.followsId.value : this.followsId,
      timingSnapshotJson: data.timingSnapshotJson.present
          ? data.timingSnapshotJson.value
          : this.timingSnapshotJson,
      scoringSnapshotJson: data.scoringSnapshotJson.present
          ? data.scoringSnapshotJson.value
          : this.scoringSnapshotJson,
      calibrationJson: data.calibrationJson.present
          ? data.calibrationJson.value
          : this.calibrationJson,
      firmwareVersion: data.firmwareVersion.present
          ? data.firmwareVersion.value
          : this.firmwareVersion,
      topology: data.topology.present ? data.topology.value : this.topology,
      gapCount: data.gapCount.present ? data.gapCount.value : this.gapCount,
      interrupted: data.interrupted.present
          ? data.interrupted.value
          : this.interrupted,
      importedAt: data.importedAt.present
          ? data.importedAt.value
          : this.importedAt,
      accuracySummary: data.accuracySummary.present
          ? data.accuracySummary.value
          : this.accuracySummary,
      deletedAt: data.deletedAt.present ? data.deletedAt.value : this.deletedAt,
      referenceUuid: data.referenceUuid.present
          ? data.referenceUuid.value
          : this.referenceUuid,
      savedScoresJson: data.savedScoresJson.present
          ? data.savedScoresJson.value
          : this.savedScoresJson,
      approximateReplay: data.approximateReplay.present
          ? data.approximateReplay.value
          : this.approximateReplay,
      rawFile: data.rawFile.present ? data.rawFile.value : this.rawFile,
    );
  }

  @override
  String toString() {
    return (StringBuffer('Session(')
          ..write('id: $id, ')
          ..write('ownerId: $ownerId, ')
          ..write('name: $name, ')
          ..write('notes: $notes, ')
          ..write('startedAt: $startedAt, ')
          ..write('durationMs: $durationMs, ')
          ..write('mode: $mode, ')
          ..write('followsId: $followsId, ')
          ..write('timingSnapshotJson: $timingSnapshotJson, ')
          ..write('scoringSnapshotJson: $scoringSnapshotJson, ')
          ..write('calibrationJson: $calibrationJson, ')
          ..write('firmwareVersion: $firmwareVersion, ')
          ..write('topology: $topology, ')
          ..write('gapCount: $gapCount, ')
          ..write('interrupted: $interrupted, ')
          ..write('importedAt: $importedAt, ')
          ..write('accuracySummary: $accuracySummary, ')
          ..write('deletedAt: $deletedAt, ')
          ..write('referenceUuid: $referenceUuid, ')
          ..write('savedScoresJson: $savedScoresJson, ')
          ..write('approximateReplay: $approximateReplay, ')
          ..write('rawFile: $rawFile')
          ..write(')'))
        .toString();
  }

  @override
  int get hashCode => Object.hashAll([
    id,
    ownerId,
    name,
    notes,
    startedAt,
    durationMs,
    mode,
    followsId,
    timingSnapshotJson,
    scoringSnapshotJson,
    calibrationJson,
    firmwareVersion,
    topology,
    gapCount,
    interrupted,
    importedAt,
    accuracySummary,
    deletedAt,
    referenceUuid,
    savedScoresJson,
    approximateReplay,
    rawFile,
  ]);
  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      (other is Session &&
          other.id == this.id &&
          other.ownerId == this.ownerId &&
          other.name == this.name &&
          other.notes == this.notes &&
          other.startedAt == this.startedAt &&
          other.durationMs == this.durationMs &&
          other.mode == this.mode &&
          other.followsId == this.followsId &&
          other.timingSnapshotJson == this.timingSnapshotJson &&
          other.scoringSnapshotJson == this.scoringSnapshotJson &&
          other.calibrationJson == this.calibrationJson &&
          other.firmwareVersion == this.firmwareVersion &&
          other.topology == this.topology &&
          other.gapCount == this.gapCount &&
          other.interrupted == this.interrupted &&
          other.importedAt == this.importedAt &&
          other.accuracySummary == this.accuracySummary &&
          other.deletedAt == this.deletedAt &&
          other.referenceUuid == this.referenceUuid &&
          other.savedScoresJson == this.savedScoresJson &&
          other.approximateReplay == this.approximateReplay &&
          other.rawFile == this.rawFile);
}

class SessionsCompanion extends UpdateCompanion<Session> {
  final Value<String> id;
  final Value<String?> ownerId;
  final Value<String> name;
  final Value<String> notes;
  final Value<int> startedAt;
  final Value<int> durationMs;
  final Value<String> mode;
  final Value<String?> followsId;
  final Value<String?> timingSnapshotJson;
  final Value<String?> scoringSnapshotJson;
  final Value<String> calibrationJson;
  final Value<String> firmwareVersion;
  final Value<String> topology;
  final Value<int> gapCount;
  final Value<bool> interrupted;
  final Value<int?> importedAt;
  final Value<double?> accuracySummary;
  final Value<int?> deletedAt;
  final Value<String?> referenceUuid;
  final Value<String?> savedScoresJson;
  final Value<bool> approximateReplay;
  final Value<String> rawFile;
  final Value<int> rowid;
  const SessionsCompanion({
    this.id = const Value.absent(),
    this.ownerId = const Value.absent(),
    this.name = const Value.absent(),
    this.notes = const Value.absent(),
    this.startedAt = const Value.absent(),
    this.durationMs = const Value.absent(),
    this.mode = const Value.absent(),
    this.followsId = const Value.absent(),
    this.timingSnapshotJson = const Value.absent(),
    this.scoringSnapshotJson = const Value.absent(),
    this.calibrationJson = const Value.absent(),
    this.firmwareVersion = const Value.absent(),
    this.topology = const Value.absent(),
    this.gapCount = const Value.absent(),
    this.interrupted = const Value.absent(),
    this.importedAt = const Value.absent(),
    this.accuracySummary = const Value.absent(),
    this.deletedAt = const Value.absent(),
    this.referenceUuid = const Value.absent(),
    this.savedScoresJson = const Value.absent(),
    this.approximateReplay = const Value.absent(),
    this.rawFile = const Value.absent(),
    this.rowid = const Value.absent(),
  });
  SessionsCompanion.insert({
    required String id,
    this.ownerId = const Value.absent(),
    this.name = const Value.absent(),
    this.notes = const Value.absent(),
    required int startedAt,
    this.durationMs = const Value.absent(),
    this.mode = const Value.absent(),
    this.followsId = const Value.absent(),
    this.timingSnapshotJson = const Value.absent(),
    this.scoringSnapshotJson = const Value.absent(),
    this.calibrationJson = const Value.absent(),
    this.firmwareVersion = const Value.absent(),
    this.topology = const Value.absent(),
    this.gapCount = const Value.absent(),
    this.interrupted = const Value.absent(),
    this.importedAt = const Value.absent(),
    this.accuracySummary = const Value.absent(),
    this.deletedAt = const Value.absent(),
    this.referenceUuid = const Value.absent(),
    this.savedScoresJson = const Value.absent(),
    this.approximateReplay = const Value.absent(),
    this.rawFile = const Value.absent(),
    this.rowid = const Value.absent(),
  }) : id = Value(id),
       startedAt = Value(startedAt);
  static Insertable<Session> custom({
    Expression<String>? id,
    Expression<String>? ownerId,
    Expression<String>? name,
    Expression<String>? notes,
    Expression<int>? startedAt,
    Expression<int>? durationMs,
    Expression<String>? mode,
    Expression<String>? followsId,
    Expression<String>? timingSnapshotJson,
    Expression<String>? scoringSnapshotJson,
    Expression<String>? calibrationJson,
    Expression<String>? firmwareVersion,
    Expression<String>? topology,
    Expression<int>? gapCount,
    Expression<bool>? interrupted,
    Expression<int>? importedAt,
    Expression<double>? accuracySummary,
    Expression<int>? deletedAt,
    Expression<String>? referenceUuid,
    Expression<String>? savedScoresJson,
    Expression<bool>? approximateReplay,
    Expression<String>? rawFile,
    Expression<int>? rowid,
  }) {
    return RawValuesInsertable({
      if (id != null) 'id': id,
      if (ownerId != null) 'owner_id': ownerId,
      if (name != null) 'name': name,
      if (notes != null) 'notes': notes,
      if (startedAt != null) 'started_at': startedAt,
      if (durationMs != null) 'duration_ms': durationMs,
      if (mode != null) 'mode': mode,
      if (followsId != null) 'follows_id': followsId,
      if (timingSnapshotJson != null)
        'timing_snapshot_json': timingSnapshotJson,
      if (scoringSnapshotJson != null)
        'scoring_snapshot_json': scoringSnapshotJson,
      if (calibrationJson != null) 'calibration_json': calibrationJson,
      if (firmwareVersion != null) 'firmware_version': firmwareVersion,
      if (topology != null) 'topology': topology,
      if (gapCount != null) 'gap_count': gapCount,
      if (interrupted != null) 'interrupted': interrupted,
      if (importedAt != null) 'imported_at': importedAt,
      if (accuracySummary != null) 'accuracy_summary': accuracySummary,
      if (deletedAt != null) 'deleted_at': deletedAt,
      if (referenceUuid != null) 'reference_uuid': referenceUuid,
      if (savedScoresJson != null) 'saved_scores_json': savedScoresJson,
      if (approximateReplay != null) 'approximate_replay': approximateReplay,
      if (rawFile != null) 'raw_file': rawFile,
      if (rowid != null) 'rowid': rowid,
    });
  }

  SessionsCompanion copyWith({
    Value<String>? id,
    Value<String?>? ownerId,
    Value<String>? name,
    Value<String>? notes,
    Value<int>? startedAt,
    Value<int>? durationMs,
    Value<String>? mode,
    Value<String?>? followsId,
    Value<String?>? timingSnapshotJson,
    Value<String?>? scoringSnapshotJson,
    Value<String>? calibrationJson,
    Value<String>? firmwareVersion,
    Value<String>? topology,
    Value<int>? gapCount,
    Value<bool>? interrupted,
    Value<int?>? importedAt,
    Value<double?>? accuracySummary,
    Value<int?>? deletedAt,
    Value<String?>? referenceUuid,
    Value<String?>? savedScoresJson,
    Value<bool>? approximateReplay,
    Value<String>? rawFile,
    Value<int>? rowid,
  }) {
    return SessionsCompanion(
      id: id ?? this.id,
      ownerId: ownerId ?? this.ownerId,
      name: name ?? this.name,
      notes: notes ?? this.notes,
      startedAt: startedAt ?? this.startedAt,
      durationMs: durationMs ?? this.durationMs,
      mode: mode ?? this.mode,
      followsId: followsId ?? this.followsId,
      timingSnapshotJson: timingSnapshotJson ?? this.timingSnapshotJson,
      scoringSnapshotJson: scoringSnapshotJson ?? this.scoringSnapshotJson,
      calibrationJson: calibrationJson ?? this.calibrationJson,
      firmwareVersion: firmwareVersion ?? this.firmwareVersion,
      topology: topology ?? this.topology,
      gapCount: gapCount ?? this.gapCount,
      interrupted: interrupted ?? this.interrupted,
      importedAt: importedAt ?? this.importedAt,
      accuracySummary: accuracySummary ?? this.accuracySummary,
      deletedAt: deletedAt ?? this.deletedAt,
      referenceUuid: referenceUuid ?? this.referenceUuid,
      savedScoresJson: savedScoresJson ?? this.savedScoresJson,
      approximateReplay: approximateReplay ?? this.approximateReplay,
      rawFile: rawFile ?? this.rawFile,
      rowid: rowid ?? this.rowid,
    );
  }

  @override
  Map<String, Expression> toColumns(bool nullToAbsent) {
    final map = <String, Expression>{};
    if (id.present) {
      map['id'] = Variable<String>(id.value);
    }
    if (ownerId.present) {
      map['owner_id'] = Variable<String>(ownerId.value);
    }
    if (name.present) {
      map['name'] = Variable<String>(name.value);
    }
    if (notes.present) {
      map['notes'] = Variable<String>(notes.value);
    }
    if (startedAt.present) {
      map['started_at'] = Variable<int>(startedAt.value);
    }
    if (durationMs.present) {
      map['duration_ms'] = Variable<int>(durationMs.value);
    }
    if (mode.present) {
      map['mode'] = Variable<String>(mode.value);
    }
    if (followsId.present) {
      map['follows_id'] = Variable<String>(followsId.value);
    }
    if (timingSnapshotJson.present) {
      map['timing_snapshot_json'] = Variable<String>(timingSnapshotJson.value);
    }
    if (scoringSnapshotJson.present) {
      map['scoring_snapshot_json'] = Variable<String>(
        scoringSnapshotJson.value,
      );
    }
    if (calibrationJson.present) {
      map['calibration_json'] = Variable<String>(calibrationJson.value);
    }
    if (firmwareVersion.present) {
      map['firmware_version'] = Variable<String>(firmwareVersion.value);
    }
    if (topology.present) {
      map['topology'] = Variable<String>(topology.value);
    }
    if (gapCount.present) {
      map['gap_count'] = Variable<int>(gapCount.value);
    }
    if (interrupted.present) {
      map['interrupted'] = Variable<bool>(interrupted.value);
    }
    if (importedAt.present) {
      map['imported_at'] = Variable<int>(importedAt.value);
    }
    if (accuracySummary.present) {
      map['accuracy_summary'] = Variable<double>(accuracySummary.value);
    }
    if (deletedAt.present) {
      map['deleted_at'] = Variable<int>(deletedAt.value);
    }
    if (referenceUuid.present) {
      map['reference_uuid'] = Variable<String>(referenceUuid.value);
    }
    if (savedScoresJson.present) {
      map['saved_scores_json'] = Variable<String>(savedScoresJson.value);
    }
    if (approximateReplay.present) {
      map['approximate_replay'] = Variable<bool>(approximateReplay.value);
    }
    if (rawFile.present) {
      map['raw_file'] = Variable<String>(rawFile.value);
    }
    if (rowid.present) {
      map['rowid'] = Variable<int>(rowid.value);
    }
    return map;
  }

  @override
  String toString() {
    return (StringBuffer('SessionsCompanion(')
          ..write('id: $id, ')
          ..write('ownerId: $ownerId, ')
          ..write('name: $name, ')
          ..write('notes: $notes, ')
          ..write('startedAt: $startedAt, ')
          ..write('durationMs: $durationMs, ')
          ..write('mode: $mode, ')
          ..write('followsId: $followsId, ')
          ..write('timingSnapshotJson: $timingSnapshotJson, ')
          ..write('scoringSnapshotJson: $scoringSnapshotJson, ')
          ..write('calibrationJson: $calibrationJson, ')
          ..write('firmwareVersion: $firmwareVersion, ')
          ..write('topology: $topology, ')
          ..write('gapCount: $gapCount, ')
          ..write('interrupted: $interrupted, ')
          ..write('importedAt: $importedAt, ')
          ..write('accuracySummary: $accuracySummary, ')
          ..write('deletedAt: $deletedAt, ')
          ..write('referenceUuid: $referenceUuid, ')
          ..write('savedScoresJson: $savedScoresJson, ')
          ..write('approximateReplay: $approximateReplay, ')
          ..write('rawFile: $rawFile, ')
          ..write('rowid: $rowid')
          ..write(')'))
        .toString();
  }
}

class $TimingDraftsTable extends TimingDrafts
    with TableInfo<$TimingDraftsTable, TimingDraft> {
  @override
  final GeneratedDatabase attachedDatabase;
  final String? _alias;
  $TimingDraftsTable(this.attachedDatabase, [this._alias]);
  static const VerificationMeta _sessionIdMeta = const VerificationMeta(
    'sessionId',
  );
  @override
  late final GeneratedColumn<String> sessionId = GeneratedColumn<String>(
    'session_id',
    aliasedName,
    false,
    type: DriftSqlType.string,
    requiredDuringInsert: true,
    defaultConstraints: GeneratedColumn.constraintIsAlways(
      'REFERENCES sessions (id) ON DELETE CASCADE',
    ),
  );
  static const VerificationMeta _jsonMeta = const VerificationMeta('json');
  @override
  late final GeneratedColumn<String> json = GeneratedColumn<String>(
    'json',
    aliasedName,
    false,
    type: DriftSqlType.string,
    requiredDuringInsert: true,
  );
  static const VerificationMeta _updatedAtMeta = const VerificationMeta(
    'updatedAt',
  );
  @override
  late final GeneratedColumn<int> updatedAt = GeneratedColumn<int>(
    'updated_at',
    aliasedName,
    false,
    type: DriftSqlType.int,
    requiredDuringInsert: true,
  );
  @override
  List<GeneratedColumn> get $columns => [sessionId, json, updatedAt];
  @override
  String get aliasedName => _alias ?? actualTableName;
  @override
  String get actualTableName => $name;
  static const String $name = 'timing_drafts';
  @override
  VerificationContext validateIntegrity(
    Insertable<TimingDraft> instance, {
    bool isInserting = false,
  }) {
    final context = VerificationContext();
    final data = instance.toColumns(true);
    if (data.containsKey('session_id')) {
      context.handle(
        _sessionIdMeta,
        sessionId.isAcceptableOrUnknown(data['session_id']!, _sessionIdMeta),
      );
    } else if (isInserting) {
      context.missing(_sessionIdMeta);
    }
    if (data.containsKey('json')) {
      context.handle(
        _jsonMeta,
        json.isAcceptableOrUnknown(data['json']!, _jsonMeta),
      );
    } else if (isInserting) {
      context.missing(_jsonMeta);
    }
    if (data.containsKey('updated_at')) {
      context.handle(
        _updatedAtMeta,
        updatedAt.isAcceptableOrUnknown(data['updated_at']!, _updatedAtMeta),
      );
    } else if (isInserting) {
      context.missing(_updatedAtMeta);
    }
    return context;
  }

  @override
  Set<GeneratedColumn> get $primaryKey => {sessionId};
  @override
  TimingDraft map(Map<String, dynamic> data, {String? tablePrefix}) {
    final effectivePrefix = tablePrefix != null ? '$tablePrefix.' : '';
    return TimingDraft(
      sessionId: attachedDatabase.typeMapping.read(
        DriftSqlType.string,
        data['${effectivePrefix}session_id'],
      )!,
      json: attachedDatabase.typeMapping.read(
        DriftSqlType.string,
        data['${effectivePrefix}json'],
      )!,
      updatedAt: attachedDatabase.typeMapping.read(
        DriftSqlType.int,
        data['${effectivePrefix}updated_at'],
      )!,
    );
  }

  @override
  $TimingDraftsTable createAlias(String alias) {
    return $TimingDraftsTable(attachedDatabase, alias);
  }
}

class TimingDraft extends DataClass implements Insertable<TimingDraft> {
  /// The session whose next attempt is timed.
  final String sessionId;

  /// The warp as JSON.
  final String json;

  /// Last edit, ms since the epoch.
  final int updatedAt;
  const TimingDraft({
    required this.sessionId,
    required this.json,
    required this.updatedAt,
  });
  @override
  Map<String, Expression> toColumns(bool nullToAbsent) {
    final map = <String, Expression>{};
    map['session_id'] = Variable<String>(sessionId);
    map['json'] = Variable<String>(json);
    map['updated_at'] = Variable<int>(updatedAt);
    return map;
  }

  TimingDraftsCompanion toCompanion(bool nullToAbsent) {
    return TimingDraftsCompanion(
      sessionId: Value(sessionId),
      json: Value(json),
      updatedAt: Value(updatedAt),
    );
  }

  factory TimingDraft.fromJson(
    Map<String, dynamic> json, {
    ValueSerializer? serializer,
  }) {
    serializer ??= driftRuntimeOptions.defaultSerializer;
    return TimingDraft(
      sessionId: serializer.fromJson<String>(json['sessionId']),
      json: serializer.fromJson<String>(json['json']),
      updatedAt: serializer.fromJson<int>(json['updatedAt']),
    );
  }
  @override
  Map<String, dynamic> toJson({ValueSerializer? serializer}) {
    serializer ??= driftRuntimeOptions.defaultSerializer;
    return <String, dynamic>{
      'sessionId': serializer.toJson<String>(sessionId),
      'json': serializer.toJson<String>(json),
      'updatedAt': serializer.toJson<int>(updatedAt),
    };
  }

  TimingDraft copyWith({String? sessionId, String? json, int? updatedAt}) =>
      TimingDraft(
        sessionId: sessionId ?? this.sessionId,
        json: json ?? this.json,
        updatedAt: updatedAt ?? this.updatedAt,
      );
  TimingDraft copyWithCompanion(TimingDraftsCompanion data) {
    return TimingDraft(
      sessionId: data.sessionId.present ? data.sessionId.value : this.sessionId,
      json: data.json.present ? data.json.value : this.json,
      updatedAt: data.updatedAt.present ? data.updatedAt.value : this.updatedAt,
    );
  }

  @override
  String toString() {
    return (StringBuffer('TimingDraft(')
          ..write('sessionId: $sessionId, ')
          ..write('json: $json, ')
          ..write('updatedAt: $updatedAt')
          ..write(')'))
        .toString();
  }

  @override
  int get hashCode => Object.hash(sessionId, json, updatedAt);
  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      (other is TimingDraft &&
          other.sessionId == this.sessionId &&
          other.json == this.json &&
          other.updatedAt == this.updatedAt);
}

class TimingDraftsCompanion extends UpdateCompanion<TimingDraft> {
  final Value<String> sessionId;
  final Value<String> json;
  final Value<int> updatedAt;
  final Value<int> rowid;
  const TimingDraftsCompanion({
    this.sessionId = const Value.absent(),
    this.json = const Value.absent(),
    this.updatedAt = const Value.absent(),
    this.rowid = const Value.absent(),
  });
  TimingDraftsCompanion.insert({
    required String sessionId,
    required String json,
    required int updatedAt,
    this.rowid = const Value.absent(),
  }) : sessionId = Value(sessionId),
       json = Value(json),
       updatedAt = Value(updatedAt);
  static Insertable<TimingDraft> custom({
    Expression<String>? sessionId,
    Expression<String>? json,
    Expression<int>? updatedAt,
    Expression<int>? rowid,
  }) {
    return RawValuesInsertable({
      if (sessionId != null) 'session_id': sessionId,
      if (json != null) 'json': json,
      if (updatedAt != null) 'updated_at': updatedAt,
      if (rowid != null) 'rowid': rowid,
    });
  }

  TimingDraftsCompanion copyWith({
    Value<String>? sessionId,
    Value<String>? json,
    Value<int>? updatedAt,
    Value<int>? rowid,
  }) {
    return TimingDraftsCompanion(
      sessionId: sessionId ?? this.sessionId,
      json: json ?? this.json,
      updatedAt: updatedAt ?? this.updatedAt,
      rowid: rowid ?? this.rowid,
    );
  }

  @override
  Map<String, Expression> toColumns(bool nullToAbsent) {
    final map = <String, Expression>{};
    if (sessionId.present) {
      map['session_id'] = Variable<String>(sessionId.value);
    }
    if (json.present) {
      map['json'] = Variable<String>(json.value);
    }
    if (updatedAt.present) {
      map['updated_at'] = Variable<int>(updatedAt.value);
    }
    if (rowid.present) {
      map['rowid'] = Variable<int>(rowid.value);
    }
    return map;
  }

  @override
  String toString() {
    return (StringBuffer('TimingDraftsCompanion(')
          ..write('sessionId: $sessionId, ')
          ..write('json: $json, ')
          ..write('updatedAt: $updatedAt, ')
          ..write('rowid: $rowid')
          ..write(')'))
        .toString();
  }
}

class $MovementPresetsTable extends MovementPresets
    with TableInfo<$MovementPresetsTable, MovementPreset> {
  @override
  final GeneratedDatabase attachedDatabase;
  final String? _alias;
  $MovementPresetsTable(this.attachedDatabase, [this._alias]);
  static const VerificationMeta _idMeta = const VerificationMeta('id');
  @override
  late final GeneratedColumn<String> id = GeneratedColumn<String>(
    'id',
    aliasedName,
    false,
    type: DriftSqlType.string,
    requiredDuringInsert: true,
  );
  static const VerificationMeta _referenceSessionIdMeta =
      const VerificationMeta('referenceSessionId');
  @override
  late final GeneratedColumn<String> referenceSessionId =
      GeneratedColumn<String>(
        'reference_session_id',
        aliasedName,
        false,
        type: DriftSqlType.string,
        requiredDuringInsert: true,
        defaultConstraints: GeneratedColumn.constraintIsAlways(
          'REFERENCES sessions (id) ON DELETE CASCADE',
        ),
      );
  static const VerificationMeta _nameMeta = const VerificationMeta('name');
  @override
  late final GeneratedColumn<String> name = GeneratedColumn<String>(
    'name',
    aliasedName,
    false,
    type: DriftSqlType.string,
    requiredDuringInsert: true,
  );
  static const VerificationMeta _jsonMeta = const VerificationMeta('json');
  @override
  late final GeneratedColumn<String> json = GeneratedColumn<String>(
    'json',
    aliasedName,
    false,
    type: DriftSqlType.string,
    requiredDuringInsert: true,
  );
  static const VerificationMeta _schemaVMeta = const VerificationMeta(
    'schemaV',
  );
  @override
  late final GeneratedColumn<int> schemaV = GeneratedColumn<int>(
    'schema_v',
    aliasedName,
    false,
    type: DriftSqlType.int,
    requiredDuringInsert: false,
    defaultValue: const Constant(1),
  );
  static const VerificationMeta _updatedAtMeta = const VerificationMeta(
    'updatedAt',
  );
  @override
  late final GeneratedColumn<int> updatedAt = GeneratedColumn<int>(
    'updated_at',
    aliasedName,
    false,
    type: DriftSqlType.int,
    requiredDuringInsert: true,
  );
  @override
  List<GeneratedColumn> get $columns => [
    id,
    referenceSessionId,
    name,
    json,
    schemaV,
    updatedAt,
  ];
  @override
  String get aliasedName => _alias ?? actualTableName;
  @override
  String get actualTableName => $name;
  static const String $name = 'movement_presets';
  @override
  VerificationContext validateIntegrity(
    Insertable<MovementPreset> instance, {
    bool isInserting = false,
  }) {
    final context = VerificationContext();
    final data = instance.toColumns(true);
    if (data.containsKey('id')) {
      context.handle(_idMeta, id.isAcceptableOrUnknown(data['id']!, _idMeta));
    } else if (isInserting) {
      context.missing(_idMeta);
    }
    if (data.containsKey('reference_session_id')) {
      context.handle(
        _referenceSessionIdMeta,
        referenceSessionId.isAcceptableOrUnknown(
          data['reference_session_id']!,
          _referenceSessionIdMeta,
        ),
      );
    } else if (isInserting) {
      context.missing(_referenceSessionIdMeta);
    }
    if (data.containsKey('name')) {
      context.handle(
        _nameMeta,
        name.isAcceptableOrUnknown(data['name']!, _nameMeta),
      );
    } else if (isInserting) {
      context.missing(_nameMeta);
    }
    if (data.containsKey('json')) {
      context.handle(
        _jsonMeta,
        json.isAcceptableOrUnknown(data['json']!, _jsonMeta),
      );
    } else if (isInserting) {
      context.missing(_jsonMeta);
    }
    if (data.containsKey('schema_v')) {
      context.handle(
        _schemaVMeta,
        schemaV.isAcceptableOrUnknown(data['schema_v']!, _schemaVMeta),
      );
    }
    if (data.containsKey('updated_at')) {
      context.handle(
        _updatedAtMeta,
        updatedAt.isAcceptableOrUnknown(data['updated_at']!, _updatedAtMeta),
      );
    } else if (isInserting) {
      context.missing(_updatedAtMeta);
    }
    return context;
  }

  @override
  Set<GeneratedColumn> get $primaryKey => {id};
  @override
  MovementPreset map(Map<String, dynamic> data, {String? tablePrefix}) {
    final effectivePrefix = tablePrefix != null ? '$tablePrefix.' : '';
    return MovementPreset(
      id: attachedDatabase.typeMapping.read(
        DriftSqlType.string,
        data['${effectivePrefix}id'],
      )!,
      referenceSessionId: attachedDatabase.typeMapping.read(
        DriftSqlType.string,
        data['${effectivePrefix}reference_session_id'],
      )!,
      name: attachedDatabase.typeMapping.read(
        DriftSqlType.string,
        data['${effectivePrefix}name'],
      )!,
      json: attachedDatabase.typeMapping.read(
        DriftSqlType.string,
        data['${effectivePrefix}json'],
      )!,
      schemaV: attachedDatabase.typeMapping.read(
        DriftSqlType.int,
        data['${effectivePrefix}schema_v'],
      )!,
      updatedAt: attachedDatabase.typeMapping.read(
        DriftSqlType.int,
        data['${effectivePrefix}updated_at'],
      )!,
    );
  }

  @override
  $MovementPresetsTable createAlias(String alias) {
    return $MovementPresetsTable(attachedDatabase, alias);
  }
}

class MovementPreset extends DataClass implements Insertable<MovementPreset> {
  /// UUID v4.
  final String id;

  /// The session the preset belongs to.
  final String referenceSessionId;

  /// Name.
  final String name;

  /// Options, beats and timing as JSON.
  final String json;

  /// Schema of the JSON.
  final int schemaV;

  /// Last edit.
  final int updatedAt;
  const MovementPreset({
    required this.id,
    required this.referenceSessionId,
    required this.name,
    required this.json,
    required this.schemaV,
    required this.updatedAt,
  });
  @override
  Map<String, Expression> toColumns(bool nullToAbsent) {
    final map = <String, Expression>{};
    map['id'] = Variable<String>(id);
    map['reference_session_id'] = Variable<String>(referenceSessionId);
    map['name'] = Variable<String>(name);
    map['json'] = Variable<String>(json);
    map['schema_v'] = Variable<int>(schemaV);
    map['updated_at'] = Variable<int>(updatedAt);
    return map;
  }

  MovementPresetsCompanion toCompanion(bool nullToAbsent) {
    return MovementPresetsCompanion(
      id: Value(id),
      referenceSessionId: Value(referenceSessionId),
      name: Value(name),
      json: Value(json),
      schemaV: Value(schemaV),
      updatedAt: Value(updatedAt),
    );
  }

  factory MovementPreset.fromJson(
    Map<String, dynamic> json, {
    ValueSerializer? serializer,
  }) {
    serializer ??= driftRuntimeOptions.defaultSerializer;
    return MovementPreset(
      id: serializer.fromJson<String>(json['id']),
      referenceSessionId: serializer.fromJson<String>(
        json['referenceSessionId'],
      ),
      name: serializer.fromJson<String>(json['name']),
      json: serializer.fromJson<String>(json['json']),
      schemaV: serializer.fromJson<int>(json['schemaV']),
      updatedAt: serializer.fromJson<int>(json['updatedAt']),
    );
  }
  @override
  Map<String, dynamic> toJson({ValueSerializer? serializer}) {
    serializer ??= driftRuntimeOptions.defaultSerializer;
    return <String, dynamic>{
      'id': serializer.toJson<String>(id),
      'referenceSessionId': serializer.toJson<String>(referenceSessionId),
      'name': serializer.toJson<String>(name),
      'json': serializer.toJson<String>(json),
      'schemaV': serializer.toJson<int>(schemaV),
      'updatedAt': serializer.toJson<int>(updatedAt),
    };
  }

  MovementPreset copyWith({
    String? id,
    String? referenceSessionId,
    String? name,
    String? json,
    int? schemaV,
    int? updatedAt,
  }) => MovementPreset(
    id: id ?? this.id,
    referenceSessionId: referenceSessionId ?? this.referenceSessionId,
    name: name ?? this.name,
    json: json ?? this.json,
    schemaV: schemaV ?? this.schemaV,
    updatedAt: updatedAt ?? this.updatedAt,
  );
  MovementPreset copyWithCompanion(MovementPresetsCompanion data) {
    return MovementPreset(
      id: data.id.present ? data.id.value : this.id,
      referenceSessionId: data.referenceSessionId.present
          ? data.referenceSessionId.value
          : this.referenceSessionId,
      name: data.name.present ? data.name.value : this.name,
      json: data.json.present ? data.json.value : this.json,
      schemaV: data.schemaV.present ? data.schemaV.value : this.schemaV,
      updatedAt: data.updatedAt.present ? data.updatedAt.value : this.updatedAt,
    );
  }

  @override
  String toString() {
    return (StringBuffer('MovementPreset(')
          ..write('id: $id, ')
          ..write('referenceSessionId: $referenceSessionId, ')
          ..write('name: $name, ')
          ..write('json: $json, ')
          ..write('schemaV: $schemaV, ')
          ..write('updatedAt: $updatedAt')
          ..write(')'))
        .toString();
  }

  @override
  int get hashCode =>
      Object.hash(id, referenceSessionId, name, json, schemaV, updatedAt);
  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      (other is MovementPreset &&
          other.id == this.id &&
          other.referenceSessionId == this.referenceSessionId &&
          other.name == this.name &&
          other.json == this.json &&
          other.schemaV == this.schemaV &&
          other.updatedAt == this.updatedAt);
}

class MovementPresetsCompanion extends UpdateCompanion<MovementPreset> {
  final Value<String> id;
  final Value<String> referenceSessionId;
  final Value<String> name;
  final Value<String> json;
  final Value<int> schemaV;
  final Value<int> updatedAt;
  final Value<int> rowid;
  const MovementPresetsCompanion({
    this.id = const Value.absent(),
    this.referenceSessionId = const Value.absent(),
    this.name = const Value.absent(),
    this.json = const Value.absent(),
    this.schemaV = const Value.absent(),
    this.updatedAt = const Value.absent(),
    this.rowid = const Value.absent(),
  });
  MovementPresetsCompanion.insert({
    required String id,
    required String referenceSessionId,
    required String name,
    required String json,
    this.schemaV = const Value.absent(),
    required int updatedAt,
    this.rowid = const Value.absent(),
  }) : id = Value(id),
       referenceSessionId = Value(referenceSessionId),
       name = Value(name),
       json = Value(json),
       updatedAt = Value(updatedAt);
  static Insertable<MovementPreset> custom({
    Expression<String>? id,
    Expression<String>? referenceSessionId,
    Expression<String>? name,
    Expression<String>? json,
    Expression<int>? schemaV,
    Expression<int>? updatedAt,
    Expression<int>? rowid,
  }) {
    return RawValuesInsertable({
      if (id != null) 'id': id,
      if (referenceSessionId != null)
        'reference_session_id': referenceSessionId,
      if (name != null) 'name': name,
      if (json != null) 'json': json,
      if (schemaV != null) 'schema_v': schemaV,
      if (updatedAt != null) 'updated_at': updatedAt,
      if (rowid != null) 'rowid': rowid,
    });
  }

  MovementPresetsCompanion copyWith({
    Value<String>? id,
    Value<String>? referenceSessionId,
    Value<String>? name,
    Value<String>? json,
    Value<int>? schemaV,
    Value<int>? updatedAt,
    Value<int>? rowid,
  }) {
    return MovementPresetsCompanion(
      id: id ?? this.id,
      referenceSessionId: referenceSessionId ?? this.referenceSessionId,
      name: name ?? this.name,
      json: json ?? this.json,
      schemaV: schemaV ?? this.schemaV,
      updatedAt: updatedAt ?? this.updatedAt,
      rowid: rowid ?? this.rowid,
    );
  }

  @override
  Map<String, Expression> toColumns(bool nullToAbsent) {
    final map = <String, Expression>{};
    if (id.present) {
      map['id'] = Variable<String>(id.value);
    }
    if (referenceSessionId.present) {
      map['reference_session_id'] = Variable<String>(referenceSessionId.value);
    }
    if (name.present) {
      map['name'] = Variable<String>(name.value);
    }
    if (json.present) {
      map['json'] = Variable<String>(json.value);
    }
    if (schemaV.present) {
      map['schema_v'] = Variable<int>(schemaV.value);
    }
    if (updatedAt.present) {
      map['updated_at'] = Variable<int>(updatedAt.value);
    }
    if (rowid.present) {
      map['rowid'] = Variable<int>(rowid.value);
    }
    return map;
  }

  @override
  String toString() {
    return (StringBuffer('MovementPresetsCompanion(')
          ..write('id: $id, ')
          ..write('referenceSessionId: $referenceSessionId, ')
          ..write('name: $name, ')
          ..write('json: $json, ')
          ..write('schemaV: $schemaV, ')
          ..write('updatedAt: $updatedAt, ')
          ..write('rowid: $rowid')
          ..write(')'))
        .toString();
  }
}

class $ChartPresetsTable extends ChartPresets
    with TableInfo<$ChartPresetsTable, ChartPreset> {
  @override
  final GeneratedDatabase attachedDatabase;
  final String? _alias;
  $ChartPresetsTable(this.attachedDatabase, [this._alias]);
  static const VerificationMeta _idMeta = const VerificationMeta('id');
  @override
  late final GeneratedColumn<String> id = GeneratedColumn<String>(
    'id',
    aliasedName,
    false,
    type: DriftSqlType.string,
    requiredDuringInsert: true,
  );
  static const VerificationMeta _nameMeta = const VerificationMeta('name');
  @override
  late final GeneratedColumn<String> name = GeneratedColumn<String>(
    'name',
    aliasedName,
    false,
    type: DriftSqlType.string,
    requiredDuringInsert: true,
  );
  static const VerificationMeta _jsonMeta = const VerificationMeta('json');
  @override
  late final GeneratedColumn<String> json = GeneratedColumn<String>(
    'json',
    aliasedName,
    false,
    type: DriftSqlType.string,
    requiredDuringInsert: true,
  );
  static const VerificationMeta _schemaVMeta = const VerificationMeta(
    'schemaV',
  );
  @override
  late final GeneratedColumn<int> schemaV = GeneratedColumn<int>(
    'schema_v',
    aliasedName,
    false,
    type: DriftSqlType.int,
    requiredDuringInsert: false,
    defaultValue: const Constant(1),
  );
  static const VerificationMeta _updatedAtMeta = const VerificationMeta(
    'updatedAt',
  );
  @override
  late final GeneratedColumn<int> updatedAt = GeneratedColumn<int>(
    'updated_at',
    aliasedName,
    false,
    type: DriftSqlType.int,
    requiredDuringInsert: true,
  );
  @override
  List<GeneratedColumn> get $columns => [id, name, json, schemaV, updatedAt];
  @override
  String get aliasedName => _alias ?? actualTableName;
  @override
  String get actualTableName => $name;
  static const String $name = 'chart_presets';
  @override
  VerificationContext validateIntegrity(
    Insertable<ChartPreset> instance, {
    bool isInserting = false,
  }) {
    final context = VerificationContext();
    final data = instance.toColumns(true);
    if (data.containsKey('id')) {
      context.handle(_idMeta, id.isAcceptableOrUnknown(data['id']!, _idMeta));
    } else if (isInserting) {
      context.missing(_idMeta);
    }
    if (data.containsKey('name')) {
      context.handle(
        _nameMeta,
        name.isAcceptableOrUnknown(data['name']!, _nameMeta),
      );
    } else if (isInserting) {
      context.missing(_nameMeta);
    }
    if (data.containsKey('json')) {
      context.handle(
        _jsonMeta,
        json.isAcceptableOrUnknown(data['json']!, _jsonMeta),
      );
    } else if (isInserting) {
      context.missing(_jsonMeta);
    }
    if (data.containsKey('schema_v')) {
      context.handle(
        _schemaVMeta,
        schemaV.isAcceptableOrUnknown(data['schema_v']!, _schemaVMeta),
      );
    }
    if (data.containsKey('updated_at')) {
      context.handle(
        _updatedAtMeta,
        updatedAt.isAcceptableOrUnknown(data['updated_at']!, _updatedAtMeta),
      );
    } else if (isInserting) {
      context.missing(_updatedAtMeta);
    }
    return context;
  }

  @override
  Set<GeneratedColumn> get $primaryKey => {id};
  @override
  ChartPreset map(Map<String, dynamic> data, {String? tablePrefix}) {
    final effectivePrefix = tablePrefix != null ? '$tablePrefix.' : '';
    return ChartPreset(
      id: attachedDatabase.typeMapping.read(
        DriftSqlType.string,
        data['${effectivePrefix}id'],
      )!,
      name: attachedDatabase.typeMapping.read(
        DriftSqlType.string,
        data['${effectivePrefix}name'],
      )!,
      json: attachedDatabase.typeMapping.read(
        DriftSqlType.string,
        data['${effectivePrefix}json'],
      )!,
      schemaV: attachedDatabase.typeMapping.read(
        DriftSqlType.int,
        data['${effectivePrefix}schema_v'],
      )!,
      updatedAt: attachedDatabase.typeMapping.read(
        DriftSqlType.int,
        data['${effectivePrefix}updated_at'],
      )!,
    );
  }

  @override
  $ChartPresetsTable createAlias(String alias) {
    return $ChartPresetsTable(attachedDatabase, alias);
  }
}

class ChartPreset extends DataClass implements Insertable<ChartPreset> {
  /// UUID v4.
  final String id;

  /// Name.
  final String name;

  /// Series keys, X, alignment, tips mode and frame as JSON.
  final String json;

  /// Schema of the JSON.
  final int schemaV;

  /// Last edit.
  final int updatedAt;
  const ChartPreset({
    required this.id,
    required this.name,
    required this.json,
    required this.schemaV,
    required this.updatedAt,
  });
  @override
  Map<String, Expression> toColumns(bool nullToAbsent) {
    final map = <String, Expression>{};
    map['id'] = Variable<String>(id);
    map['name'] = Variable<String>(name);
    map['json'] = Variable<String>(json);
    map['schema_v'] = Variable<int>(schemaV);
    map['updated_at'] = Variable<int>(updatedAt);
    return map;
  }

  ChartPresetsCompanion toCompanion(bool nullToAbsent) {
    return ChartPresetsCompanion(
      id: Value(id),
      name: Value(name),
      json: Value(json),
      schemaV: Value(schemaV),
      updatedAt: Value(updatedAt),
    );
  }

  factory ChartPreset.fromJson(
    Map<String, dynamic> json, {
    ValueSerializer? serializer,
  }) {
    serializer ??= driftRuntimeOptions.defaultSerializer;
    return ChartPreset(
      id: serializer.fromJson<String>(json['id']),
      name: serializer.fromJson<String>(json['name']),
      json: serializer.fromJson<String>(json['json']),
      schemaV: serializer.fromJson<int>(json['schemaV']),
      updatedAt: serializer.fromJson<int>(json['updatedAt']),
    );
  }
  @override
  Map<String, dynamic> toJson({ValueSerializer? serializer}) {
    serializer ??= driftRuntimeOptions.defaultSerializer;
    return <String, dynamic>{
      'id': serializer.toJson<String>(id),
      'name': serializer.toJson<String>(name),
      'json': serializer.toJson<String>(json),
      'schemaV': serializer.toJson<int>(schemaV),
      'updatedAt': serializer.toJson<int>(updatedAt),
    };
  }

  ChartPreset copyWith({
    String? id,
    String? name,
    String? json,
    int? schemaV,
    int? updatedAt,
  }) => ChartPreset(
    id: id ?? this.id,
    name: name ?? this.name,
    json: json ?? this.json,
    schemaV: schemaV ?? this.schemaV,
    updatedAt: updatedAt ?? this.updatedAt,
  );
  ChartPreset copyWithCompanion(ChartPresetsCompanion data) {
    return ChartPreset(
      id: data.id.present ? data.id.value : this.id,
      name: data.name.present ? data.name.value : this.name,
      json: data.json.present ? data.json.value : this.json,
      schemaV: data.schemaV.present ? data.schemaV.value : this.schemaV,
      updatedAt: data.updatedAt.present ? data.updatedAt.value : this.updatedAt,
    );
  }

  @override
  String toString() {
    return (StringBuffer('ChartPreset(')
          ..write('id: $id, ')
          ..write('name: $name, ')
          ..write('json: $json, ')
          ..write('schemaV: $schemaV, ')
          ..write('updatedAt: $updatedAt')
          ..write(')'))
        .toString();
  }

  @override
  int get hashCode => Object.hash(id, name, json, schemaV, updatedAt);
  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      (other is ChartPreset &&
          other.id == this.id &&
          other.name == this.name &&
          other.json == this.json &&
          other.schemaV == this.schemaV &&
          other.updatedAt == this.updatedAt);
}

class ChartPresetsCompanion extends UpdateCompanion<ChartPreset> {
  final Value<String> id;
  final Value<String> name;
  final Value<String> json;
  final Value<int> schemaV;
  final Value<int> updatedAt;
  final Value<int> rowid;
  const ChartPresetsCompanion({
    this.id = const Value.absent(),
    this.name = const Value.absent(),
    this.json = const Value.absent(),
    this.schemaV = const Value.absent(),
    this.updatedAt = const Value.absent(),
    this.rowid = const Value.absent(),
  });
  ChartPresetsCompanion.insert({
    required String id,
    required String name,
    required String json,
    this.schemaV = const Value.absent(),
    required int updatedAt,
    this.rowid = const Value.absent(),
  }) : id = Value(id),
       name = Value(name),
       json = Value(json),
       updatedAt = Value(updatedAt);
  static Insertable<ChartPreset> custom({
    Expression<String>? id,
    Expression<String>? name,
    Expression<String>? json,
    Expression<int>? schemaV,
    Expression<int>? updatedAt,
    Expression<int>? rowid,
  }) {
    return RawValuesInsertable({
      if (id != null) 'id': id,
      if (name != null) 'name': name,
      if (json != null) 'json': json,
      if (schemaV != null) 'schema_v': schemaV,
      if (updatedAt != null) 'updated_at': updatedAt,
      if (rowid != null) 'rowid': rowid,
    });
  }

  ChartPresetsCompanion copyWith({
    Value<String>? id,
    Value<String>? name,
    Value<String>? json,
    Value<int>? schemaV,
    Value<int>? updatedAt,
    Value<int>? rowid,
  }) {
    return ChartPresetsCompanion(
      id: id ?? this.id,
      name: name ?? this.name,
      json: json ?? this.json,
      schemaV: schemaV ?? this.schemaV,
      updatedAt: updatedAt ?? this.updatedAt,
      rowid: rowid ?? this.rowid,
    );
  }

  @override
  Map<String, Expression> toColumns(bool nullToAbsent) {
    final map = <String, Expression>{};
    if (id.present) {
      map['id'] = Variable<String>(id.value);
    }
    if (name.present) {
      map['name'] = Variable<String>(name.value);
    }
    if (json.present) {
      map['json'] = Variable<String>(json.value);
    }
    if (schemaV.present) {
      map['schema_v'] = Variable<int>(schemaV.value);
    }
    if (updatedAt.present) {
      map['updated_at'] = Variable<int>(updatedAt.value);
    }
    if (rowid.present) {
      map['rowid'] = Variable<int>(rowid.value);
    }
    return map;
  }

  @override
  String toString() {
    return (StringBuffer('ChartPresetsCompanion(')
          ..write('id: $id, ')
          ..write('name: $name, ')
          ..write('json: $json, ')
          ..write('schemaV: $schemaV, ')
          ..write('updatedAt: $updatedAt, ')
          ..write('rowid: $rowid')
          ..write(')'))
        .toString();
  }
}

class $DrillPresetsTable extends DrillPresets
    with TableInfo<$DrillPresetsTable, DrillPreset> {
  @override
  final GeneratedDatabase attachedDatabase;
  final String? _alias;
  $DrillPresetsTable(this.attachedDatabase, [this._alias]);
  static const VerificationMeta _idMeta = const VerificationMeta('id');
  @override
  late final GeneratedColumn<String> id = GeneratedColumn<String>(
    'id',
    aliasedName,
    false,
    type: DriftSqlType.string,
    requiredDuringInsert: true,
  );
  static const VerificationMeta _nameMeta = const VerificationMeta('name');
  @override
  late final GeneratedColumn<String> name = GeneratedColumn<String>(
    'name',
    aliasedName,
    false,
    type: DriftSqlType.string,
    requiredDuringInsert: true,
  );
  static const VerificationMeta _elevationDegMeta = const VerificationMeta(
    'elevationDeg',
  );
  @override
  late final GeneratedColumn<double> elevationDeg = GeneratedColumn<double>(
    'elevation_deg',
    aliasedName,
    false,
    type: DriftSqlType.double,
    requiredDuringInsert: true,
  );
  static const VerificationMeta _azimuthDegMeta = const VerificationMeta(
    'azimuthDeg',
  );
  @override
  late final GeneratedColumn<double> azimuthDeg = GeneratedColumn<double>(
    'azimuth_deg',
    aliasedName,
    false,
    type: DriftSqlType.double,
    requiredDuringInsert: true,
  );
  static const VerificationMeta _rollDegMeta = const VerificationMeta(
    'rollDeg',
  );
  @override
  late final GeneratedColumn<double> rollDeg = GeneratedColumn<double>(
    'roll_deg',
    aliasedName,
    true,
    type: DriftSqlType.double,
    requiredDuringInsert: false,
  );
  static const VerificationMeta _marginPctMeta = const VerificationMeta(
    'marginPct',
  );
  @override
  late final GeneratedColumn<int> marginPct = GeneratedColumn<int>(
    'margin_pct',
    aliasedName,
    false,
    type: DriftSqlType.int,
    requiredDuringInsert: false,
    defaultValue: const Constant(50),
  );
  static const VerificationMeta _isStarterMeta = const VerificationMeta(
    'isStarter',
  );
  @override
  late final GeneratedColumn<bool> isStarter = GeneratedColumn<bool>(
    'is_starter',
    aliasedName,
    false,
    type: DriftSqlType.bool,
    requiredDuringInsert: false,
    defaultConstraints: GeneratedColumn.constraintIsAlways(
      'CHECK ("is_starter" IN (0, 1))',
    ),
    defaultValue: const Constant(false),
  );
  @override
  List<GeneratedColumn> get $columns => [
    id,
    name,
    elevationDeg,
    azimuthDeg,
    rollDeg,
    marginPct,
    isStarter,
  ];
  @override
  String get aliasedName => _alias ?? actualTableName;
  @override
  String get actualTableName => $name;
  static const String $name = 'drill_presets';
  @override
  VerificationContext validateIntegrity(
    Insertable<DrillPreset> instance, {
    bool isInserting = false,
  }) {
    final context = VerificationContext();
    final data = instance.toColumns(true);
    if (data.containsKey('id')) {
      context.handle(_idMeta, id.isAcceptableOrUnknown(data['id']!, _idMeta));
    } else if (isInserting) {
      context.missing(_idMeta);
    }
    if (data.containsKey('name')) {
      context.handle(
        _nameMeta,
        name.isAcceptableOrUnknown(data['name']!, _nameMeta),
      );
    } else if (isInserting) {
      context.missing(_nameMeta);
    }
    if (data.containsKey('elevation_deg')) {
      context.handle(
        _elevationDegMeta,
        elevationDeg.isAcceptableOrUnknown(
          data['elevation_deg']!,
          _elevationDegMeta,
        ),
      );
    } else if (isInserting) {
      context.missing(_elevationDegMeta);
    }
    if (data.containsKey('azimuth_deg')) {
      context.handle(
        _azimuthDegMeta,
        azimuthDeg.isAcceptableOrUnknown(data['azimuth_deg']!, _azimuthDegMeta),
      );
    } else if (isInserting) {
      context.missing(_azimuthDegMeta);
    }
    if (data.containsKey('roll_deg')) {
      context.handle(
        _rollDegMeta,
        rollDeg.isAcceptableOrUnknown(data['roll_deg']!, _rollDegMeta),
      );
    }
    if (data.containsKey('margin_pct')) {
      context.handle(
        _marginPctMeta,
        marginPct.isAcceptableOrUnknown(data['margin_pct']!, _marginPctMeta),
      );
    }
    if (data.containsKey('is_starter')) {
      context.handle(
        _isStarterMeta,
        isStarter.isAcceptableOrUnknown(data['is_starter']!, _isStarterMeta),
      );
    }
    return context;
  }

  @override
  Set<GeneratedColumn> get $primaryKey => {id};
  @override
  DrillPreset map(Map<String, dynamic> data, {String? tablePrefix}) {
    final effectivePrefix = tablePrefix != null ? '$tablePrefix.' : '';
    return DrillPreset(
      id: attachedDatabase.typeMapping.read(
        DriftSqlType.string,
        data['${effectivePrefix}id'],
      )!,
      name: attachedDatabase.typeMapping.read(
        DriftSqlType.string,
        data['${effectivePrefix}name'],
      )!,
      elevationDeg: attachedDatabase.typeMapping.read(
        DriftSqlType.double,
        data['${effectivePrefix}elevation_deg'],
      )!,
      azimuthDeg: attachedDatabase.typeMapping.read(
        DriftSqlType.double,
        data['${effectivePrefix}azimuth_deg'],
      )!,
      rollDeg: attachedDatabase.typeMapping.read(
        DriftSqlType.double,
        data['${effectivePrefix}roll_deg'],
      ),
      marginPct: attachedDatabase.typeMapping.read(
        DriftSqlType.int,
        data['${effectivePrefix}margin_pct'],
      )!,
      isStarter: attachedDatabase.typeMapping.read(
        DriftSqlType.bool,
        data['${effectivePrefix}is_starter'],
      )!,
    );
  }

  @override
  $DrillPresetsTable createAlias(String alias) {
    return $DrillPresetsTable(attachedDatabase, alias);
  }
}

class DrillPreset extends DataClass implements Insertable<DrillPreset> {
  /// UUID v4.
  final String id;

  /// Name.
  final String name;

  /// Elevation above the horizontal, degrees.
  final double elevationDeg;

  /// Azimuth from shomen, degrees.
  final double azimuthDeg;

  /// Roll; null ignores the YZ plane.
  final double? rollDeg;

  /// Margin percentage.
  final int marginPct;

  /// Seeded on first run.
  final bool isStarter;
  const DrillPreset({
    required this.id,
    required this.name,
    required this.elevationDeg,
    required this.azimuthDeg,
    this.rollDeg,
    required this.marginPct,
    required this.isStarter,
  });
  @override
  Map<String, Expression> toColumns(bool nullToAbsent) {
    final map = <String, Expression>{};
    map['id'] = Variable<String>(id);
    map['name'] = Variable<String>(name);
    map['elevation_deg'] = Variable<double>(elevationDeg);
    map['azimuth_deg'] = Variable<double>(azimuthDeg);
    if (!nullToAbsent || rollDeg != null) {
      map['roll_deg'] = Variable<double>(rollDeg);
    }
    map['margin_pct'] = Variable<int>(marginPct);
    map['is_starter'] = Variable<bool>(isStarter);
    return map;
  }

  DrillPresetsCompanion toCompanion(bool nullToAbsent) {
    return DrillPresetsCompanion(
      id: Value(id),
      name: Value(name),
      elevationDeg: Value(elevationDeg),
      azimuthDeg: Value(azimuthDeg),
      rollDeg: rollDeg == null && nullToAbsent
          ? const Value.absent()
          : Value(rollDeg),
      marginPct: Value(marginPct),
      isStarter: Value(isStarter),
    );
  }

  factory DrillPreset.fromJson(
    Map<String, dynamic> json, {
    ValueSerializer? serializer,
  }) {
    serializer ??= driftRuntimeOptions.defaultSerializer;
    return DrillPreset(
      id: serializer.fromJson<String>(json['id']),
      name: serializer.fromJson<String>(json['name']),
      elevationDeg: serializer.fromJson<double>(json['elevationDeg']),
      azimuthDeg: serializer.fromJson<double>(json['azimuthDeg']),
      rollDeg: serializer.fromJson<double?>(json['rollDeg']),
      marginPct: serializer.fromJson<int>(json['marginPct']),
      isStarter: serializer.fromJson<bool>(json['isStarter']),
    );
  }
  @override
  Map<String, dynamic> toJson({ValueSerializer? serializer}) {
    serializer ??= driftRuntimeOptions.defaultSerializer;
    return <String, dynamic>{
      'id': serializer.toJson<String>(id),
      'name': serializer.toJson<String>(name),
      'elevationDeg': serializer.toJson<double>(elevationDeg),
      'azimuthDeg': serializer.toJson<double>(azimuthDeg),
      'rollDeg': serializer.toJson<double?>(rollDeg),
      'marginPct': serializer.toJson<int>(marginPct),
      'isStarter': serializer.toJson<bool>(isStarter),
    };
  }

  DrillPreset copyWith({
    String? id,
    String? name,
    double? elevationDeg,
    double? azimuthDeg,
    Value<double?> rollDeg = const Value.absent(),
    int? marginPct,
    bool? isStarter,
  }) => DrillPreset(
    id: id ?? this.id,
    name: name ?? this.name,
    elevationDeg: elevationDeg ?? this.elevationDeg,
    azimuthDeg: azimuthDeg ?? this.azimuthDeg,
    rollDeg: rollDeg.present ? rollDeg.value : this.rollDeg,
    marginPct: marginPct ?? this.marginPct,
    isStarter: isStarter ?? this.isStarter,
  );
  DrillPreset copyWithCompanion(DrillPresetsCompanion data) {
    return DrillPreset(
      id: data.id.present ? data.id.value : this.id,
      name: data.name.present ? data.name.value : this.name,
      elevationDeg: data.elevationDeg.present
          ? data.elevationDeg.value
          : this.elevationDeg,
      azimuthDeg: data.azimuthDeg.present
          ? data.azimuthDeg.value
          : this.azimuthDeg,
      rollDeg: data.rollDeg.present ? data.rollDeg.value : this.rollDeg,
      marginPct: data.marginPct.present ? data.marginPct.value : this.marginPct,
      isStarter: data.isStarter.present ? data.isStarter.value : this.isStarter,
    );
  }

  @override
  String toString() {
    return (StringBuffer('DrillPreset(')
          ..write('id: $id, ')
          ..write('name: $name, ')
          ..write('elevationDeg: $elevationDeg, ')
          ..write('azimuthDeg: $azimuthDeg, ')
          ..write('rollDeg: $rollDeg, ')
          ..write('marginPct: $marginPct, ')
          ..write('isStarter: $isStarter')
          ..write(')'))
        .toString();
  }

  @override
  int get hashCode => Object.hash(
    id,
    name,
    elevationDeg,
    azimuthDeg,
    rollDeg,
    marginPct,
    isStarter,
  );
  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      (other is DrillPreset &&
          other.id == this.id &&
          other.name == this.name &&
          other.elevationDeg == this.elevationDeg &&
          other.azimuthDeg == this.azimuthDeg &&
          other.rollDeg == this.rollDeg &&
          other.marginPct == this.marginPct &&
          other.isStarter == this.isStarter);
}

class DrillPresetsCompanion extends UpdateCompanion<DrillPreset> {
  final Value<String> id;
  final Value<String> name;
  final Value<double> elevationDeg;
  final Value<double> azimuthDeg;
  final Value<double?> rollDeg;
  final Value<int> marginPct;
  final Value<bool> isStarter;
  final Value<int> rowid;
  const DrillPresetsCompanion({
    this.id = const Value.absent(),
    this.name = const Value.absent(),
    this.elevationDeg = const Value.absent(),
    this.azimuthDeg = const Value.absent(),
    this.rollDeg = const Value.absent(),
    this.marginPct = const Value.absent(),
    this.isStarter = const Value.absent(),
    this.rowid = const Value.absent(),
  });
  DrillPresetsCompanion.insert({
    required String id,
    required String name,
    required double elevationDeg,
    required double azimuthDeg,
    this.rollDeg = const Value.absent(),
    this.marginPct = const Value.absent(),
    this.isStarter = const Value.absent(),
    this.rowid = const Value.absent(),
  }) : id = Value(id),
       name = Value(name),
       elevationDeg = Value(elevationDeg),
       azimuthDeg = Value(azimuthDeg);
  static Insertable<DrillPreset> custom({
    Expression<String>? id,
    Expression<String>? name,
    Expression<double>? elevationDeg,
    Expression<double>? azimuthDeg,
    Expression<double>? rollDeg,
    Expression<int>? marginPct,
    Expression<bool>? isStarter,
    Expression<int>? rowid,
  }) {
    return RawValuesInsertable({
      if (id != null) 'id': id,
      if (name != null) 'name': name,
      if (elevationDeg != null) 'elevation_deg': elevationDeg,
      if (azimuthDeg != null) 'azimuth_deg': azimuthDeg,
      if (rollDeg != null) 'roll_deg': rollDeg,
      if (marginPct != null) 'margin_pct': marginPct,
      if (isStarter != null) 'is_starter': isStarter,
      if (rowid != null) 'rowid': rowid,
    });
  }

  DrillPresetsCompanion copyWith({
    Value<String>? id,
    Value<String>? name,
    Value<double>? elevationDeg,
    Value<double>? azimuthDeg,
    Value<double?>? rollDeg,
    Value<int>? marginPct,
    Value<bool>? isStarter,
    Value<int>? rowid,
  }) {
    return DrillPresetsCompanion(
      id: id ?? this.id,
      name: name ?? this.name,
      elevationDeg: elevationDeg ?? this.elevationDeg,
      azimuthDeg: azimuthDeg ?? this.azimuthDeg,
      rollDeg: rollDeg ?? this.rollDeg,
      marginPct: marginPct ?? this.marginPct,
      isStarter: isStarter ?? this.isStarter,
      rowid: rowid ?? this.rowid,
    );
  }

  @override
  Map<String, Expression> toColumns(bool nullToAbsent) {
    final map = <String, Expression>{};
    if (id.present) {
      map['id'] = Variable<String>(id.value);
    }
    if (name.present) {
      map['name'] = Variable<String>(name.value);
    }
    if (elevationDeg.present) {
      map['elevation_deg'] = Variable<double>(elevationDeg.value);
    }
    if (azimuthDeg.present) {
      map['azimuth_deg'] = Variable<double>(azimuthDeg.value);
    }
    if (rollDeg.present) {
      map['roll_deg'] = Variable<double>(rollDeg.value);
    }
    if (marginPct.present) {
      map['margin_pct'] = Variable<int>(marginPct.value);
    }
    if (isStarter.present) {
      map['is_starter'] = Variable<bool>(isStarter.value);
    }
    if (rowid.present) {
      map['rowid'] = Variable<int>(rowid.value);
    }
    return map;
  }

  @override
  String toString() {
    return (StringBuffer('DrillPresetsCompanion(')
          ..write('id: $id, ')
          ..write('name: $name, ')
          ..write('elevationDeg: $elevationDeg, ')
          ..write('azimuthDeg: $azimuthDeg, ')
          ..write('rollDeg: $rollDeg, ')
          ..write('marginPct: $marginPct, ')
          ..write('isStarter: $isStarter, ')
          ..write('rowid: $rowid')
          ..write(')'))
        .toString();
  }
}

class $ViewStatesTable extends ViewStates
    with TableInfo<$ViewStatesTable, ViewState> {
  @override
  final GeneratedDatabase attachedDatabase;
  final String? _alias;
  $ViewStatesTable(this.attachedDatabase, [this._alias]);
  static const VerificationMeta _entityIdMeta = const VerificationMeta(
    'entityId',
  );
  @override
  late final GeneratedColumn<String> entityId = GeneratedColumn<String>(
    'entity_id',
    aliasedName,
    false,
    type: DriftSqlType.string,
    requiredDuringInsert: true,
  );
  static const VerificationMeta _jsonMeta = const VerificationMeta('json');
  @override
  late final GeneratedColumn<String> json = GeneratedColumn<String>(
    'json',
    aliasedName,
    false,
    type: DriftSqlType.string,
    requiredDuringInsert: true,
  );
  static const VerificationMeta _schemaVMeta = const VerificationMeta(
    'schemaV',
  );
  @override
  late final GeneratedColumn<int> schemaV = GeneratedColumn<int>(
    'schema_v',
    aliasedName,
    false,
    type: DriftSqlType.int,
    requiredDuringInsert: false,
    defaultValue: const Constant(1),
  );
  static const VerificationMeta _updatedAtMeta = const VerificationMeta(
    'updatedAt',
  );
  @override
  late final GeneratedColumn<int> updatedAt = GeneratedColumn<int>(
    'updated_at',
    aliasedName,
    false,
    type: DriftSqlType.int,
    requiredDuringInsert: true,
  );
  @override
  List<GeneratedColumn> get $columns => [entityId, json, schemaV, updatedAt];
  @override
  String get aliasedName => _alias ?? actualTableName;
  @override
  String get actualTableName => $name;
  static const String $name = 'view_states';
  @override
  VerificationContext validateIntegrity(
    Insertable<ViewState> instance, {
    bool isInserting = false,
  }) {
    final context = VerificationContext();
    final data = instance.toColumns(true);
    if (data.containsKey('entity_id')) {
      context.handle(
        _entityIdMeta,
        entityId.isAcceptableOrUnknown(data['entity_id']!, _entityIdMeta),
      );
    } else if (isInserting) {
      context.missing(_entityIdMeta);
    }
    if (data.containsKey('json')) {
      context.handle(
        _jsonMeta,
        json.isAcceptableOrUnknown(data['json']!, _jsonMeta),
      );
    } else if (isInserting) {
      context.missing(_jsonMeta);
    }
    if (data.containsKey('schema_v')) {
      context.handle(
        _schemaVMeta,
        schemaV.isAcceptableOrUnknown(data['schema_v']!, _schemaVMeta),
      );
    }
    if (data.containsKey('updated_at')) {
      context.handle(
        _updatedAtMeta,
        updatedAt.isAcceptableOrUnknown(data['updated_at']!, _updatedAtMeta),
      );
    } else if (isInserting) {
      context.missing(_updatedAtMeta);
    }
    return context;
  }

  @override
  Set<GeneratedColumn> get $primaryKey => {entityId};
  @override
  ViewState map(Map<String, dynamic> data, {String? tablePrefix}) {
    final effectivePrefix = tablePrefix != null ? '$tablePrefix.' : '';
    return ViewState(
      entityId: attachedDatabase.typeMapping.read(
        DriftSqlType.string,
        data['${effectivePrefix}entity_id'],
      )!,
      json: attachedDatabase.typeMapping.read(
        DriftSqlType.string,
        data['${effectivePrefix}json'],
      )!,
      schemaV: attachedDatabase.typeMapping.read(
        DriftSqlType.int,
        data['${effectivePrefix}schema_v'],
      )!,
      updatedAt: attachedDatabase.typeMapping.read(
        DriftSqlType.int,
        data['${effectivePrefix}updated_at'],
      )!,
    );
  }

  @override
  $ViewStatesTable createAlias(String alias) {
    return $ViewStatesTable(attachedDatabase, alias);
  }
}

class ViewState extends DataClass implements Insertable<ViewState> {
  /// The session or workspace id.
  final String entityId;

  /// The state as JSON.
  final String json;

  /// Schema of the JSON.
  final int schemaV;

  /// Last change.
  final int updatedAt;
  const ViewState({
    required this.entityId,
    required this.json,
    required this.schemaV,
    required this.updatedAt,
  });
  @override
  Map<String, Expression> toColumns(bool nullToAbsent) {
    final map = <String, Expression>{};
    map['entity_id'] = Variable<String>(entityId);
    map['json'] = Variable<String>(json);
    map['schema_v'] = Variable<int>(schemaV);
    map['updated_at'] = Variable<int>(updatedAt);
    return map;
  }

  ViewStatesCompanion toCompanion(bool nullToAbsent) {
    return ViewStatesCompanion(
      entityId: Value(entityId),
      json: Value(json),
      schemaV: Value(schemaV),
      updatedAt: Value(updatedAt),
    );
  }

  factory ViewState.fromJson(
    Map<String, dynamic> json, {
    ValueSerializer? serializer,
  }) {
    serializer ??= driftRuntimeOptions.defaultSerializer;
    return ViewState(
      entityId: serializer.fromJson<String>(json['entityId']),
      json: serializer.fromJson<String>(json['json']),
      schemaV: serializer.fromJson<int>(json['schemaV']),
      updatedAt: serializer.fromJson<int>(json['updatedAt']),
    );
  }
  @override
  Map<String, dynamic> toJson({ValueSerializer? serializer}) {
    serializer ??= driftRuntimeOptions.defaultSerializer;
    return <String, dynamic>{
      'entityId': serializer.toJson<String>(entityId),
      'json': serializer.toJson<String>(json),
      'schemaV': serializer.toJson<int>(schemaV),
      'updatedAt': serializer.toJson<int>(updatedAt),
    };
  }

  ViewState copyWith({
    String? entityId,
    String? json,
    int? schemaV,
    int? updatedAt,
  }) => ViewState(
    entityId: entityId ?? this.entityId,
    json: json ?? this.json,
    schemaV: schemaV ?? this.schemaV,
    updatedAt: updatedAt ?? this.updatedAt,
  );
  ViewState copyWithCompanion(ViewStatesCompanion data) {
    return ViewState(
      entityId: data.entityId.present ? data.entityId.value : this.entityId,
      json: data.json.present ? data.json.value : this.json,
      schemaV: data.schemaV.present ? data.schemaV.value : this.schemaV,
      updatedAt: data.updatedAt.present ? data.updatedAt.value : this.updatedAt,
    );
  }

  @override
  String toString() {
    return (StringBuffer('ViewState(')
          ..write('entityId: $entityId, ')
          ..write('json: $json, ')
          ..write('schemaV: $schemaV, ')
          ..write('updatedAt: $updatedAt')
          ..write(')'))
        .toString();
  }

  @override
  int get hashCode => Object.hash(entityId, json, schemaV, updatedAt);
  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      (other is ViewState &&
          other.entityId == this.entityId &&
          other.json == this.json &&
          other.schemaV == this.schemaV &&
          other.updatedAt == this.updatedAt);
}

class ViewStatesCompanion extends UpdateCompanion<ViewState> {
  final Value<String> entityId;
  final Value<String> json;
  final Value<int> schemaV;
  final Value<int> updatedAt;
  final Value<int> rowid;
  const ViewStatesCompanion({
    this.entityId = const Value.absent(),
    this.json = const Value.absent(),
    this.schemaV = const Value.absent(),
    this.updatedAt = const Value.absent(),
    this.rowid = const Value.absent(),
  });
  ViewStatesCompanion.insert({
    required String entityId,
    required String json,
    this.schemaV = const Value.absent(),
    required int updatedAt,
    this.rowid = const Value.absent(),
  }) : entityId = Value(entityId),
       json = Value(json),
       updatedAt = Value(updatedAt);
  static Insertable<ViewState> custom({
    Expression<String>? entityId,
    Expression<String>? json,
    Expression<int>? schemaV,
    Expression<int>? updatedAt,
    Expression<int>? rowid,
  }) {
    return RawValuesInsertable({
      if (entityId != null) 'entity_id': entityId,
      if (json != null) 'json': json,
      if (schemaV != null) 'schema_v': schemaV,
      if (updatedAt != null) 'updated_at': updatedAt,
      if (rowid != null) 'rowid': rowid,
    });
  }

  ViewStatesCompanion copyWith({
    Value<String>? entityId,
    Value<String>? json,
    Value<int>? schemaV,
    Value<int>? updatedAt,
    Value<int>? rowid,
  }) {
    return ViewStatesCompanion(
      entityId: entityId ?? this.entityId,
      json: json ?? this.json,
      schemaV: schemaV ?? this.schemaV,
      updatedAt: updatedAt ?? this.updatedAt,
      rowid: rowid ?? this.rowid,
    );
  }

  @override
  Map<String, Expression> toColumns(bool nullToAbsent) {
    final map = <String, Expression>{};
    if (entityId.present) {
      map['entity_id'] = Variable<String>(entityId.value);
    }
    if (json.present) {
      map['json'] = Variable<String>(json.value);
    }
    if (schemaV.present) {
      map['schema_v'] = Variable<int>(schemaV.value);
    }
    if (updatedAt.present) {
      map['updated_at'] = Variable<int>(updatedAt.value);
    }
    if (rowid.present) {
      map['rowid'] = Variable<int>(rowid.value);
    }
    return map;
  }

  @override
  String toString() {
    return (StringBuffer('ViewStatesCompanion(')
          ..write('entityId: $entityId, ')
          ..write('json: $json, ')
          ..write('schemaV: $schemaV, ')
          ..write('updatedAt: $updatedAt, ')
          ..write('rowid: $rowid')
          ..write(')'))
        .toString();
  }
}

class $StickCalibrationsTable extends StickCalibrations
    with TableInfo<$StickCalibrationsTable, StickCalibration> {
  @override
  final GeneratedDatabase attachedDatabase;
  final String? _alias;
  $StickCalibrationsTable(this.attachedDatabase, [this._alias]);
  static const VerificationMeta _stickIdMeta = const VerificationMeta(
    'stickId',
  );
  @override
  late final GeneratedColumn<String> stickId = GeneratedColumn<String>(
    'stick_id',
    aliasedName,
    false,
    type: DriftSqlType.string,
    requiredDuringInsert: true,
  );
  static const VerificationMeta _gyroOffsetJsonMeta = const VerificationMeta(
    'gyroOffsetJson',
  );
  @override
  late final GeneratedColumn<String> gyroOffsetJson = GeneratedColumn<String>(
    'gyro_offset_json',
    aliasedName,
    false,
    type: DriftSqlType.string,
    requiredDuringInsert: true,
  );
  static const VerificationMeta _magCalJsonMeta = const VerificationMeta(
    'magCalJson',
  );
  @override
  late final GeneratedColumn<String> magCalJson = GeneratedColumn<String>(
    'mag_cal_json',
    aliasedName,
    false,
    type: DriftSqlType.string,
    requiredDuringInsert: true,
  );
  static const VerificationMeta _qualityMeta = const VerificationMeta(
    'quality',
  );
  @override
  late final GeneratedColumn<double> quality = GeneratedColumn<double>(
    'quality',
    aliasedName,
    false,
    type: DriftSqlType.double,
    requiredDuringInsert: false,
    defaultValue: const Constant(0),
  );
  static const VerificationMeta _updatedAtMeta = const VerificationMeta(
    'updatedAt',
  );
  @override
  late final GeneratedColumn<int> updatedAt = GeneratedColumn<int>(
    'updated_at',
    aliasedName,
    false,
    type: DriftSqlType.int,
    requiredDuringInsert: true,
  );
  @override
  List<GeneratedColumn> get $columns => [
    stickId,
    gyroOffsetJson,
    magCalJson,
    quality,
    updatedAt,
  ];
  @override
  String get aliasedName => _alias ?? actualTableName;
  @override
  String get actualTableName => $name;
  static const String $name = 'stick_calibrations';
  @override
  VerificationContext validateIntegrity(
    Insertable<StickCalibration> instance, {
    bool isInserting = false,
  }) {
    final context = VerificationContext();
    final data = instance.toColumns(true);
    if (data.containsKey('stick_id')) {
      context.handle(
        _stickIdMeta,
        stickId.isAcceptableOrUnknown(data['stick_id']!, _stickIdMeta),
      );
    } else if (isInserting) {
      context.missing(_stickIdMeta);
    }
    if (data.containsKey('gyro_offset_json')) {
      context.handle(
        _gyroOffsetJsonMeta,
        gyroOffsetJson.isAcceptableOrUnknown(
          data['gyro_offset_json']!,
          _gyroOffsetJsonMeta,
        ),
      );
    } else if (isInserting) {
      context.missing(_gyroOffsetJsonMeta);
    }
    if (data.containsKey('mag_cal_json')) {
      context.handle(
        _magCalJsonMeta,
        magCalJson.isAcceptableOrUnknown(
          data['mag_cal_json']!,
          _magCalJsonMeta,
        ),
      );
    } else if (isInserting) {
      context.missing(_magCalJsonMeta);
    }
    if (data.containsKey('quality')) {
      context.handle(
        _qualityMeta,
        quality.isAcceptableOrUnknown(data['quality']!, _qualityMeta),
      );
    }
    if (data.containsKey('updated_at')) {
      context.handle(
        _updatedAtMeta,
        updatedAt.isAcceptableOrUnknown(data['updated_at']!, _updatedAtMeta),
      );
    } else if (isInserting) {
      context.missing(_updatedAtMeta);
    }
    return context;
  }

  @override
  Set<GeneratedColumn> get $primaryKey => {stickId};
  @override
  StickCalibration map(Map<String, dynamic> data, {String? tablePrefix}) {
    final effectivePrefix = tablePrefix != null ? '$tablePrefix.' : '';
    return StickCalibration(
      stickId: attachedDatabase.typeMapping.read(
        DriftSqlType.string,
        data['${effectivePrefix}stick_id'],
      )!,
      gyroOffsetJson: attachedDatabase.typeMapping.read(
        DriftSqlType.string,
        data['${effectivePrefix}gyro_offset_json'],
      )!,
      magCalJson: attachedDatabase.typeMapping.read(
        DriftSqlType.string,
        data['${effectivePrefix}mag_cal_json'],
      )!,
      quality: attachedDatabase.typeMapping.read(
        DriftSqlType.double,
        data['${effectivePrefix}quality'],
      )!,
      updatedAt: attachedDatabase.typeMapping.read(
        DriftSqlType.int,
        data['${effectivePrefix}updated_at'],
      )!,
    );
  }

  @override
  $StickCalibrationsTable createAlias(String alias) {
    return $StickCalibrationsTable(attachedDatabase, alias);
  }
}

class StickCalibration extends DataClass
    implements Insertable<StickCalibration> {
  /// Stick id or bond.
  final String stickId;

  /// Gyro offsets as JSON.
  final String gyroOffsetJson;

  /// Per-end magnetic calibration as JSON.
  final String magCalJson;

  /// Quality of the magnetic fit, 0–1.
  final double quality;

  /// Last change.
  final int updatedAt;
  const StickCalibration({
    required this.stickId,
    required this.gyroOffsetJson,
    required this.magCalJson,
    required this.quality,
    required this.updatedAt,
  });
  @override
  Map<String, Expression> toColumns(bool nullToAbsent) {
    final map = <String, Expression>{};
    map['stick_id'] = Variable<String>(stickId);
    map['gyro_offset_json'] = Variable<String>(gyroOffsetJson);
    map['mag_cal_json'] = Variable<String>(magCalJson);
    map['quality'] = Variable<double>(quality);
    map['updated_at'] = Variable<int>(updatedAt);
    return map;
  }

  StickCalibrationsCompanion toCompanion(bool nullToAbsent) {
    return StickCalibrationsCompanion(
      stickId: Value(stickId),
      gyroOffsetJson: Value(gyroOffsetJson),
      magCalJson: Value(magCalJson),
      quality: Value(quality),
      updatedAt: Value(updatedAt),
    );
  }

  factory StickCalibration.fromJson(
    Map<String, dynamic> json, {
    ValueSerializer? serializer,
  }) {
    serializer ??= driftRuntimeOptions.defaultSerializer;
    return StickCalibration(
      stickId: serializer.fromJson<String>(json['stickId']),
      gyroOffsetJson: serializer.fromJson<String>(json['gyroOffsetJson']),
      magCalJson: serializer.fromJson<String>(json['magCalJson']),
      quality: serializer.fromJson<double>(json['quality']),
      updatedAt: serializer.fromJson<int>(json['updatedAt']),
    );
  }
  @override
  Map<String, dynamic> toJson({ValueSerializer? serializer}) {
    serializer ??= driftRuntimeOptions.defaultSerializer;
    return <String, dynamic>{
      'stickId': serializer.toJson<String>(stickId),
      'gyroOffsetJson': serializer.toJson<String>(gyroOffsetJson),
      'magCalJson': serializer.toJson<String>(magCalJson),
      'quality': serializer.toJson<double>(quality),
      'updatedAt': serializer.toJson<int>(updatedAt),
    };
  }

  StickCalibration copyWith({
    String? stickId,
    String? gyroOffsetJson,
    String? magCalJson,
    double? quality,
    int? updatedAt,
  }) => StickCalibration(
    stickId: stickId ?? this.stickId,
    gyroOffsetJson: gyroOffsetJson ?? this.gyroOffsetJson,
    magCalJson: magCalJson ?? this.magCalJson,
    quality: quality ?? this.quality,
    updatedAt: updatedAt ?? this.updatedAt,
  );
  StickCalibration copyWithCompanion(StickCalibrationsCompanion data) {
    return StickCalibration(
      stickId: data.stickId.present ? data.stickId.value : this.stickId,
      gyroOffsetJson: data.gyroOffsetJson.present
          ? data.gyroOffsetJson.value
          : this.gyroOffsetJson,
      magCalJson: data.magCalJson.present
          ? data.magCalJson.value
          : this.magCalJson,
      quality: data.quality.present ? data.quality.value : this.quality,
      updatedAt: data.updatedAt.present ? data.updatedAt.value : this.updatedAt,
    );
  }

  @override
  String toString() {
    return (StringBuffer('StickCalibration(')
          ..write('stickId: $stickId, ')
          ..write('gyroOffsetJson: $gyroOffsetJson, ')
          ..write('magCalJson: $magCalJson, ')
          ..write('quality: $quality, ')
          ..write('updatedAt: $updatedAt')
          ..write(')'))
        .toString();
  }

  @override
  int get hashCode =>
      Object.hash(stickId, gyroOffsetJson, magCalJson, quality, updatedAt);
  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      (other is StickCalibration &&
          other.stickId == this.stickId &&
          other.gyroOffsetJson == this.gyroOffsetJson &&
          other.magCalJson == this.magCalJson &&
          other.quality == this.quality &&
          other.updatedAt == this.updatedAt);
}

class StickCalibrationsCompanion extends UpdateCompanion<StickCalibration> {
  final Value<String> stickId;
  final Value<String> gyroOffsetJson;
  final Value<String> magCalJson;
  final Value<double> quality;
  final Value<int> updatedAt;
  final Value<int> rowid;
  const StickCalibrationsCompanion({
    this.stickId = const Value.absent(),
    this.gyroOffsetJson = const Value.absent(),
    this.magCalJson = const Value.absent(),
    this.quality = const Value.absent(),
    this.updatedAt = const Value.absent(),
    this.rowid = const Value.absent(),
  });
  StickCalibrationsCompanion.insert({
    required String stickId,
    required String gyroOffsetJson,
    required String magCalJson,
    this.quality = const Value.absent(),
    required int updatedAt,
    this.rowid = const Value.absent(),
  }) : stickId = Value(stickId),
       gyroOffsetJson = Value(gyroOffsetJson),
       magCalJson = Value(magCalJson),
       updatedAt = Value(updatedAt);
  static Insertable<StickCalibration> custom({
    Expression<String>? stickId,
    Expression<String>? gyroOffsetJson,
    Expression<String>? magCalJson,
    Expression<double>? quality,
    Expression<int>? updatedAt,
    Expression<int>? rowid,
  }) {
    return RawValuesInsertable({
      if (stickId != null) 'stick_id': stickId,
      if (gyroOffsetJson != null) 'gyro_offset_json': gyroOffsetJson,
      if (magCalJson != null) 'mag_cal_json': magCalJson,
      if (quality != null) 'quality': quality,
      if (updatedAt != null) 'updated_at': updatedAt,
      if (rowid != null) 'rowid': rowid,
    });
  }

  StickCalibrationsCompanion copyWith({
    Value<String>? stickId,
    Value<String>? gyroOffsetJson,
    Value<String>? magCalJson,
    Value<double>? quality,
    Value<int>? updatedAt,
    Value<int>? rowid,
  }) {
    return StickCalibrationsCompanion(
      stickId: stickId ?? this.stickId,
      gyroOffsetJson: gyroOffsetJson ?? this.gyroOffsetJson,
      magCalJson: magCalJson ?? this.magCalJson,
      quality: quality ?? this.quality,
      updatedAt: updatedAt ?? this.updatedAt,
      rowid: rowid ?? this.rowid,
    );
  }

  @override
  Map<String, Expression> toColumns(bool nullToAbsent) {
    final map = <String, Expression>{};
    if (stickId.present) {
      map['stick_id'] = Variable<String>(stickId.value);
    }
    if (gyroOffsetJson.present) {
      map['gyro_offset_json'] = Variable<String>(gyroOffsetJson.value);
    }
    if (magCalJson.present) {
      map['mag_cal_json'] = Variable<String>(magCalJson.value);
    }
    if (quality.present) {
      map['quality'] = Variable<double>(quality.value);
    }
    if (updatedAt.present) {
      map['updated_at'] = Variable<int>(updatedAt.value);
    }
    if (rowid.present) {
      map['rowid'] = Variable<int>(rowid.value);
    }
    return map;
  }

  @override
  String toString() {
    return (StringBuffer('StickCalibrationsCompanion(')
          ..write('stickId: $stickId, ')
          ..write('gyroOffsetJson: $gyroOffsetJson, ')
          ..write('magCalJson: $magCalJson, ')
          ..write('quality: $quality, ')
          ..write('updatedAt: $updatedAt, ')
          ..write('rowid: $rowid')
          ..write(')'))
        .toString();
  }
}

class $SessionBlobsTable extends SessionBlobs
    with TableInfo<$SessionBlobsTable, SessionBlob> {
  @override
  final GeneratedDatabase attachedDatabase;
  final String? _alias;
  $SessionBlobsTable(this.attachedDatabase, [this._alias]);
  static const VerificationMeta _fileNameMeta = const VerificationMeta(
    'fileName',
  );
  @override
  late final GeneratedColumn<String> fileName = GeneratedColumn<String>(
    'file_name',
    aliasedName,
    false,
    type: DriftSqlType.string,
    requiredDuringInsert: true,
  );
  static const VerificationMeta _chunkIndexMeta = const VerificationMeta(
    'chunkIndex',
  );
  @override
  late final GeneratedColumn<int> chunkIndex = GeneratedColumn<int>(
    'chunk_index',
    aliasedName,
    false,
    type: DriftSqlType.int,
    requiredDuringInsert: true,
  );
  static const VerificationMeta _bytesMeta = const VerificationMeta('bytes');
  @override
  late final GeneratedColumn<Uint8List> bytes = GeneratedColumn<Uint8List>(
    'bytes',
    aliasedName,
    false,
    type: DriftSqlType.blob,
    requiredDuringInsert: true,
  );
  @override
  List<GeneratedColumn> get $columns => [fileName, chunkIndex, bytes];
  @override
  String get aliasedName => _alias ?? actualTableName;
  @override
  String get actualTableName => $name;
  static const String $name = 'session_blobs';
  @override
  VerificationContext validateIntegrity(
    Insertable<SessionBlob> instance, {
    bool isInserting = false,
  }) {
    final context = VerificationContext();
    final data = instance.toColumns(true);
    if (data.containsKey('file_name')) {
      context.handle(
        _fileNameMeta,
        fileName.isAcceptableOrUnknown(data['file_name']!, _fileNameMeta),
      );
    } else if (isInserting) {
      context.missing(_fileNameMeta);
    }
    if (data.containsKey('chunk_index')) {
      context.handle(
        _chunkIndexMeta,
        chunkIndex.isAcceptableOrUnknown(data['chunk_index']!, _chunkIndexMeta),
      );
    } else if (isInserting) {
      context.missing(_chunkIndexMeta);
    }
    if (data.containsKey('bytes')) {
      context.handle(
        _bytesMeta,
        bytes.isAcceptableOrUnknown(data['bytes']!, _bytesMeta),
      );
    } else if (isInserting) {
      context.missing(_bytesMeta);
    }
    return context;
  }

  @override
  Set<GeneratedColumn> get $primaryKey => {fileName, chunkIndex};
  @override
  SessionBlob map(Map<String, dynamic> data, {String? tablePrefix}) {
    final effectivePrefix = tablePrefix != null ? '$tablePrefix.' : '';
    return SessionBlob(
      fileName: attachedDatabase.typeMapping.read(
        DriftSqlType.string,
        data['${effectivePrefix}file_name'],
      )!,
      chunkIndex: attachedDatabase.typeMapping.read(
        DriftSqlType.int,
        data['${effectivePrefix}chunk_index'],
      )!,
      bytes: attachedDatabase.typeMapping.read(
        DriftSqlType.blob,
        data['${effectivePrefix}bytes'],
      )!,
    );
  }

  @override
  $SessionBlobsTable createAlias(String alias) {
    return $SessionBlobsTable(attachedDatabase, alias);
  }
}

class SessionBlob extends DataClass implements Insertable<SessionBlob> {
  /// File name, as in `Sessions.rawFile`.
  final String fileName;

  /// Position of the chunk.
  final int chunkIndex;

  /// The bytes.
  final Uint8List bytes;
  const SessionBlob({
    required this.fileName,
    required this.chunkIndex,
    required this.bytes,
  });
  @override
  Map<String, Expression> toColumns(bool nullToAbsent) {
    final map = <String, Expression>{};
    map['file_name'] = Variable<String>(fileName);
    map['chunk_index'] = Variable<int>(chunkIndex);
    map['bytes'] = Variable<Uint8List>(bytes);
    return map;
  }

  SessionBlobsCompanion toCompanion(bool nullToAbsent) {
    return SessionBlobsCompanion(
      fileName: Value(fileName),
      chunkIndex: Value(chunkIndex),
      bytes: Value(bytes),
    );
  }

  factory SessionBlob.fromJson(
    Map<String, dynamic> json, {
    ValueSerializer? serializer,
  }) {
    serializer ??= driftRuntimeOptions.defaultSerializer;
    return SessionBlob(
      fileName: serializer.fromJson<String>(json['fileName']),
      chunkIndex: serializer.fromJson<int>(json['chunkIndex']),
      bytes: serializer.fromJson<Uint8List>(json['bytes']),
    );
  }
  @override
  Map<String, dynamic> toJson({ValueSerializer? serializer}) {
    serializer ??= driftRuntimeOptions.defaultSerializer;
    return <String, dynamic>{
      'fileName': serializer.toJson<String>(fileName),
      'chunkIndex': serializer.toJson<int>(chunkIndex),
      'bytes': serializer.toJson<Uint8List>(bytes),
    };
  }

  SessionBlob copyWith({String? fileName, int? chunkIndex, Uint8List? bytes}) =>
      SessionBlob(
        fileName: fileName ?? this.fileName,
        chunkIndex: chunkIndex ?? this.chunkIndex,
        bytes: bytes ?? this.bytes,
      );
  SessionBlob copyWithCompanion(SessionBlobsCompanion data) {
    return SessionBlob(
      fileName: data.fileName.present ? data.fileName.value : this.fileName,
      chunkIndex: data.chunkIndex.present
          ? data.chunkIndex.value
          : this.chunkIndex,
      bytes: data.bytes.present ? data.bytes.value : this.bytes,
    );
  }

  @override
  String toString() {
    return (StringBuffer('SessionBlob(')
          ..write('fileName: $fileName, ')
          ..write('chunkIndex: $chunkIndex, ')
          ..write('bytes: $bytes')
          ..write(')'))
        .toString();
  }

  @override
  int get hashCode =>
      Object.hash(fileName, chunkIndex, $driftBlobEquality.hash(bytes));
  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      (other is SessionBlob &&
          other.fileName == this.fileName &&
          other.chunkIndex == this.chunkIndex &&
          $driftBlobEquality.equals(other.bytes, this.bytes));
}

class SessionBlobsCompanion extends UpdateCompanion<SessionBlob> {
  final Value<String> fileName;
  final Value<int> chunkIndex;
  final Value<Uint8List> bytes;
  final Value<int> rowid;
  const SessionBlobsCompanion({
    this.fileName = const Value.absent(),
    this.chunkIndex = const Value.absent(),
    this.bytes = const Value.absent(),
    this.rowid = const Value.absent(),
  });
  SessionBlobsCompanion.insert({
    required String fileName,
    required int chunkIndex,
    required Uint8List bytes,
    this.rowid = const Value.absent(),
  }) : fileName = Value(fileName),
       chunkIndex = Value(chunkIndex),
       bytes = Value(bytes);
  static Insertable<SessionBlob> custom({
    Expression<String>? fileName,
    Expression<int>? chunkIndex,
    Expression<Uint8List>? bytes,
    Expression<int>? rowid,
  }) {
    return RawValuesInsertable({
      if (fileName != null) 'file_name': fileName,
      if (chunkIndex != null) 'chunk_index': chunkIndex,
      if (bytes != null) 'bytes': bytes,
      if (rowid != null) 'rowid': rowid,
    });
  }

  SessionBlobsCompanion copyWith({
    Value<String>? fileName,
    Value<int>? chunkIndex,
    Value<Uint8List>? bytes,
    Value<int>? rowid,
  }) {
    return SessionBlobsCompanion(
      fileName: fileName ?? this.fileName,
      chunkIndex: chunkIndex ?? this.chunkIndex,
      bytes: bytes ?? this.bytes,
      rowid: rowid ?? this.rowid,
    );
  }

  @override
  Map<String, Expression> toColumns(bool nullToAbsent) {
    final map = <String, Expression>{};
    if (fileName.present) {
      map['file_name'] = Variable<String>(fileName.value);
    }
    if (chunkIndex.present) {
      map['chunk_index'] = Variable<int>(chunkIndex.value);
    }
    if (bytes.present) {
      map['bytes'] = Variable<Uint8List>(bytes.value);
    }
    if (rowid.present) {
      map['rowid'] = Variable<int>(rowid.value);
    }
    return map;
  }

  @override
  String toString() {
    return (StringBuffer('SessionBlobsCompanion(')
          ..write('fileName: $fileName, ')
          ..write('chunkIndex: $chunkIndex, ')
          ..write('bytes: $bytes, ')
          ..write('rowid: $rowid')
          ..write(')'))
        .toString();
  }
}

abstract class _$AppDatabase extends GeneratedDatabase {
  _$AppDatabase(QueryExecutor e) : super(e);
  $AppDatabaseManager get managers => $AppDatabaseManager(this);
  late final $SessionsTable sessions = $SessionsTable(this);
  late final $TimingDraftsTable timingDrafts = $TimingDraftsTable(this);
  late final $MovementPresetsTable movementPresets = $MovementPresetsTable(
    this,
  );
  late final $ChartPresetsTable chartPresets = $ChartPresetsTable(this);
  late final $DrillPresetsTable drillPresets = $DrillPresetsTable(this);
  late final $ViewStatesTable viewStates = $ViewStatesTable(this);
  late final $StickCalibrationsTable stickCalibrations =
      $StickCalibrationsTable(this);
  late final $SessionBlobsTable sessionBlobs = $SessionBlobsTable(this);
  late final Index sessionsDeletedStarted = Index(
    'sessions_deleted_started',
    'CREATE INDEX sessions_deleted_started ON sessions (deleted_at, started_at)',
  );
  late final Index sessionsFollows = Index(
    'sessions_follows',
    'CREATE INDEX sessions_follows ON sessions (follows_id)',
  );
  late final Index sessionsMode = Index(
    'sessions_mode',
    'CREATE INDEX sessions_mode ON sessions (mode)',
  );
  late final Index sessionsReferenceUuid = Index(
    'sessions_reference_uuid',
    'CREATE INDEX sessions_reference_uuid ON sessions (reference_uuid)',
  );
  @override
  Iterable<TableInfo<Table, Object?>> get allTables =>
      allSchemaEntities.whereType<TableInfo<Table, Object?>>();
  @override
  List<DatabaseSchemaEntity> get allSchemaEntities => [
    sessions,
    timingDrafts,
    movementPresets,
    chartPresets,
    drillPresets,
    viewStates,
    stickCalibrations,
    sessionBlobs,
    sessionsDeletedStarted,
    sessionsFollows,
    sessionsMode,
    sessionsReferenceUuid,
  ];
  @override
  StreamQueryUpdateRules get streamUpdateRules => const StreamQueryUpdateRules([
    WritePropagation(
      on: TableUpdateQuery.onTableName(
        'sessions',
        limitUpdateKind: UpdateKind.delete,
      ),
      result: [TableUpdate('sessions', kind: UpdateKind.update)],
    ),
    WritePropagation(
      on: TableUpdateQuery.onTableName(
        'sessions',
        limitUpdateKind: UpdateKind.delete,
      ),
      result: [TableUpdate('timing_drafts', kind: UpdateKind.delete)],
    ),
    WritePropagation(
      on: TableUpdateQuery.onTableName(
        'sessions',
        limitUpdateKind: UpdateKind.delete,
      ),
      result: [TableUpdate('movement_presets', kind: UpdateKind.delete)],
    ),
  ]);
}

typedef $$SessionsTableCreateCompanionBuilder = SessionsCompanion Function({
  required String id,
  Value<String?> ownerId,
  Value<String> name,
  Value<String> notes,
  required int startedAt,
  Value<int> durationMs,
  Value<String> mode,
  Value<String?> followsId,
  Value<String?> timingSnapshotJson,
  Value<String?> scoringSnapshotJson,
  Value<String> calibrationJson,
  Value<String> firmwareVersion,
  Value<String> topology,
  Value<int> gapCount,
  Value<bool> interrupted,
  Value<int?> importedAt,
  Value<double?> accuracySummary,
  Value<int?> deletedAt,
  Value<String?> referenceUuid,
  Value<String?> savedScoresJson,
  Value<bool> approximateReplay,
  Value<String> rawFile,
  Value<int> rowid,
});
typedef $$SessionsTableUpdateCompanionBuilder = SessionsCompanion Function({
  Value<String> id,
  Value<String?> ownerId,
  Value<String> name,
  Value<String> notes,
  Value<int> startedAt,
  Value<int> durationMs,
  Value<String> mode,
  Value<String?> followsId,
  Value<String?> timingSnapshotJson,
  Value<String?> scoringSnapshotJson,
  Value<String> calibrationJson,
  Value<String> firmwareVersion,
  Value<String> topology,
  Value<int> gapCount,
  Value<bool> interrupted,
  Value<int?> importedAt,
  Value<double?> accuracySummary,
  Value<int?> deletedAt,
  Value<String?> referenceUuid,
  Value<String?> savedScoresJson,
  Value<bool> approximateReplay,
  Value<String> rawFile,
  Value<int> rowid,
});

final class $$SessionsTableReferences
    extends BaseReferences<_$AppDatabase, $SessionsTable, Session> {
  $$SessionsTableReferences(super.$_db, super.$_table, super.$_typedResult);

  static $SessionsTable _followsIdTable(_$AppDatabase db) =>
      db.sessions.createAlias('sessions__follows_id__sessions__id');

  $$SessionsTableProcessedTableManager? get followsId {
    final $_column = $_itemColumn<String>('follows_id');
    if ($_column == null) return null;
    final manager = $$SessionsTableTableManager(
      $_db,
      $_db.sessions,
    ).filter((f) => f.id.sqlEquals($_column));
    final item = $_typedResult.readTableOrNull(_followsIdTable($_db));
    if (item == null) return manager;
    return ProcessedTableManager(
      manager.$state.copyWith(prefetchedData: [item]),
    );
  }

  static MultiTypedResultKey<$TimingDraftsTable, List<TimingDraft>>
  _timingDraftsRefsTable(_$AppDatabase db) => MultiTypedResultKey.fromTable(
    db.timingDrafts,
    aliasName: 'sessions__id__timing_drafts__session_id',
  );

  $$TimingDraftsTableProcessedTableManager get timingDraftsRefs {
    final manager = $$TimingDraftsTableTableManager(
      $_db,
      $_db.timingDrafts,
    ).filter((f) => f.sessionId.id.sqlEquals($_itemColumn<String>('id')!));

    final cache = $_typedResult.readTableOrNull(_timingDraftsRefsTable($_db));
    return ProcessedTableManager(
      manager.$state.copyWith(prefetchedData: cache),
    );
  }

  static MultiTypedResultKey<$MovementPresetsTable, List<MovementPreset>>
  _movementPresetsRefsTable(_$AppDatabase db) => MultiTypedResultKey.fromTable(
    db.movementPresets,
    aliasName: 'sessions__id__movement_presets__reference_session_id',
  );

  $$MovementPresetsTableProcessedTableManager get movementPresetsRefs {
    final manager =
        $$MovementPresetsTableTableManager($_db, $_db.movementPresets).filter(
          (f) => f.referenceSessionId.id.sqlEquals($_itemColumn<String>('id')!),
        );

    final cache = $_typedResult.readTableOrNull(
      _movementPresetsRefsTable($_db),
    );
    return ProcessedTableManager(
      manager.$state.copyWith(prefetchedData: cache),
    );
  }
}

class $$SessionsTableFilterComposer
    extends Composer<_$AppDatabase, $SessionsTable> {
  $$SessionsTableFilterComposer({
    required super.$db,
    required super.$table,
    super.joinBuilder,
    super.$addJoinBuilderToRootComposer,
    super.$removeJoinBuilderFromRootComposer,
  });
  ColumnFilters<String> get id => $composableBuilder(
    column: $table.id,
    builder: (column) => ColumnFilters(column),
  );

  ColumnFilters<String> get ownerId => $composableBuilder(
    column: $table.ownerId,
    builder: (column) => ColumnFilters(column),
  );

  ColumnFilters<String> get name => $composableBuilder(
    column: $table.name,
    builder: (column) => ColumnFilters(column),
  );

  ColumnFilters<String> get notes => $composableBuilder(
    column: $table.notes,
    builder: (column) => ColumnFilters(column),
  );

  ColumnFilters<int> get startedAt => $composableBuilder(
    column: $table.startedAt,
    builder: (column) => ColumnFilters(column),
  );

  ColumnFilters<int> get durationMs => $composableBuilder(
    column: $table.durationMs,
    builder: (column) => ColumnFilters(column),
  );

  ColumnFilters<String> get mode => $composableBuilder(
    column: $table.mode,
    builder: (column) => ColumnFilters(column),
  );

  ColumnFilters<String> get timingSnapshotJson => $composableBuilder(
    column: $table.timingSnapshotJson,
    builder: (column) => ColumnFilters(column),
  );

  ColumnFilters<String> get scoringSnapshotJson => $composableBuilder(
    column: $table.scoringSnapshotJson,
    builder: (column) => ColumnFilters(column),
  );

  ColumnFilters<String> get calibrationJson => $composableBuilder(
    column: $table.calibrationJson,
    builder: (column) => ColumnFilters(column),
  );

  ColumnFilters<String> get firmwareVersion => $composableBuilder(
    column: $table.firmwareVersion,
    builder: (column) => ColumnFilters(column),
  );

  ColumnFilters<String> get topology => $composableBuilder(
    column: $table.topology,
    builder: (column) => ColumnFilters(column),
  );

  ColumnFilters<int> get gapCount => $composableBuilder(
    column: $table.gapCount,
    builder: (column) => ColumnFilters(column),
  );

  ColumnFilters<bool> get interrupted => $composableBuilder(
    column: $table.interrupted,
    builder: (column) => ColumnFilters(column),
  );

  ColumnFilters<int> get importedAt => $composableBuilder(
    column: $table.importedAt,
    builder: (column) => ColumnFilters(column),
  );

  ColumnFilters<double> get accuracySummary => $composableBuilder(
    column: $table.accuracySummary,
    builder: (column) => ColumnFilters(column),
  );

  ColumnFilters<int> get deletedAt => $composableBuilder(
    column: $table.deletedAt,
    builder: (column) => ColumnFilters(column),
  );

  ColumnFilters<String> get referenceUuid => $composableBuilder(
    column: $table.referenceUuid,
    builder: (column) => ColumnFilters(column),
  );

  ColumnFilters<String> get savedScoresJson => $composableBuilder(
    column: $table.savedScoresJson,
    builder: (column) => ColumnFilters(column),
  );

  ColumnFilters<bool> get approximateReplay => $composableBuilder(
    column: $table.approximateReplay,
    builder: (column) => ColumnFilters(column),
  );

  ColumnFilters<String> get rawFile => $composableBuilder(
    column: $table.rawFile,
    builder: (column) => ColumnFilters(column),
  );

  $$SessionsTableFilterComposer get followsId {
    final $$SessionsTableFilterComposer composer = $composerBuilder(
      composer: this,
      getCurrentColumn: (t) => t.followsId,
      referencedTable: $db.sessions,
      getReferencedColumn: (t) => t.id,
      builder:
          (
            joinBuilder, {
            $addJoinBuilderToRootComposer,
            $removeJoinBuilderFromRootComposer,
          }) => $$SessionsTableFilterComposer(
            $db: $db,
            $table: $db.sessions,
            $addJoinBuilderToRootComposer: $addJoinBuilderToRootComposer,
            joinBuilder: joinBuilder,
            $removeJoinBuilderFromRootComposer:
                $removeJoinBuilderFromRootComposer,
          ),
    );
    return composer;
  }

  Expression<bool> timingDraftsRefs(
    Expression<bool> Function($$TimingDraftsTableFilterComposer f) f,
  ) {
    final $$TimingDraftsTableFilterComposer composer = $composerBuilder(
      composer: this,
      getCurrentColumn: (t) => t.id,
      referencedTable: $db.timingDrafts,
      getReferencedColumn: (t) => t.sessionId,
      builder:
          (
            joinBuilder, {
            $addJoinBuilderToRootComposer,
            $removeJoinBuilderFromRootComposer,
          }) => $$TimingDraftsTableFilterComposer(
            $db: $db,
            $table: $db.timingDrafts,
            $addJoinBuilderToRootComposer: $addJoinBuilderToRootComposer,
            joinBuilder: joinBuilder,
            $removeJoinBuilderFromRootComposer:
                $removeJoinBuilderFromRootComposer,
          ),
    );
    return f(composer);
  }

  Expression<bool> movementPresetsRefs(
    Expression<bool> Function($$MovementPresetsTableFilterComposer f) f,
  ) {
    final $$MovementPresetsTableFilterComposer composer = $composerBuilder(
      composer: this,
      getCurrentColumn: (t) => t.id,
      referencedTable: $db.movementPresets,
      getReferencedColumn: (t) => t.referenceSessionId,
      builder:
          (
            joinBuilder, {
            $addJoinBuilderToRootComposer,
            $removeJoinBuilderFromRootComposer,
          }) => $$MovementPresetsTableFilterComposer(
            $db: $db,
            $table: $db.movementPresets,
            $addJoinBuilderToRootComposer: $addJoinBuilderToRootComposer,
            joinBuilder: joinBuilder,
            $removeJoinBuilderFromRootComposer:
                $removeJoinBuilderFromRootComposer,
          ),
    );
    return f(composer);
  }
}

class $$SessionsTableOrderingComposer
    extends Composer<_$AppDatabase, $SessionsTable> {
  $$SessionsTableOrderingComposer({
    required super.$db,
    required super.$table,
    super.joinBuilder,
    super.$addJoinBuilderToRootComposer,
    super.$removeJoinBuilderFromRootComposer,
  });
  ColumnOrderings<String> get id => $composableBuilder(
    column: $table.id,
    builder: (column) => ColumnOrderings(column),
  );

  ColumnOrderings<String> get ownerId => $composableBuilder(
    column: $table.ownerId,
    builder: (column) => ColumnOrderings(column),
  );

  ColumnOrderings<String> get name => $composableBuilder(
    column: $table.name,
    builder: (column) => ColumnOrderings(column),
  );

  ColumnOrderings<String> get notes => $composableBuilder(
    column: $table.notes,
    builder: (column) => ColumnOrderings(column),
  );

  ColumnOrderings<int> get startedAt => $composableBuilder(
    column: $table.startedAt,
    builder: (column) => ColumnOrderings(column),
  );

  ColumnOrderings<int> get durationMs => $composableBuilder(
    column: $table.durationMs,
    builder: (column) => ColumnOrderings(column),
  );

  ColumnOrderings<String> get mode => $composableBuilder(
    column: $table.mode,
    builder: (column) => ColumnOrderings(column),
  );

  ColumnOrderings<String> get timingSnapshotJson => $composableBuilder(
    column: $table.timingSnapshotJson,
    builder: (column) => ColumnOrderings(column),
  );

  ColumnOrderings<String> get scoringSnapshotJson => $composableBuilder(
    column: $table.scoringSnapshotJson,
    builder: (column) => ColumnOrderings(column),
  );

  ColumnOrderings<String> get calibrationJson => $composableBuilder(
    column: $table.calibrationJson,
    builder: (column) => ColumnOrderings(column),
  );

  ColumnOrderings<String> get firmwareVersion => $composableBuilder(
    column: $table.firmwareVersion,
    builder: (column) => ColumnOrderings(column),
  );

  ColumnOrderings<String> get topology => $composableBuilder(
    column: $table.topology,
    builder: (column) => ColumnOrderings(column),
  );

  ColumnOrderings<int> get gapCount => $composableBuilder(
    column: $table.gapCount,
    builder: (column) => ColumnOrderings(column),
  );

  ColumnOrderings<bool> get interrupted => $composableBuilder(
    column: $table.interrupted,
    builder: (column) => ColumnOrderings(column),
  );

  ColumnOrderings<int> get importedAt => $composableBuilder(
    column: $table.importedAt,
    builder: (column) => ColumnOrderings(column),
  );

  ColumnOrderings<double> get accuracySummary => $composableBuilder(
    column: $table.accuracySummary,
    builder: (column) => ColumnOrderings(column),
  );

  ColumnOrderings<int> get deletedAt => $composableBuilder(
    column: $table.deletedAt,
    builder: (column) => ColumnOrderings(column),
  );

  ColumnOrderings<String> get referenceUuid => $composableBuilder(
    column: $table.referenceUuid,
    builder: (column) => ColumnOrderings(column),
  );

  ColumnOrderings<String> get savedScoresJson => $composableBuilder(
    column: $table.savedScoresJson,
    builder: (column) => ColumnOrderings(column),
  );

  ColumnOrderings<bool> get approximateReplay => $composableBuilder(
    column: $table.approximateReplay,
    builder: (column) => ColumnOrderings(column),
  );

  ColumnOrderings<String> get rawFile => $composableBuilder(
    column: $table.rawFile,
    builder: (column) => ColumnOrderings(column),
  );

  $$SessionsTableOrderingComposer get followsId {
    final $$SessionsTableOrderingComposer composer = $composerBuilder(
      composer: this,
      getCurrentColumn: (t) => t.followsId,
      referencedTable: $db.sessions,
      getReferencedColumn: (t) => t.id,
      builder:
          (
            joinBuilder, {
            $addJoinBuilderToRootComposer,
            $removeJoinBuilderFromRootComposer,
          }) => $$SessionsTableOrderingComposer(
            $db: $db,
            $table: $db.sessions,
            $addJoinBuilderToRootComposer: $addJoinBuilderToRootComposer,
            joinBuilder: joinBuilder,
            $removeJoinBuilderFromRootComposer:
                $removeJoinBuilderFromRootComposer,
          ),
    );
    return composer;
  }
}

class $$SessionsTableAnnotationComposer
    extends Composer<_$AppDatabase, $SessionsTable> {
  $$SessionsTableAnnotationComposer({
    required super.$db,
    required super.$table,
    super.joinBuilder,
    super.$addJoinBuilderToRootComposer,
    super.$removeJoinBuilderFromRootComposer,
  });
  GeneratedColumn<String> get id =>
      $composableBuilder(column: $table.id, builder: (column) => column);

  GeneratedColumn<String> get ownerId =>
      $composableBuilder(column: $table.ownerId, builder: (column) => column);

  GeneratedColumn<String> get name =>
      $composableBuilder(column: $table.name, builder: (column) => column);

  GeneratedColumn<String> get notes =>
      $composableBuilder(column: $table.notes, builder: (column) => column);

  GeneratedColumn<int> get startedAt =>
      $composableBuilder(column: $table.startedAt, builder: (column) => column);

  GeneratedColumn<int> get durationMs => $composableBuilder(
    column: $table.durationMs,
    builder: (column) => column,
  );

  GeneratedColumn<String> get mode =>
      $composableBuilder(column: $table.mode, builder: (column) => column);

  GeneratedColumn<String> get timingSnapshotJson => $composableBuilder(
    column: $table.timingSnapshotJson,
    builder: (column) => column,
  );

  GeneratedColumn<String> get scoringSnapshotJson => $composableBuilder(
    column: $table.scoringSnapshotJson,
    builder: (column) => column,
  );

  GeneratedColumn<String> get calibrationJson => $composableBuilder(
    column: $table.calibrationJson,
    builder: (column) => column,
  );

  GeneratedColumn<String> get firmwareVersion => $composableBuilder(
    column: $table.firmwareVersion,
    builder: (column) => column,
  );

  GeneratedColumn<String> get topology =>
      $composableBuilder(column: $table.topology, builder: (column) => column);

  GeneratedColumn<int> get gapCount =>
      $composableBuilder(column: $table.gapCount, builder: (column) => column);

  GeneratedColumn<bool> get interrupted => $composableBuilder(
    column: $table.interrupted,
    builder: (column) => column,
  );

  GeneratedColumn<int> get importedAt => $composableBuilder(
    column: $table.importedAt,
    builder: (column) => column,
  );

  GeneratedColumn<double> get accuracySummary => $composableBuilder(
    column: $table.accuracySummary,
    builder: (column) => column,
  );

  GeneratedColumn<int> get deletedAt =>
      $composableBuilder(column: $table.deletedAt, builder: (column) => column);

  GeneratedColumn<String> get referenceUuid => $composableBuilder(
    column: $table.referenceUuid,
    builder: (column) => column,
  );

  GeneratedColumn<String> get savedScoresJson => $composableBuilder(
    column: $table.savedScoresJson,
    builder: (column) => column,
  );

  GeneratedColumn<bool> get approximateReplay => $composableBuilder(
    column: $table.approximateReplay,
    builder: (column) => column,
  );

  GeneratedColumn<String> get rawFile =>
      $composableBuilder(column: $table.rawFile, builder: (column) => column);

  $$SessionsTableAnnotationComposer get followsId {
    final $$SessionsTableAnnotationComposer composer = $composerBuilder(
      composer: this,
      getCurrentColumn: (t) => t.followsId,
      referencedTable: $db.sessions,
      getReferencedColumn: (t) => t.id,
      builder:
          (
            joinBuilder, {
            $addJoinBuilderToRootComposer,
            $removeJoinBuilderFromRootComposer,
          }) => $$SessionsTableAnnotationComposer(
            $db: $db,
            $table: $db.sessions,
            $addJoinBuilderToRootComposer: $addJoinBuilderToRootComposer,
            joinBuilder: joinBuilder,
            $removeJoinBuilderFromRootComposer:
                $removeJoinBuilderFromRootComposer,
          ),
    );
    return composer;
  }

  Expression<T> timingDraftsRefs<T extends Object>(
    Expression<T> Function($$TimingDraftsTableAnnotationComposer a) f,
  ) {
    final $$TimingDraftsTableAnnotationComposer composer = $composerBuilder(
      composer: this,
      getCurrentColumn: (t) => t.id,
      referencedTable: $db.timingDrafts,
      getReferencedColumn: (t) => t.sessionId,
      builder:
          (
            joinBuilder, {
            $addJoinBuilderToRootComposer,
            $removeJoinBuilderFromRootComposer,
          }) => $$TimingDraftsTableAnnotationComposer(
            $db: $db,
            $table: $db.timingDrafts,
            $addJoinBuilderToRootComposer: $addJoinBuilderToRootComposer,
            joinBuilder: joinBuilder,
            $removeJoinBuilderFromRootComposer:
                $removeJoinBuilderFromRootComposer,
          ),
    );
    return f(composer);
  }

  Expression<T> movementPresetsRefs<T extends Object>(
    Expression<T> Function($$MovementPresetsTableAnnotationComposer a) f,
  ) {
    final $$MovementPresetsTableAnnotationComposer composer = $composerBuilder(
      composer: this,
      getCurrentColumn: (t) => t.id,
      referencedTable: $db.movementPresets,
      getReferencedColumn: (t) => t.referenceSessionId,
      builder:
          (
            joinBuilder, {
            $addJoinBuilderToRootComposer,
            $removeJoinBuilderFromRootComposer,
          }) => $$MovementPresetsTableAnnotationComposer(
            $db: $db,
            $table: $db.movementPresets,
            $addJoinBuilderToRootComposer: $addJoinBuilderToRootComposer,
            joinBuilder: joinBuilder,
            $removeJoinBuilderFromRootComposer:
                $removeJoinBuilderFromRootComposer,
          ),
    );
    return f(composer);
  }
}

class $$SessionsTableTableManager
    extends
        RootTableManager<
          _$AppDatabase,
          $SessionsTable,
          Session,
          $$SessionsTableFilterComposer,
          $$SessionsTableOrderingComposer,
          $$SessionsTableAnnotationComposer,
          $$SessionsTableCreateCompanionBuilder,
          $$SessionsTableUpdateCompanionBuilder,
          (Session, $$SessionsTableReferences),
          Session,
          PrefetchHooks Function({
            bool followsId,
            bool timingDraftsRefs,
            bool movementPresetsRefs,
          })
        > {
  $$SessionsTableTableManager(_$AppDatabase db, $SessionsTable table)
    : super(
        TableManagerState(
          db: db,
          table: table,
          createFilteringComposer: () =>
              $$SessionsTableFilterComposer($db: db, $table: table),
          createOrderingComposer: () =>
              $$SessionsTableOrderingComposer($db: db, $table: table),
          createComputedFieldComposer: () =>
              $$SessionsTableAnnotationComposer($db: db, $table: table),
          updateCompanionCallback:
              ({
                Value<String> id = const Value.absent(),
                Value<String?> ownerId = const Value.absent(),
                Value<String> name = const Value.absent(),
                Value<String> notes = const Value.absent(),
                Value<int> startedAt = const Value.absent(),
                Value<int> durationMs = const Value.absent(),
                Value<String> mode = const Value.absent(),
                Value<String?> followsId = const Value.absent(),
                Value<String?> timingSnapshotJson = const Value.absent(),
                Value<String?> scoringSnapshotJson = const Value.absent(),
                Value<String> calibrationJson = const Value.absent(),
                Value<String> firmwareVersion = const Value.absent(),
                Value<String> topology = const Value.absent(),
                Value<int> gapCount = const Value.absent(),
                Value<bool> interrupted = const Value.absent(),
                Value<int?> importedAt = const Value.absent(),
                Value<double?> accuracySummary = const Value.absent(),
                Value<int?> deletedAt = const Value.absent(),
                Value<String?> referenceUuid = const Value.absent(),
                Value<String?> savedScoresJson = const Value.absent(),
                Value<bool> approximateReplay = const Value.absent(),
                Value<String> rawFile = const Value.absent(),
                Value<int> rowid = const Value.absent(),
              }) => SessionsCompanion(
                id: id,
                ownerId: ownerId,
                name: name,
                notes: notes,
                startedAt: startedAt,
                durationMs: durationMs,
                mode: mode,
                followsId: followsId,
                timingSnapshotJson: timingSnapshotJson,
                scoringSnapshotJson: scoringSnapshotJson,
                calibrationJson: calibrationJson,
                firmwareVersion: firmwareVersion,
                topology: topology,
                gapCount: gapCount,
                interrupted: interrupted,
                importedAt: importedAt,
                accuracySummary: accuracySummary,
                deletedAt: deletedAt,
                referenceUuid: referenceUuid,
                savedScoresJson: savedScoresJson,
                approximateReplay: approximateReplay,
                rawFile: rawFile,
                rowid: rowid,
              ),
          createCompanionCallback:
              ({
                required String id,
                Value<String?> ownerId = const Value.absent(),
                Value<String> name = const Value.absent(),
                Value<String> notes = const Value.absent(),
                required int startedAt,
                Value<int> durationMs = const Value.absent(),
                Value<String> mode = const Value.absent(),
                Value<String?> followsId = const Value.absent(),
                Value<String?> timingSnapshotJson = const Value.absent(),
                Value<String?> scoringSnapshotJson = const Value.absent(),
                Value<String> calibrationJson = const Value.absent(),
                Value<String> firmwareVersion = const Value.absent(),
                Value<String> topology = const Value.absent(),
                Value<int> gapCount = const Value.absent(),
                Value<bool> interrupted = const Value.absent(),
                Value<int?> importedAt = const Value.absent(),
                Value<double?> accuracySummary = const Value.absent(),
                Value<int?> deletedAt = const Value.absent(),
                Value<String?> referenceUuid = const Value.absent(),
                Value<String?> savedScoresJson = const Value.absent(),
                Value<bool> approximateReplay = const Value.absent(),
                Value<String> rawFile = const Value.absent(),
                Value<int> rowid = const Value.absent(),
              }) => SessionsCompanion.insert(
                id: id,
                ownerId: ownerId,
                name: name,
                notes: notes,
                startedAt: startedAt,
                durationMs: durationMs,
                mode: mode,
                followsId: followsId,
                timingSnapshotJson: timingSnapshotJson,
                scoringSnapshotJson: scoringSnapshotJson,
                calibrationJson: calibrationJson,
                firmwareVersion: firmwareVersion,
                topology: topology,
                gapCount: gapCount,
                interrupted: interrupted,
                importedAt: importedAt,
                accuracySummary: accuracySummary,
                deletedAt: deletedAt,
                referenceUuid: referenceUuid,
                savedScoresJson: savedScoresJson,
                approximateReplay: approximateReplay,
                rawFile: rawFile,
                rowid: rowid,
              ),
          withReferenceMapper: (p0) => p0
              .map(
                (e) => (
                  e.readTable<$SessionsTable, Session>(table),
                  $$SessionsTableReferences(db, table, e),
                ),
              )
              .toList(),
          prefetchHooksCallback:
              ({
                followsId = false,
                timingDraftsRefs = false,
                movementPresetsRefs = false,
              }) {
                return PrefetchHooks(
                  db: db,
                  explicitlyWatchedTables: [
                    if (timingDraftsRefs) db.timingDrafts,
                    if (movementPresetsRefs) db.movementPresets,
                  ],
                  addJoins:
                      <
                        T extends TableManagerState<
                          dynamic,
                          dynamic,
                          dynamic,
                          dynamic,
                          dynamic,
                          dynamic,
                          dynamic,
                          dynamic,
                          dynamic,
                          dynamic,
                          dynamic
                        >
                      >(state) {
                        if (followsId) {
                          state = state.withJoin(
                            currentTable: table,
                            currentColumn: table.followsId,
                            referencedTable: $$SessionsTableReferences
                                ._followsIdTable(db),
                            referencedColumn: $$SessionsTableReferences
                                ._followsIdTable(db)
                                .id,
                          ) as T;
                        }

                        return state;
                      },
                  getPrefetchedDataCallback: (items) async {
                    return [
                      if (timingDraftsRefs)
                        await $_getPrefetchedDataByColumns<
                          Session,
                          $SessionsTable,
                          TimingDraft,
                          $TimingDraftsTable
                        >(
                          currentTable: table,
                          referencedTable: $$SessionsTableReferences
                              ._timingDraftsRefsTable(db),
                          managerFromTypedResult: (p0) =>
                              $$SessionsTableReferences(
                                db,
                                table,
                                p0,
                              ).timingDraftsRefs,
                          currentColumn: 'id',
                          referencedColumn: 'session_id',
                          typedResults: items,
                        ),
                      if (movementPresetsRefs)
                        await $_getPrefetchedDataByColumns<
                          Session,
                          $SessionsTable,
                          MovementPreset,
                          $MovementPresetsTable
                        >(
                          currentTable: table,
                          referencedTable: $$SessionsTableReferences
                              ._movementPresetsRefsTable(db),
                          managerFromTypedResult: (p0) =>
                              $$SessionsTableReferences(
                                db,
                                table,
                                p0,
                              ).movementPresetsRefs,
                          currentColumn: 'id',
                          referencedColumn: 'reference_session_id',
                          typedResults: items,
                        ),
                    ];
                  },
                );
              },
        ),
      );
}

typedef $$SessionsTableProcessedTableManager =
    ProcessedTableManager<
      _$AppDatabase,
      $SessionsTable,
      Session,
      $$SessionsTableFilterComposer,
      $$SessionsTableOrderingComposer,
      $$SessionsTableAnnotationComposer,
      $$SessionsTableCreateCompanionBuilder,
      $$SessionsTableUpdateCompanionBuilder,
      (Session, $$SessionsTableReferences),
      Session,
      PrefetchHooks Function({
        bool followsId,
        bool timingDraftsRefs,
        bool movementPresetsRefs,
      })
    >;
typedef $$TimingDraftsTableCreateCompanionBuilder =
    TimingDraftsCompanion Function({
      required String sessionId,
      required String json,
      required int updatedAt,
      Value<int> rowid,
    });
typedef $$TimingDraftsTableUpdateCompanionBuilder =
    TimingDraftsCompanion Function({
      Value<String> sessionId,
      Value<String> json,
      Value<int> updatedAt,
      Value<int> rowid,
    });

final class $$TimingDraftsTableReferences
    extends BaseReferences<_$AppDatabase, $TimingDraftsTable, TimingDraft> {
  $$TimingDraftsTableReferences(super.$_db, super.$_table, super.$_typedResult);

  static $SessionsTable _sessionIdTable(_$AppDatabase db) =>
      db.sessions.createAlias('timing_drafts__session_id__sessions__id');

  $$SessionsTableProcessedTableManager get sessionId {
    final $_column = $_itemColumn<String>('session_id')!;

    final manager = $$SessionsTableTableManager(
      $_db,
      $_db.sessions,
    ).filter((f) => f.id.sqlEquals($_column));
    final item = $_typedResult.readTableOrNull(_sessionIdTable($_db));
    if (item == null) return manager;
    return ProcessedTableManager(
      manager.$state.copyWith(prefetchedData: [item]),
    );
  }
}

class $$TimingDraftsTableFilterComposer
    extends Composer<_$AppDatabase, $TimingDraftsTable> {
  $$TimingDraftsTableFilterComposer({
    required super.$db,
    required super.$table,
    super.joinBuilder,
    super.$addJoinBuilderToRootComposer,
    super.$removeJoinBuilderFromRootComposer,
  });
  ColumnFilters<String> get json => $composableBuilder(
    column: $table.json,
    builder: (column) => ColumnFilters(column),
  );

  ColumnFilters<int> get updatedAt => $composableBuilder(
    column: $table.updatedAt,
    builder: (column) => ColumnFilters(column),
  );

  $$SessionsTableFilterComposer get sessionId {
    final $$SessionsTableFilterComposer composer = $composerBuilder(
      composer: this,
      getCurrentColumn: (t) => t.sessionId,
      referencedTable: $db.sessions,
      getReferencedColumn: (t) => t.id,
      builder:
          (
            joinBuilder, {
            $addJoinBuilderToRootComposer,
            $removeJoinBuilderFromRootComposer,
          }) => $$SessionsTableFilterComposer(
            $db: $db,
            $table: $db.sessions,
            $addJoinBuilderToRootComposer: $addJoinBuilderToRootComposer,
            joinBuilder: joinBuilder,
            $removeJoinBuilderFromRootComposer:
                $removeJoinBuilderFromRootComposer,
          ),
    );
    return composer;
  }
}

class $$TimingDraftsTableOrderingComposer
    extends Composer<_$AppDatabase, $TimingDraftsTable> {
  $$TimingDraftsTableOrderingComposer({
    required super.$db,
    required super.$table,
    super.joinBuilder,
    super.$addJoinBuilderToRootComposer,
    super.$removeJoinBuilderFromRootComposer,
  });
  ColumnOrderings<String> get json => $composableBuilder(
    column: $table.json,
    builder: (column) => ColumnOrderings(column),
  );

  ColumnOrderings<int> get updatedAt => $composableBuilder(
    column: $table.updatedAt,
    builder: (column) => ColumnOrderings(column),
  );

  $$SessionsTableOrderingComposer get sessionId {
    final $$SessionsTableOrderingComposer composer = $composerBuilder(
      composer: this,
      getCurrentColumn: (t) => t.sessionId,
      referencedTable: $db.sessions,
      getReferencedColumn: (t) => t.id,
      builder:
          (
            joinBuilder, {
            $addJoinBuilderToRootComposer,
            $removeJoinBuilderFromRootComposer,
          }) => $$SessionsTableOrderingComposer(
            $db: $db,
            $table: $db.sessions,
            $addJoinBuilderToRootComposer: $addJoinBuilderToRootComposer,
            joinBuilder: joinBuilder,
            $removeJoinBuilderFromRootComposer:
                $removeJoinBuilderFromRootComposer,
          ),
    );
    return composer;
  }
}

class $$TimingDraftsTableAnnotationComposer
    extends Composer<_$AppDatabase, $TimingDraftsTable> {
  $$TimingDraftsTableAnnotationComposer({
    required super.$db,
    required super.$table,
    super.joinBuilder,
    super.$addJoinBuilderToRootComposer,
    super.$removeJoinBuilderFromRootComposer,
  });
  GeneratedColumn<String> get json =>
      $composableBuilder(column: $table.json, builder: (column) => column);

  GeneratedColumn<int> get updatedAt =>
      $composableBuilder(column: $table.updatedAt, builder: (column) => column);

  $$SessionsTableAnnotationComposer get sessionId {
    final $$SessionsTableAnnotationComposer composer = $composerBuilder(
      composer: this,
      getCurrentColumn: (t) => t.sessionId,
      referencedTable: $db.sessions,
      getReferencedColumn: (t) => t.id,
      builder:
          (
            joinBuilder, {
            $addJoinBuilderToRootComposer,
            $removeJoinBuilderFromRootComposer,
          }) => $$SessionsTableAnnotationComposer(
            $db: $db,
            $table: $db.sessions,
            $addJoinBuilderToRootComposer: $addJoinBuilderToRootComposer,
            joinBuilder: joinBuilder,
            $removeJoinBuilderFromRootComposer:
                $removeJoinBuilderFromRootComposer,
          ),
    );
    return composer;
  }
}

class $$TimingDraftsTableTableManager
    extends
        RootTableManager<
          _$AppDatabase,
          $TimingDraftsTable,
          TimingDraft,
          $$TimingDraftsTableFilterComposer,
          $$TimingDraftsTableOrderingComposer,
          $$TimingDraftsTableAnnotationComposer,
          $$TimingDraftsTableCreateCompanionBuilder,
          $$TimingDraftsTableUpdateCompanionBuilder,
          (TimingDraft, $$TimingDraftsTableReferences),
          TimingDraft,
          PrefetchHooks Function({bool sessionId})
        > {
  $$TimingDraftsTableTableManager(_$AppDatabase db, $TimingDraftsTable table)
    : super(
        TableManagerState(
          db: db,
          table: table,
          createFilteringComposer: () =>
              $$TimingDraftsTableFilterComposer($db: db, $table: table),
          createOrderingComposer: () =>
              $$TimingDraftsTableOrderingComposer($db: db, $table: table),
          createComputedFieldComposer: () =>
              $$TimingDraftsTableAnnotationComposer($db: db, $table: table),
          updateCompanionCallback:
              ({
                Value<String> sessionId = const Value.absent(),
                Value<String> json = const Value.absent(),
                Value<int> updatedAt = const Value.absent(),
                Value<int> rowid = const Value.absent(),
              }) => TimingDraftsCompanion(
                sessionId: sessionId,
                json: json,
                updatedAt: updatedAt,
                rowid: rowid,
              ),
          createCompanionCallback:
              ({
                required String sessionId,
                required String json,
                required int updatedAt,
                Value<int> rowid = const Value.absent(),
              }) => TimingDraftsCompanion.insert(
                sessionId: sessionId,
                json: json,
                updatedAt: updatedAt,
                rowid: rowid,
              ),
          withReferenceMapper: (p0) => p0
              .map(
                (e) => (
                  e.readTable<$TimingDraftsTable, TimingDraft>(table),
                  $$TimingDraftsTableReferences(db, table, e),
                ),
              )
              .toList(),
          prefetchHooksCallback: ({sessionId = false}) {
            return PrefetchHooks(
              db: db,
              explicitlyWatchedTables: [],
              addJoins:
                  <
                    T extends TableManagerState<
                      dynamic,
                      dynamic,
                      dynamic,
                      dynamic,
                      dynamic,
                      dynamic,
                      dynamic,
                      dynamic,
                      dynamic,
                      dynamic,
                      dynamic
                    >
                  >(state) {
                    if (sessionId) {
                      state = state.withJoin(
                        currentTable: table,
                        currentColumn: table.sessionId,
                        referencedTable: $$TimingDraftsTableReferences
                            ._sessionIdTable(db),
                        referencedColumn: $$TimingDraftsTableReferences
                            ._sessionIdTable(db)
                            .id,
                      ) as T;
                    }

                    return state;
                  },
              getPrefetchedDataCallback: (items) async {
                return [];
              },
            );
          },
        ),
      );
}

typedef $$TimingDraftsTableProcessedTableManager =
    ProcessedTableManager<
      _$AppDatabase,
      $TimingDraftsTable,
      TimingDraft,
      $$TimingDraftsTableFilterComposer,
      $$TimingDraftsTableOrderingComposer,
      $$TimingDraftsTableAnnotationComposer,
      $$TimingDraftsTableCreateCompanionBuilder,
      $$TimingDraftsTableUpdateCompanionBuilder,
      (TimingDraft, $$TimingDraftsTableReferences),
      TimingDraft,
      PrefetchHooks Function({bool sessionId})
    >;
typedef $$MovementPresetsTableCreateCompanionBuilder =
    MovementPresetsCompanion Function({
      required String id,
      required String referenceSessionId,
      required String name,
      required String json,
      Value<int> schemaV,
      required int updatedAt,
      Value<int> rowid,
    });
typedef $$MovementPresetsTableUpdateCompanionBuilder =
    MovementPresetsCompanion Function({
      Value<String> id,
      Value<String> referenceSessionId,
      Value<String> name,
      Value<String> json,
      Value<int> schemaV,
      Value<int> updatedAt,
      Value<int> rowid,
    });

final class $$MovementPresetsTableReferences
    extends
        BaseReferences<_$AppDatabase, $MovementPresetsTable, MovementPreset> {
  $$MovementPresetsTableReferences(
    super.$_db,
    super.$_table,
    super.$_typedResult,
  );

  static $SessionsTable _referenceSessionIdTable(_$AppDatabase db) => db
      .sessions
      .createAlias('movement_presets__reference_session_id__sessions__id');

  $$SessionsTableProcessedTableManager get referenceSessionId {
    final $_column = $_itemColumn<String>('reference_session_id')!;

    final manager = $$SessionsTableTableManager(
      $_db,
      $_db.sessions,
    ).filter((f) => f.id.sqlEquals($_column));
    final item = $_typedResult.readTableOrNull(_referenceSessionIdTable($_db));
    if (item == null) return manager;
    return ProcessedTableManager(
      manager.$state.copyWith(prefetchedData: [item]),
    );
  }
}

class $$MovementPresetsTableFilterComposer
    extends Composer<_$AppDatabase, $MovementPresetsTable> {
  $$MovementPresetsTableFilterComposer({
    required super.$db,
    required super.$table,
    super.joinBuilder,
    super.$addJoinBuilderToRootComposer,
    super.$removeJoinBuilderFromRootComposer,
  });
  ColumnFilters<String> get id => $composableBuilder(
    column: $table.id,
    builder: (column) => ColumnFilters(column),
  );

  ColumnFilters<String> get name => $composableBuilder(
    column: $table.name,
    builder: (column) => ColumnFilters(column),
  );

  ColumnFilters<String> get json => $composableBuilder(
    column: $table.json,
    builder: (column) => ColumnFilters(column),
  );

  ColumnFilters<int> get schemaV => $composableBuilder(
    column: $table.schemaV,
    builder: (column) => ColumnFilters(column),
  );

  ColumnFilters<int> get updatedAt => $composableBuilder(
    column: $table.updatedAt,
    builder: (column) => ColumnFilters(column),
  );

  $$SessionsTableFilterComposer get referenceSessionId {
    final $$SessionsTableFilterComposer composer = $composerBuilder(
      composer: this,
      getCurrentColumn: (t) => t.referenceSessionId,
      referencedTable: $db.sessions,
      getReferencedColumn: (t) => t.id,
      builder:
          (
            joinBuilder, {
            $addJoinBuilderToRootComposer,
            $removeJoinBuilderFromRootComposer,
          }) => $$SessionsTableFilterComposer(
            $db: $db,
            $table: $db.sessions,
            $addJoinBuilderToRootComposer: $addJoinBuilderToRootComposer,
            joinBuilder: joinBuilder,
            $removeJoinBuilderFromRootComposer:
                $removeJoinBuilderFromRootComposer,
          ),
    );
    return composer;
  }
}

class $$MovementPresetsTableOrderingComposer
    extends Composer<_$AppDatabase, $MovementPresetsTable> {
  $$MovementPresetsTableOrderingComposer({
    required super.$db,
    required super.$table,
    super.joinBuilder,
    super.$addJoinBuilderToRootComposer,
    super.$removeJoinBuilderFromRootComposer,
  });
  ColumnOrderings<String> get id => $composableBuilder(
    column: $table.id,
    builder: (column) => ColumnOrderings(column),
  );

  ColumnOrderings<String> get name => $composableBuilder(
    column: $table.name,
    builder: (column) => ColumnOrderings(column),
  );

  ColumnOrderings<String> get json => $composableBuilder(
    column: $table.json,
    builder: (column) => ColumnOrderings(column),
  );

  ColumnOrderings<int> get schemaV => $composableBuilder(
    column: $table.schemaV,
    builder: (column) => ColumnOrderings(column),
  );

  ColumnOrderings<int> get updatedAt => $composableBuilder(
    column: $table.updatedAt,
    builder: (column) => ColumnOrderings(column),
  );

  $$SessionsTableOrderingComposer get referenceSessionId {
    final $$SessionsTableOrderingComposer composer = $composerBuilder(
      composer: this,
      getCurrentColumn: (t) => t.referenceSessionId,
      referencedTable: $db.sessions,
      getReferencedColumn: (t) => t.id,
      builder:
          (
            joinBuilder, {
            $addJoinBuilderToRootComposer,
            $removeJoinBuilderFromRootComposer,
          }) => $$SessionsTableOrderingComposer(
            $db: $db,
            $table: $db.sessions,
            $addJoinBuilderToRootComposer: $addJoinBuilderToRootComposer,
            joinBuilder: joinBuilder,
            $removeJoinBuilderFromRootComposer:
                $removeJoinBuilderFromRootComposer,
          ),
    );
    return composer;
  }
}

class $$MovementPresetsTableAnnotationComposer
    extends Composer<_$AppDatabase, $MovementPresetsTable> {
  $$MovementPresetsTableAnnotationComposer({
    required super.$db,
    required super.$table,
    super.joinBuilder,
    super.$addJoinBuilderToRootComposer,
    super.$removeJoinBuilderFromRootComposer,
  });
  GeneratedColumn<String> get id =>
      $composableBuilder(column: $table.id, builder: (column) => column);

  GeneratedColumn<String> get name =>
      $composableBuilder(column: $table.name, builder: (column) => column);

  GeneratedColumn<String> get json =>
      $composableBuilder(column: $table.json, builder: (column) => column);

  GeneratedColumn<int> get schemaV =>
      $composableBuilder(column: $table.schemaV, builder: (column) => column);

  GeneratedColumn<int> get updatedAt =>
      $composableBuilder(column: $table.updatedAt, builder: (column) => column);

  $$SessionsTableAnnotationComposer get referenceSessionId {
    final $$SessionsTableAnnotationComposer composer = $composerBuilder(
      composer: this,
      getCurrentColumn: (t) => t.referenceSessionId,
      referencedTable: $db.sessions,
      getReferencedColumn: (t) => t.id,
      builder:
          (
            joinBuilder, {
            $addJoinBuilderToRootComposer,
            $removeJoinBuilderFromRootComposer,
          }) => $$SessionsTableAnnotationComposer(
            $db: $db,
            $table: $db.sessions,
            $addJoinBuilderToRootComposer: $addJoinBuilderToRootComposer,
            joinBuilder: joinBuilder,
            $removeJoinBuilderFromRootComposer:
                $removeJoinBuilderFromRootComposer,
          ),
    );
    return composer;
  }
}

class $$MovementPresetsTableTableManager
    extends
        RootTableManager<
          _$AppDatabase,
          $MovementPresetsTable,
          MovementPreset,
          $$MovementPresetsTableFilterComposer,
          $$MovementPresetsTableOrderingComposer,
          $$MovementPresetsTableAnnotationComposer,
          $$MovementPresetsTableCreateCompanionBuilder,
          $$MovementPresetsTableUpdateCompanionBuilder,
          (MovementPreset, $$MovementPresetsTableReferences),
          MovementPreset,
          PrefetchHooks Function({bool referenceSessionId})
        > {
  $$MovementPresetsTableTableManager(
    _$AppDatabase db,
    $MovementPresetsTable table,
  ) : super(
        TableManagerState(
          db: db,
          table: table,
          createFilteringComposer: () =>
              $$MovementPresetsTableFilterComposer($db: db, $table: table),
          createOrderingComposer: () =>
              $$MovementPresetsTableOrderingComposer($db: db, $table: table),
          createComputedFieldComposer: () =>
              $$MovementPresetsTableAnnotationComposer($db: db, $table: table),
          updateCompanionCallback:
              ({
                Value<String> id = const Value.absent(),
                Value<String> referenceSessionId = const Value.absent(),
                Value<String> name = const Value.absent(),
                Value<String> json = const Value.absent(),
                Value<int> schemaV = const Value.absent(),
                Value<int> updatedAt = const Value.absent(),
                Value<int> rowid = const Value.absent(),
              }) => MovementPresetsCompanion(
                id: id,
                referenceSessionId: referenceSessionId,
                name: name,
                json: json,
                schemaV: schemaV,
                updatedAt: updatedAt,
                rowid: rowid,
              ),
          createCompanionCallback:
              ({
                required String id,
                required String referenceSessionId,
                required String name,
                required String json,
                Value<int> schemaV = const Value.absent(),
                required int updatedAt,
                Value<int> rowid = const Value.absent(),
              }) => MovementPresetsCompanion.insert(
                id: id,
                referenceSessionId: referenceSessionId,
                name: name,
                json: json,
                schemaV: schemaV,
                updatedAt: updatedAt,
                rowid: rowid,
              ),
          withReferenceMapper: (p0) => p0
              .map(
                (e) => (
                  e.readTable<$MovementPresetsTable, MovementPreset>(table),
                  $$MovementPresetsTableReferences(db, table, e),
                ),
              )
              .toList(),
          prefetchHooksCallback: ({referenceSessionId = false}) {
            return PrefetchHooks(
              db: db,
              explicitlyWatchedTables: [],
              addJoins:
                  <
                    T extends TableManagerState<
                      dynamic,
                      dynamic,
                      dynamic,
                      dynamic,
                      dynamic,
                      dynamic,
                      dynamic,
                      dynamic,
                      dynamic,
                      dynamic,
                      dynamic
                    >
                  >(state) {
                    if (referenceSessionId) {
                      state = state.withJoin(
                        currentTable: table,
                        currentColumn: table.referenceSessionId,
                        referencedTable: $$MovementPresetsTableReferences
                            ._referenceSessionIdTable(db),
                        referencedColumn: $$MovementPresetsTableReferences
                            ._referenceSessionIdTable(db)
                            .id,
                      ) as T;
                    }

                    return state;
                  },
              getPrefetchedDataCallback: (items) async {
                return [];
              },
            );
          },
        ),
      );
}

typedef $$MovementPresetsTableProcessedTableManager =
    ProcessedTableManager<
      _$AppDatabase,
      $MovementPresetsTable,
      MovementPreset,
      $$MovementPresetsTableFilterComposer,
      $$MovementPresetsTableOrderingComposer,
      $$MovementPresetsTableAnnotationComposer,
      $$MovementPresetsTableCreateCompanionBuilder,
      $$MovementPresetsTableUpdateCompanionBuilder,
      (MovementPreset, $$MovementPresetsTableReferences),
      MovementPreset,
      PrefetchHooks Function({bool referenceSessionId})
    >;
typedef $$ChartPresetsTableCreateCompanionBuilder =
    ChartPresetsCompanion Function({
      required String id,
      required String name,
      required String json,
      Value<int> schemaV,
      required int updatedAt,
      Value<int> rowid,
    });
typedef $$ChartPresetsTableUpdateCompanionBuilder =
    ChartPresetsCompanion Function({
      Value<String> id,
      Value<String> name,
      Value<String> json,
      Value<int> schemaV,
      Value<int> updatedAt,
      Value<int> rowid,
    });

class $$ChartPresetsTableFilterComposer
    extends Composer<_$AppDatabase, $ChartPresetsTable> {
  $$ChartPresetsTableFilterComposer({
    required super.$db,
    required super.$table,
    super.joinBuilder,
    super.$addJoinBuilderToRootComposer,
    super.$removeJoinBuilderFromRootComposer,
  });
  ColumnFilters<String> get id => $composableBuilder(
    column: $table.id,
    builder: (column) => ColumnFilters(column),
  );

  ColumnFilters<String> get name => $composableBuilder(
    column: $table.name,
    builder: (column) => ColumnFilters(column),
  );

  ColumnFilters<String> get json => $composableBuilder(
    column: $table.json,
    builder: (column) => ColumnFilters(column),
  );

  ColumnFilters<int> get schemaV => $composableBuilder(
    column: $table.schemaV,
    builder: (column) => ColumnFilters(column),
  );

  ColumnFilters<int> get updatedAt => $composableBuilder(
    column: $table.updatedAt,
    builder: (column) => ColumnFilters(column),
  );
}

class $$ChartPresetsTableOrderingComposer
    extends Composer<_$AppDatabase, $ChartPresetsTable> {
  $$ChartPresetsTableOrderingComposer({
    required super.$db,
    required super.$table,
    super.joinBuilder,
    super.$addJoinBuilderToRootComposer,
    super.$removeJoinBuilderFromRootComposer,
  });
  ColumnOrderings<String> get id => $composableBuilder(
    column: $table.id,
    builder: (column) => ColumnOrderings(column),
  );

  ColumnOrderings<String> get name => $composableBuilder(
    column: $table.name,
    builder: (column) => ColumnOrderings(column),
  );

  ColumnOrderings<String> get json => $composableBuilder(
    column: $table.json,
    builder: (column) => ColumnOrderings(column),
  );

  ColumnOrderings<int> get schemaV => $composableBuilder(
    column: $table.schemaV,
    builder: (column) => ColumnOrderings(column),
  );

  ColumnOrderings<int> get updatedAt => $composableBuilder(
    column: $table.updatedAt,
    builder: (column) => ColumnOrderings(column),
  );
}

class $$ChartPresetsTableAnnotationComposer
    extends Composer<_$AppDatabase, $ChartPresetsTable> {
  $$ChartPresetsTableAnnotationComposer({
    required super.$db,
    required super.$table,
    super.joinBuilder,
    super.$addJoinBuilderToRootComposer,
    super.$removeJoinBuilderFromRootComposer,
  });
  GeneratedColumn<String> get id =>
      $composableBuilder(column: $table.id, builder: (column) => column);

  GeneratedColumn<String> get name =>
      $composableBuilder(column: $table.name, builder: (column) => column);

  GeneratedColumn<String> get json =>
      $composableBuilder(column: $table.json, builder: (column) => column);

  GeneratedColumn<int> get schemaV =>
      $composableBuilder(column: $table.schemaV, builder: (column) => column);

  GeneratedColumn<int> get updatedAt =>
      $composableBuilder(column: $table.updatedAt, builder: (column) => column);
}

class $$ChartPresetsTableTableManager
    extends
        RootTableManager<
          _$AppDatabase,
          $ChartPresetsTable,
          ChartPreset,
          $$ChartPresetsTableFilterComposer,
          $$ChartPresetsTableOrderingComposer,
          $$ChartPresetsTableAnnotationComposer,
          $$ChartPresetsTableCreateCompanionBuilder,
          $$ChartPresetsTableUpdateCompanionBuilder,
          (
            ChartPreset,
            BaseReferences<_$AppDatabase, $ChartPresetsTable, ChartPreset>,
          ),
          ChartPreset,
          PrefetchHooks Function()
        > {
  $$ChartPresetsTableTableManager(_$AppDatabase db, $ChartPresetsTable table)
    : super(
        TableManagerState(
          db: db,
          table: table,
          createFilteringComposer: () =>
              $$ChartPresetsTableFilterComposer($db: db, $table: table),
          createOrderingComposer: () =>
              $$ChartPresetsTableOrderingComposer($db: db, $table: table),
          createComputedFieldComposer: () =>
              $$ChartPresetsTableAnnotationComposer($db: db, $table: table),
          updateCompanionCallback:
              ({
                Value<String> id = const Value.absent(),
                Value<String> name = const Value.absent(),
                Value<String> json = const Value.absent(),
                Value<int> schemaV = const Value.absent(),
                Value<int> updatedAt = const Value.absent(),
                Value<int> rowid = const Value.absent(),
              }) => ChartPresetsCompanion(
                id: id,
                name: name,
                json: json,
                schemaV: schemaV,
                updatedAt: updatedAt,
                rowid: rowid,
              ),
          createCompanionCallback:
              ({
                required String id,
                required String name,
                required String json,
                Value<int> schemaV = const Value.absent(),
                required int updatedAt,
                Value<int> rowid = const Value.absent(),
              }) => ChartPresetsCompanion.insert(
                id: id,
                name: name,
                json: json,
                schemaV: schemaV,
                updatedAt: updatedAt,
                rowid: rowid,
              ),
          withReferenceMapper: (p0) => p0
              .map(
                (e) => (
                  e.readTable<$ChartPresetsTable, ChartPreset>(table),
                  BaseReferences<
                    _$AppDatabase,
                    $ChartPresetsTable,
                    ChartPreset
                  >(db, table, e),
                ),
              )
              .toList(),
          prefetchHooksCallback: null,
        ),
      );
}

typedef $$ChartPresetsTableProcessedTableManager =
    ProcessedTableManager<
      _$AppDatabase,
      $ChartPresetsTable,
      ChartPreset,
      $$ChartPresetsTableFilterComposer,
      $$ChartPresetsTableOrderingComposer,
      $$ChartPresetsTableAnnotationComposer,
      $$ChartPresetsTableCreateCompanionBuilder,
      $$ChartPresetsTableUpdateCompanionBuilder,
      (
        ChartPreset,
        BaseReferences<_$AppDatabase, $ChartPresetsTable, ChartPreset>,
      ),
      ChartPreset,
      PrefetchHooks Function()
    >;
typedef $$DrillPresetsTableCreateCompanionBuilder =
    DrillPresetsCompanion Function({
      required String id,
      required String name,
      required double elevationDeg,
      required double azimuthDeg,
      Value<double?> rollDeg,
      Value<int> marginPct,
      Value<bool> isStarter,
      Value<int> rowid,
    });
typedef $$DrillPresetsTableUpdateCompanionBuilder =
    DrillPresetsCompanion Function({
      Value<String> id,
      Value<String> name,
      Value<double> elevationDeg,
      Value<double> azimuthDeg,
      Value<double?> rollDeg,
      Value<int> marginPct,
      Value<bool> isStarter,
      Value<int> rowid,
    });

class $$DrillPresetsTableFilterComposer
    extends Composer<_$AppDatabase, $DrillPresetsTable> {
  $$DrillPresetsTableFilterComposer({
    required super.$db,
    required super.$table,
    super.joinBuilder,
    super.$addJoinBuilderToRootComposer,
    super.$removeJoinBuilderFromRootComposer,
  });
  ColumnFilters<String> get id => $composableBuilder(
    column: $table.id,
    builder: (column) => ColumnFilters(column),
  );

  ColumnFilters<String> get name => $composableBuilder(
    column: $table.name,
    builder: (column) => ColumnFilters(column),
  );

  ColumnFilters<double> get elevationDeg => $composableBuilder(
    column: $table.elevationDeg,
    builder: (column) => ColumnFilters(column),
  );

  ColumnFilters<double> get azimuthDeg => $composableBuilder(
    column: $table.azimuthDeg,
    builder: (column) => ColumnFilters(column),
  );

  ColumnFilters<double> get rollDeg => $composableBuilder(
    column: $table.rollDeg,
    builder: (column) => ColumnFilters(column),
  );

  ColumnFilters<int> get marginPct => $composableBuilder(
    column: $table.marginPct,
    builder: (column) => ColumnFilters(column),
  );

  ColumnFilters<bool> get isStarter => $composableBuilder(
    column: $table.isStarter,
    builder: (column) => ColumnFilters(column),
  );
}

class $$DrillPresetsTableOrderingComposer
    extends Composer<_$AppDatabase, $DrillPresetsTable> {
  $$DrillPresetsTableOrderingComposer({
    required super.$db,
    required super.$table,
    super.joinBuilder,
    super.$addJoinBuilderToRootComposer,
    super.$removeJoinBuilderFromRootComposer,
  });
  ColumnOrderings<String> get id => $composableBuilder(
    column: $table.id,
    builder: (column) => ColumnOrderings(column),
  );

  ColumnOrderings<String> get name => $composableBuilder(
    column: $table.name,
    builder: (column) => ColumnOrderings(column),
  );

  ColumnOrderings<double> get elevationDeg => $composableBuilder(
    column: $table.elevationDeg,
    builder: (column) => ColumnOrderings(column),
  );

  ColumnOrderings<double> get azimuthDeg => $composableBuilder(
    column: $table.azimuthDeg,
    builder: (column) => ColumnOrderings(column),
  );

  ColumnOrderings<double> get rollDeg => $composableBuilder(
    column: $table.rollDeg,
    builder: (column) => ColumnOrderings(column),
  );

  ColumnOrderings<int> get marginPct => $composableBuilder(
    column: $table.marginPct,
    builder: (column) => ColumnOrderings(column),
  );

  ColumnOrderings<bool> get isStarter => $composableBuilder(
    column: $table.isStarter,
    builder: (column) => ColumnOrderings(column),
  );
}

class $$DrillPresetsTableAnnotationComposer
    extends Composer<_$AppDatabase, $DrillPresetsTable> {
  $$DrillPresetsTableAnnotationComposer({
    required super.$db,
    required super.$table,
    super.joinBuilder,
    super.$addJoinBuilderToRootComposer,
    super.$removeJoinBuilderFromRootComposer,
  });
  GeneratedColumn<String> get id =>
      $composableBuilder(column: $table.id, builder: (column) => column);

  GeneratedColumn<String> get name =>
      $composableBuilder(column: $table.name, builder: (column) => column);

  GeneratedColumn<double> get elevationDeg => $composableBuilder(
    column: $table.elevationDeg,
    builder: (column) => column,
  );

  GeneratedColumn<double> get azimuthDeg => $composableBuilder(
    column: $table.azimuthDeg,
    builder: (column) => column,
  );

  GeneratedColumn<double> get rollDeg =>
      $composableBuilder(column: $table.rollDeg, builder: (column) => column);

  GeneratedColumn<int> get marginPct =>
      $composableBuilder(column: $table.marginPct, builder: (column) => column);

  GeneratedColumn<bool> get isStarter =>
      $composableBuilder(column: $table.isStarter, builder: (column) => column);
}

class $$DrillPresetsTableTableManager
    extends
        RootTableManager<
          _$AppDatabase,
          $DrillPresetsTable,
          DrillPreset,
          $$DrillPresetsTableFilterComposer,
          $$DrillPresetsTableOrderingComposer,
          $$DrillPresetsTableAnnotationComposer,
          $$DrillPresetsTableCreateCompanionBuilder,
          $$DrillPresetsTableUpdateCompanionBuilder,
          (
            DrillPreset,
            BaseReferences<_$AppDatabase, $DrillPresetsTable, DrillPreset>,
          ),
          DrillPreset,
          PrefetchHooks Function()
        > {
  $$DrillPresetsTableTableManager(_$AppDatabase db, $DrillPresetsTable table)
    : super(
        TableManagerState(
          db: db,
          table: table,
          createFilteringComposer: () =>
              $$DrillPresetsTableFilterComposer($db: db, $table: table),
          createOrderingComposer: () =>
              $$DrillPresetsTableOrderingComposer($db: db, $table: table),
          createComputedFieldComposer: () =>
              $$DrillPresetsTableAnnotationComposer($db: db, $table: table),
          updateCompanionCallback:
              ({
                Value<String> id = const Value.absent(),
                Value<String> name = const Value.absent(),
                Value<double> elevationDeg = const Value.absent(),
                Value<double> azimuthDeg = const Value.absent(),
                Value<double?> rollDeg = const Value.absent(),
                Value<int> marginPct = const Value.absent(),
                Value<bool> isStarter = const Value.absent(),
                Value<int> rowid = const Value.absent(),
              }) => DrillPresetsCompanion(
                id: id,
                name: name,
                elevationDeg: elevationDeg,
                azimuthDeg: azimuthDeg,
                rollDeg: rollDeg,
                marginPct: marginPct,
                isStarter: isStarter,
                rowid: rowid,
              ),
          createCompanionCallback:
              ({
                required String id,
                required String name,
                required double elevationDeg,
                required double azimuthDeg,
                Value<double?> rollDeg = const Value.absent(),
                Value<int> marginPct = const Value.absent(),
                Value<bool> isStarter = const Value.absent(),
                Value<int> rowid = const Value.absent(),
              }) => DrillPresetsCompanion.insert(
                id: id,
                name: name,
                elevationDeg: elevationDeg,
                azimuthDeg: azimuthDeg,
                rollDeg: rollDeg,
                marginPct: marginPct,
                isStarter: isStarter,
                rowid: rowid,
              ),
          withReferenceMapper: (p0) => p0
              .map(
                (e) => (
                  e.readTable<$DrillPresetsTable, DrillPreset>(table),
                  BaseReferences<
                    _$AppDatabase,
                    $DrillPresetsTable,
                    DrillPreset
                  >(db, table, e),
                ),
              )
              .toList(),
          prefetchHooksCallback: null,
        ),
      );
}

typedef $$DrillPresetsTableProcessedTableManager =
    ProcessedTableManager<
      _$AppDatabase,
      $DrillPresetsTable,
      DrillPreset,
      $$DrillPresetsTableFilterComposer,
      $$DrillPresetsTableOrderingComposer,
      $$DrillPresetsTableAnnotationComposer,
      $$DrillPresetsTableCreateCompanionBuilder,
      $$DrillPresetsTableUpdateCompanionBuilder,
      (
        DrillPreset,
        BaseReferences<_$AppDatabase, $DrillPresetsTable, DrillPreset>,
      ),
      DrillPreset,
      PrefetchHooks Function()
    >;
typedef $$ViewStatesTableCreateCompanionBuilder = ViewStatesCompanion Function({
  required String entityId,
  required String json,
  Value<int> schemaV,
  required int updatedAt,
  Value<int> rowid,
});
typedef $$ViewStatesTableUpdateCompanionBuilder = ViewStatesCompanion Function({
  Value<String> entityId,
  Value<String> json,
  Value<int> schemaV,
  Value<int> updatedAt,
  Value<int> rowid,
});

class $$ViewStatesTableFilterComposer
    extends Composer<_$AppDatabase, $ViewStatesTable> {
  $$ViewStatesTableFilterComposer({
    required super.$db,
    required super.$table,
    super.joinBuilder,
    super.$addJoinBuilderToRootComposer,
    super.$removeJoinBuilderFromRootComposer,
  });
  ColumnFilters<String> get entityId => $composableBuilder(
    column: $table.entityId,
    builder: (column) => ColumnFilters(column),
  );

  ColumnFilters<String> get json => $composableBuilder(
    column: $table.json,
    builder: (column) => ColumnFilters(column),
  );

  ColumnFilters<int> get schemaV => $composableBuilder(
    column: $table.schemaV,
    builder: (column) => ColumnFilters(column),
  );

  ColumnFilters<int> get updatedAt => $composableBuilder(
    column: $table.updatedAt,
    builder: (column) => ColumnFilters(column),
  );
}

class $$ViewStatesTableOrderingComposer
    extends Composer<_$AppDatabase, $ViewStatesTable> {
  $$ViewStatesTableOrderingComposer({
    required super.$db,
    required super.$table,
    super.joinBuilder,
    super.$addJoinBuilderToRootComposer,
    super.$removeJoinBuilderFromRootComposer,
  });
  ColumnOrderings<String> get entityId => $composableBuilder(
    column: $table.entityId,
    builder: (column) => ColumnOrderings(column),
  );

  ColumnOrderings<String> get json => $composableBuilder(
    column: $table.json,
    builder: (column) => ColumnOrderings(column),
  );

  ColumnOrderings<int> get schemaV => $composableBuilder(
    column: $table.schemaV,
    builder: (column) => ColumnOrderings(column),
  );

  ColumnOrderings<int> get updatedAt => $composableBuilder(
    column: $table.updatedAt,
    builder: (column) => ColumnOrderings(column),
  );
}

class $$ViewStatesTableAnnotationComposer
    extends Composer<_$AppDatabase, $ViewStatesTable> {
  $$ViewStatesTableAnnotationComposer({
    required super.$db,
    required super.$table,
    super.joinBuilder,
    super.$addJoinBuilderToRootComposer,
    super.$removeJoinBuilderFromRootComposer,
  });
  GeneratedColumn<String> get entityId =>
      $composableBuilder(column: $table.entityId, builder: (column) => column);

  GeneratedColumn<String> get json =>
      $composableBuilder(column: $table.json, builder: (column) => column);

  GeneratedColumn<int> get schemaV =>
      $composableBuilder(column: $table.schemaV, builder: (column) => column);

  GeneratedColumn<int> get updatedAt =>
      $composableBuilder(column: $table.updatedAt, builder: (column) => column);
}

class $$ViewStatesTableTableManager
    extends
        RootTableManager<
          _$AppDatabase,
          $ViewStatesTable,
          ViewState,
          $$ViewStatesTableFilterComposer,
          $$ViewStatesTableOrderingComposer,
          $$ViewStatesTableAnnotationComposer,
          $$ViewStatesTableCreateCompanionBuilder,
          $$ViewStatesTableUpdateCompanionBuilder,
          (
            ViewState,
            BaseReferences<_$AppDatabase, $ViewStatesTable, ViewState>,
          ),
          ViewState,
          PrefetchHooks Function()
        > {
  $$ViewStatesTableTableManager(_$AppDatabase db, $ViewStatesTable table)
    : super(
        TableManagerState(
          db: db,
          table: table,
          createFilteringComposer: () =>
              $$ViewStatesTableFilterComposer($db: db, $table: table),
          createOrderingComposer: () =>
              $$ViewStatesTableOrderingComposer($db: db, $table: table),
          createComputedFieldComposer: () =>
              $$ViewStatesTableAnnotationComposer($db: db, $table: table),
          updateCompanionCallback:
              ({
                Value<String> entityId = const Value.absent(),
                Value<String> json = const Value.absent(),
                Value<int> schemaV = const Value.absent(),
                Value<int> updatedAt = const Value.absent(),
                Value<int> rowid = const Value.absent(),
              }) => ViewStatesCompanion(
                entityId: entityId,
                json: json,
                schemaV: schemaV,
                updatedAt: updatedAt,
                rowid: rowid,
              ),
          createCompanionCallback:
              ({
                required String entityId,
                required String json,
                Value<int> schemaV = const Value.absent(),
                required int updatedAt,
                Value<int> rowid = const Value.absent(),
              }) => ViewStatesCompanion.insert(
                entityId: entityId,
                json: json,
                schemaV: schemaV,
                updatedAt: updatedAt,
                rowid: rowid,
              ),
          withReferenceMapper: (p0) => p0
              .map(
                (e) => (
                  e.readTable<$ViewStatesTable, ViewState>(table),
                  BaseReferences<_$AppDatabase, $ViewStatesTable, ViewState>(
                    db,
                    table,
                    e,
                  ),
                ),
              )
              .toList(),
          prefetchHooksCallback: null,
        ),
      );
}

typedef $$ViewStatesTableProcessedTableManager =
    ProcessedTableManager<
      _$AppDatabase,
      $ViewStatesTable,
      ViewState,
      $$ViewStatesTableFilterComposer,
      $$ViewStatesTableOrderingComposer,
      $$ViewStatesTableAnnotationComposer,
      $$ViewStatesTableCreateCompanionBuilder,
      $$ViewStatesTableUpdateCompanionBuilder,
      (ViewState, BaseReferences<_$AppDatabase, $ViewStatesTable, ViewState>),
      ViewState,
      PrefetchHooks Function()
    >;
typedef $$StickCalibrationsTableCreateCompanionBuilder =
    StickCalibrationsCompanion Function({
      required String stickId,
      required String gyroOffsetJson,
      required String magCalJson,
      Value<double> quality,
      required int updatedAt,
      Value<int> rowid,
    });
typedef $$StickCalibrationsTableUpdateCompanionBuilder =
    StickCalibrationsCompanion Function({
      Value<String> stickId,
      Value<String> gyroOffsetJson,
      Value<String> magCalJson,
      Value<double> quality,
      Value<int> updatedAt,
      Value<int> rowid,
    });

class $$StickCalibrationsTableFilterComposer
    extends Composer<_$AppDatabase, $StickCalibrationsTable> {
  $$StickCalibrationsTableFilterComposer({
    required super.$db,
    required super.$table,
    super.joinBuilder,
    super.$addJoinBuilderToRootComposer,
    super.$removeJoinBuilderFromRootComposer,
  });
  ColumnFilters<String> get stickId => $composableBuilder(
    column: $table.stickId,
    builder: (column) => ColumnFilters(column),
  );

  ColumnFilters<String> get gyroOffsetJson => $composableBuilder(
    column: $table.gyroOffsetJson,
    builder: (column) => ColumnFilters(column),
  );

  ColumnFilters<String> get magCalJson => $composableBuilder(
    column: $table.magCalJson,
    builder: (column) => ColumnFilters(column),
  );

  ColumnFilters<double> get quality => $composableBuilder(
    column: $table.quality,
    builder: (column) => ColumnFilters(column),
  );

  ColumnFilters<int> get updatedAt => $composableBuilder(
    column: $table.updatedAt,
    builder: (column) => ColumnFilters(column),
  );
}

class $$StickCalibrationsTableOrderingComposer
    extends Composer<_$AppDatabase, $StickCalibrationsTable> {
  $$StickCalibrationsTableOrderingComposer({
    required super.$db,
    required super.$table,
    super.joinBuilder,
    super.$addJoinBuilderToRootComposer,
    super.$removeJoinBuilderFromRootComposer,
  });
  ColumnOrderings<String> get stickId => $composableBuilder(
    column: $table.stickId,
    builder: (column) => ColumnOrderings(column),
  );

  ColumnOrderings<String> get gyroOffsetJson => $composableBuilder(
    column: $table.gyroOffsetJson,
    builder: (column) => ColumnOrderings(column),
  );

  ColumnOrderings<String> get magCalJson => $composableBuilder(
    column: $table.magCalJson,
    builder: (column) => ColumnOrderings(column),
  );

  ColumnOrderings<double> get quality => $composableBuilder(
    column: $table.quality,
    builder: (column) => ColumnOrderings(column),
  );

  ColumnOrderings<int> get updatedAt => $composableBuilder(
    column: $table.updatedAt,
    builder: (column) => ColumnOrderings(column),
  );
}

class $$StickCalibrationsTableAnnotationComposer
    extends Composer<_$AppDatabase, $StickCalibrationsTable> {
  $$StickCalibrationsTableAnnotationComposer({
    required super.$db,
    required super.$table,
    super.joinBuilder,
    super.$addJoinBuilderToRootComposer,
    super.$removeJoinBuilderFromRootComposer,
  });
  GeneratedColumn<String> get stickId =>
      $composableBuilder(column: $table.stickId, builder: (column) => column);

  GeneratedColumn<String> get gyroOffsetJson => $composableBuilder(
    column: $table.gyroOffsetJson,
    builder: (column) => column,
  );

  GeneratedColumn<String> get magCalJson => $composableBuilder(
    column: $table.magCalJson,
    builder: (column) => column,
  );

  GeneratedColumn<double> get quality =>
      $composableBuilder(column: $table.quality, builder: (column) => column);

  GeneratedColumn<int> get updatedAt =>
      $composableBuilder(column: $table.updatedAt, builder: (column) => column);
}

class $$StickCalibrationsTableTableManager
    extends
        RootTableManager<
          _$AppDatabase,
          $StickCalibrationsTable,
          StickCalibration,
          $$StickCalibrationsTableFilterComposer,
          $$StickCalibrationsTableOrderingComposer,
          $$StickCalibrationsTableAnnotationComposer,
          $$StickCalibrationsTableCreateCompanionBuilder,
          $$StickCalibrationsTableUpdateCompanionBuilder,
          (
            StickCalibration,
            BaseReferences<
              _$AppDatabase,
              $StickCalibrationsTable,
              StickCalibration
            >,
          ),
          StickCalibration,
          PrefetchHooks Function()
        > {
  $$StickCalibrationsTableTableManager(
    _$AppDatabase db,
    $StickCalibrationsTable table,
  ) : super(
        TableManagerState(
          db: db,
          table: table,
          createFilteringComposer: () =>
              $$StickCalibrationsTableFilterComposer($db: db, $table: table),
          createOrderingComposer: () =>
              $$StickCalibrationsTableOrderingComposer($db: db, $table: table),
          createComputedFieldComposer: () =>
              $$StickCalibrationsTableAnnotationComposer(
                $db: db,
                $table: table,
              ),
          updateCompanionCallback:
              ({
                Value<String> stickId = const Value.absent(),
                Value<String> gyroOffsetJson = const Value.absent(),
                Value<String> magCalJson = const Value.absent(),
                Value<double> quality = const Value.absent(),
                Value<int> updatedAt = const Value.absent(),
                Value<int> rowid = const Value.absent(),
              }) => StickCalibrationsCompanion(
                stickId: stickId,
                gyroOffsetJson: gyroOffsetJson,
                magCalJson: magCalJson,
                quality: quality,
                updatedAt: updatedAt,
                rowid: rowid,
              ),
          createCompanionCallback:
              ({
                required String stickId,
                required String gyroOffsetJson,
                required String magCalJson,
                Value<double> quality = const Value.absent(),
                required int updatedAt,
                Value<int> rowid = const Value.absent(),
              }) => StickCalibrationsCompanion.insert(
                stickId: stickId,
                gyroOffsetJson: gyroOffsetJson,
                magCalJson: magCalJson,
                quality: quality,
                updatedAt: updatedAt,
                rowid: rowid,
              ),
          withReferenceMapper: (p0) => p0
              .map(
                (e) => (
                  e.readTable<$StickCalibrationsTable, StickCalibration>(table),
                  BaseReferences<
                    _$AppDatabase,
                    $StickCalibrationsTable,
                    StickCalibration
                  >(db, table, e),
                ),
              )
              .toList(),
          prefetchHooksCallback: null,
        ),
      );
}

typedef $$StickCalibrationsTableProcessedTableManager =
    ProcessedTableManager<
      _$AppDatabase,
      $StickCalibrationsTable,
      StickCalibration,
      $$StickCalibrationsTableFilterComposer,
      $$StickCalibrationsTableOrderingComposer,
      $$StickCalibrationsTableAnnotationComposer,
      $$StickCalibrationsTableCreateCompanionBuilder,
      $$StickCalibrationsTableUpdateCompanionBuilder,
      (
        StickCalibration,
        BaseReferences<
          _$AppDatabase,
          $StickCalibrationsTable,
          StickCalibration
        >,
      ),
      StickCalibration,
      PrefetchHooks Function()
    >;
typedef $$SessionBlobsTableCreateCompanionBuilder =
    SessionBlobsCompanion Function({
      required String fileName,
      required int chunkIndex,
      required Uint8List bytes,
      Value<int> rowid,
    });
typedef $$SessionBlobsTableUpdateCompanionBuilder =
    SessionBlobsCompanion Function({
      Value<String> fileName,
      Value<int> chunkIndex,
      Value<Uint8List> bytes,
      Value<int> rowid,
    });

class $$SessionBlobsTableFilterComposer
    extends Composer<_$AppDatabase, $SessionBlobsTable> {
  $$SessionBlobsTableFilterComposer({
    required super.$db,
    required super.$table,
    super.joinBuilder,
    super.$addJoinBuilderToRootComposer,
    super.$removeJoinBuilderFromRootComposer,
  });
  ColumnFilters<String> get fileName => $composableBuilder(
    column: $table.fileName,
    builder: (column) => ColumnFilters(column),
  );

  ColumnFilters<int> get chunkIndex => $composableBuilder(
    column: $table.chunkIndex,
    builder: (column) => ColumnFilters(column),
  );

  ColumnFilters<Uint8List> get bytes => $composableBuilder(
    column: $table.bytes,
    builder: (column) => ColumnFilters(column),
  );
}

class $$SessionBlobsTableOrderingComposer
    extends Composer<_$AppDatabase, $SessionBlobsTable> {
  $$SessionBlobsTableOrderingComposer({
    required super.$db,
    required super.$table,
    super.joinBuilder,
    super.$addJoinBuilderToRootComposer,
    super.$removeJoinBuilderFromRootComposer,
  });
  ColumnOrderings<String> get fileName => $composableBuilder(
    column: $table.fileName,
    builder: (column) => ColumnOrderings(column),
  );

  ColumnOrderings<int> get chunkIndex => $composableBuilder(
    column: $table.chunkIndex,
    builder: (column) => ColumnOrderings(column),
  );

  ColumnOrderings<Uint8List> get bytes => $composableBuilder(
    column: $table.bytes,
    builder: (column) => ColumnOrderings(column),
  );
}

class $$SessionBlobsTableAnnotationComposer
    extends Composer<_$AppDatabase, $SessionBlobsTable> {
  $$SessionBlobsTableAnnotationComposer({
    required super.$db,
    required super.$table,
    super.joinBuilder,
    super.$addJoinBuilderToRootComposer,
    super.$removeJoinBuilderFromRootComposer,
  });
  GeneratedColumn<String> get fileName =>
      $composableBuilder(column: $table.fileName, builder: (column) => column);

  GeneratedColumn<int> get chunkIndex => $composableBuilder(
    column: $table.chunkIndex,
    builder: (column) => column,
  );

  GeneratedColumn<Uint8List> get bytes =>
      $composableBuilder(column: $table.bytes, builder: (column) => column);
}

class $$SessionBlobsTableTableManager
    extends
        RootTableManager<
          _$AppDatabase,
          $SessionBlobsTable,
          SessionBlob,
          $$SessionBlobsTableFilterComposer,
          $$SessionBlobsTableOrderingComposer,
          $$SessionBlobsTableAnnotationComposer,
          $$SessionBlobsTableCreateCompanionBuilder,
          $$SessionBlobsTableUpdateCompanionBuilder,
          (
            SessionBlob,
            BaseReferences<_$AppDatabase, $SessionBlobsTable, SessionBlob>,
          ),
          SessionBlob,
          PrefetchHooks Function()
        > {
  $$SessionBlobsTableTableManager(_$AppDatabase db, $SessionBlobsTable table)
    : super(
        TableManagerState(
          db: db,
          table: table,
          createFilteringComposer: () =>
              $$SessionBlobsTableFilterComposer($db: db, $table: table),
          createOrderingComposer: () =>
              $$SessionBlobsTableOrderingComposer($db: db, $table: table),
          createComputedFieldComposer: () =>
              $$SessionBlobsTableAnnotationComposer($db: db, $table: table),
          updateCompanionCallback:
              ({
                Value<String> fileName = const Value.absent(),
                Value<int> chunkIndex = const Value.absent(),
                Value<Uint8List> bytes = const Value.absent(),
                Value<int> rowid = const Value.absent(),
              }) => SessionBlobsCompanion(
                fileName: fileName,
                chunkIndex: chunkIndex,
                bytes: bytes,
                rowid: rowid,
              ),
          createCompanionCallback:
              ({
                required String fileName,
                required int chunkIndex,
                required Uint8List bytes,
                Value<int> rowid = const Value.absent(),
              }) => SessionBlobsCompanion.insert(
                fileName: fileName,
                chunkIndex: chunkIndex,
                bytes: bytes,
                rowid: rowid,
              ),
          withReferenceMapper: (p0) => p0
              .map(
                (e) => (
                  e.readTable<$SessionBlobsTable, SessionBlob>(table),
                  BaseReferences<
                    _$AppDatabase,
                    $SessionBlobsTable,
                    SessionBlob
                  >(db, table, e),
                ),
              )
              .toList(),
          prefetchHooksCallback: null,
        ),
      );
}

typedef $$SessionBlobsTableProcessedTableManager =
    ProcessedTableManager<
      _$AppDatabase,
      $SessionBlobsTable,
      SessionBlob,
      $$SessionBlobsTableFilterComposer,
      $$SessionBlobsTableOrderingComposer,
      $$SessionBlobsTableAnnotationComposer,
      $$SessionBlobsTableCreateCompanionBuilder,
      $$SessionBlobsTableUpdateCompanionBuilder,
      (
        SessionBlob,
        BaseReferences<_$AppDatabase, $SessionBlobsTable, SessionBlob>,
      ),
      SessionBlob,
      PrefetchHooks Function()
    >;

class $AppDatabaseManager {
  final _$AppDatabase _db;
  $AppDatabaseManager(this._db);
  $$SessionsTableTableManager get sessions =>
      $$SessionsTableTableManager(_db, _db.sessions);
  $$TimingDraftsTableTableManager get timingDrafts =>
      $$TimingDraftsTableTableManager(_db, _db.timingDrafts);
  $$MovementPresetsTableTableManager get movementPresets =>
      $$MovementPresetsTableTableManager(_db, _db.movementPresets);
  $$ChartPresetsTableTableManager get chartPresets =>
      $$ChartPresetsTableTableManager(_db, _db.chartPresets);
  $$DrillPresetsTableTableManager get drillPresets =>
      $$DrillPresetsTableTableManager(_db, _db.drillPresets);
  $$ViewStatesTableTableManager get viewStates =>
      $$ViewStatesTableTableManager(_db, _db.viewStates);
  $$StickCalibrationsTableTableManager get stickCalibrations =>
      $$StickCalibrationsTableTableManager(_db, _db.stickCalibrations);
  $$SessionBlobsTableTableManager get sessionBlobs =>
      $$SessionBlobsTableTableManager(_db, _db.sessionBlobs);
}
