// GENERATED CODE - DO NOT MODIFY BY HAND
// coverage:ignore-file
// ignore_for_file: type=lint, type=warning, deprecated_member_use, deprecated_member_use_from_same_package
// ignore_for_file: unused_element, deprecated_member_use, deprecated_member_use_from_same_package, use_function_type_syntax_for_parameters, unnecessary_const, avoid_init_to_null, invalid_override_different_default_values_named, prefer_expression_function_bodies, annotate_overrides, invalid_annotation_target, unnecessary_question_mark

part of 'error.dart';

// **************************************************************************
// FreezedGenerator
// **************************************************************************

// GENERATED CODE - DO NOT MODIFY BY HAND
// dart format off
T _$identity<T>(T value) => value;
/// @nodoc
mixin _$BridgeError {





@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is BridgeError);
}


@override
int get hashCode => runtimeType.hashCode;

@override
String toString() {
    return 'BridgeError()';
}


}

/// @nodoc
class $BridgeErrorCopyWith<$Res>  {
$BridgeErrorCopyWith(BridgeError _, $Res Function(BridgeError) __);
}


/// Adds pattern-matching-related methods to [BridgeError].
extension BridgeErrorPatterns on BridgeError {
/// A variant of `map` that fallback to returning `orElse`.
///
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case final Subclass value:
///     return ...;
///   case _:
///     return orElse();
/// }
/// ```

@optionalTypeArgs TResult maybeMap<TResult extends Object?>({TResult Function( BridgeError_InvalidInput value)?  invalidInput,TResult Function( BridgeError_ProtocolMismatch value)?  protocolMismatch,TResult Function( BridgeError_NoPose value)?  noPose,TResult Function( BridgeError_NotRecording value)?  notRecording,TResult Function( BridgeError_AlreadyRecording value)?  alreadyRecording,TResult Function( BridgeError_SessionFile value)?  sessionFile,TResult Function( BridgeError_Import value)?  import_,TResult Function( BridgeError_Export value)?  export_,TResult Function( BridgeError_Calibration value)?  calibration,TResult Function( BridgeError_UnknownSeries value)?  unknownSeries,required TResult orElse(),}){
final _that = this;
switch (_that) {
case BridgeError_InvalidInput() when invalidInput != null:
return invalidInput(_that);case BridgeError_ProtocolMismatch() when protocolMismatch != null:
return protocolMismatch(_that);case BridgeError_NoPose() when noPose != null:
return noPose(_that);case BridgeError_NotRecording() when notRecording != null:
return notRecording(_that);case BridgeError_AlreadyRecording() when alreadyRecording != null:
return alreadyRecording(_that);case BridgeError_SessionFile() when sessionFile != null:
return sessionFile(_that);case BridgeError_Import() when import_ != null:
return import_(_that);case BridgeError_Export() when export_ != null:
return export_(_that);case BridgeError_Calibration() when calibration != null:
return calibration(_that);case BridgeError_UnknownSeries() when unknownSeries != null:
return unknownSeries(_that);case _:
  return orElse();

}
}
/// A `switch`-like method, using callbacks.
///
/// Callbacks receives the raw object, upcasted.
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case final Subclass value:
///     return ...;
///   case final Subclass2 value:
///     return ...;
/// }
/// ```

@optionalTypeArgs TResult map<TResult extends Object?>({required TResult Function( BridgeError_InvalidInput value)  invalidInput,required TResult Function( BridgeError_ProtocolMismatch value)  protocolMismatch,required TResult Function( BridgeError_NoPose value)  noPose,required TResult Function( BridgeError_NotRecording value)  notRecording,required TResult Function( BridgeError_AlreadyRecording value)  alreadyRecording,required TResult Function( BridgeError_SessionFile value)  sessionFile,required TResult Function( BridgeError_Import value)  import_,required TResult Function( BridgeError_Export value)  export_,required TResult Function( BridgeError_Calibration value)  calibration,required TResult Function( BridgeError_UnknownSeries value)  unknownSeries,}){
final _that = this;
switch (_that) {
case BridgeError_InvalidInput():
return invalidInput(_that);case BridgeError_ProtocolMismatch():
return protocolMismatch(_that);case BridgeError_NoPose():
return noPose(_that);case BridgeError_NotRecording():
return notRecording(_that);case BridgeError_AlreadyRecording():
return alreadyRecording(_that);case BridgeError_SessionFile():
return sessionFile(_that);case BridgeError_Import():
return import_(_that);case BridgeError_Export():
return export_(_that);case BridgeError_Calibration():
return calibration(_that);case BridgeError_UnknownSeries():
return unknownSeries(_that);}
}
/// A variant of `map` that fallback to returning `null`.
///
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case final Subclass value:
///     return ...;
///   case _:
///     return null;
/// }
/// ```

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>({TResult? Function( BridgeError_InvalidInput value)?  invalidInput,TResult? Function( BridgeError_ProtocolMismatch value)?  protocolMismatch,TResult? Function( BridgeError_NoPose value)?  noPose,TResult? Function( BridgeError_NotRecording value)?  notRecording,TResult? Function( BridgeError_AlreadyRecording value)?  alreadyRecording,TResult? Function( BridgeError_SessionFile value)?  sessionFile,TResult? Function( BridgeError_Import value)?  import_,TResult? Function( BridgeError_Export value)?  export_,TResult? Function( BridgeError_Calibration value)?  calibration,TResult? Function( BridgeError_UnknownSeries value)?  unknownSeries,}){
final _that = this;
switch (_that) {
case BridgeError_InvalidInput() when invalidInput != null:
return invalidInput(_that);case BridgeError_ProtocolMismatch() when protocolMismatch != null:
return protocolMismatch(_that);case BridgeError_NoPose() when noPose != null:
return noPose(_that);case BridgeError_NotRecording() when notRecording != null:
return notRecording(_that);case BridgeError_AlreadyRecording() when alreadyRecording != null:
return alreadyRecording(_that);case BridgeError_SessionFile() when sessionFile != null:
return sessionFile(_that);case BridgeError_Import() when import_ != null:
return import_(_that);case BridgeError_Export() when export_ != null:
return export_(_that);case BridgeError_Calibration() when calibration != null:
return calibration(_that);case BridgeError_UnknownSeries() when unknownSeries != null:
return unknownSeries(_that);case _:
  return null;

}
}
/// A variant of `when` that fallback to an `orElse` callback.
///
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case Subclass(:final field):
///     return ...;
///   case _:
///     return orElse();
/// }
/// ```

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>({TResult Function( String field0)?  invalidInput,TResult Function( int found,  int expected)?  protocolMismatch,TResult Function()?  noPose,TResult Function()?  notRecording,TResult Function()?  alreadyRecording,TResult Function( String field0)?  sessionFile,TResult Function( String message,  int? line)?  import_,TResult Function( String field0)?  export_,TResult Function( String field0)?  calibration,TResult Function( String field0)?  unknownSeries,required TResult orElse(),}) {final _that = this;
switch (_that) {
case BridgeError_InvalidInput() when invalidInput != null:
return invalidInput(_that.field0);case BridgeError_ProtocolMismatch() when protocolMismatch != null:
return protocolMismatch(_that.found,_that.expected);case BridgeError_NoPose() when noPose != null:
return noPose();case BridgeError_NotRecording() when notRecording != null:
return notRecording();case BridgeError_AlreadyRecording() when alreadyRecording != null:
return alreadyRecording();case BridgeError_SessionFile() when sessionFile != null:
return sessionFile(_that.field0);case BridgeError_Import() when import_ != null:
return import_(_that.message,_that.line);case BridgeError_Export() when export_ != null:
return export_(_that.field0);case BridgeError_Calibration() when calibration != null:
return calibration(_that.field0);case BridgeError_UnknownSeries() when unknownSeries != null:
return unknownSeries(_that.field0);case _:
  return orElse();

}
}
/// A `switch`-like method, using callbacks.
///
/// As opposed to `map`, this offers destructuring.
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case Subclass(:final field):
///     return ...;
///   case Subclass2(:final field2):
///     return ...;
/// }
/// ```

@optionalTypeArgs TResult when<TResult extends Object?>({required TResult Function( String field0)  invalidInput,required TResult Function( int found,  int expected)  protocolMismatch,required TResult Function()  noPose,required TResult Function()  notRecording,required TResult Function()  alreadyRecording,required TResult Function( String field0)  sessionFile,required TResult Function( String message,  int? line)  import_,required TResult Function( String field0)  export_,required TResult Function( String field0)  calibration,required TResult Function( String field0)  unknownSeries,}) {final _that = this;
switch (_that) {
case BridgeError_InvalidInput():
return invalidInput(_that.field0);case BridgeError_ProtocolMismatch():
return protocolMismatch(_that.found,_that.expected);case BridgeError_NoPose():
return noPose();case BridgeError_NotRecording():
return notRecording();case BridgeError_AlreadyRecording():
return alreadyRecording();case BridgeError_SessionFile():
return sessionFile(_that.field0);case BridgeError_Import():
return import_(_that.message,_that.line);case BridgeError_Export():
return export_(_that.field0);case BridgeError_Calibration():
return calibration(_that.field0);case BridgeError_UnknownSeries():
return unknownSeries(_that.field0);}
}
/// A variant of `when` that fallback to returning `null`
///
/// It is equivalent to doing:
/// ```dart
/// switch (sealedClass) {
///   case Subclass(:final field):
///     return ...;
///   case _:
///     return null;
/// }
/// ```

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>({TResult? Function( String field0)?  invalidInput,TResult? Function( int found,  int expected)?  protocolMismatch,TResult? Function()?  noPose,TResult? Function()?  notRecording,TResult? Function()?  alreadyRecording,TResult? Function( String field0)?  sessionFile,TResult? Function( String message,  int? line)?  import_,TResult? Function( String field0)?  export_,TResult? Function( String field0)?  calibration,TResult? Function( String field0)?  unknownSeries,}) {final _that = this;
switch (_that) {
case BridgeError_InvalidInput() when invalidInput != null:
return invalidInput(_that.field0);case BridgeError_ProtocolMismatch() when protocolMismatch != null:
return protocolMismatch(_that.found,_that.expected);case BridgeError_NoPose() when noPose != null:
return noPose();case BridgeError_NotRecording() when notRecording != null:
return notRecording();case BridgeError_AlreadyRecording() when alreadyRecording != null:
return alreadyRecording();case BridgeError_SessionFile() when sessionFile != null:
return sessionFile(_that.field0);case BridgeError_Import() when import_ != null:
return import_(_that.message,_that.line);case BridgeError_Export() when export_ != null:
return export_(_that.field0);case BridgeError_Calibration() when calibration != null:
return calibration(_that.field0);case BridgeError_UnknownSeries() when unknownSeries != null:
return unknownSeries(_that.field0);case _:
  return null;

}
}

}

/// @nodoc


class BridgeError_InvalidInput extends BridgeError {
  const BridgeError_InvalidInput(this.field0): super._();
  

 final  String field0;

/// Create a copy of BridgeError
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$BridgeError_InvalidInputCopyWith<BridgeError_InvalidInput> get copyWith => _$BridgeError_InvalidInputCopyWithImpl<BridgeError_InvalidInput>(this, _$identity);



@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is BridgeError_InvalidInput&&(identical(other.field0, field0) || other.field0 == field0));
}


@override
int get hashCode {
    return Object.hash(runtimeType,field0);
}

@override
String toString() {
    return 'BridgeError.invalidInput(field0: $field0)';
}


}

/// @nodoc
abstract mixin class $BridgeError_InvalidInputCopyWith<$Res> implements $BridgeErrorCopyWith<$Res> {
  factory $BridgeError_InvalidInputCopyWith(BridgeError_InvalidInput value, $Res Function(BridgeError_InvalidInput) _then) = _$BridgeError_InvalidInputCopyWithImpl;
@useResult
$Res call({
 String field0
});




}
/// @nodoc
class _$BridgeError_InvalidInputCopyWithImpl<$Res>
    implements $BridgeError_InvalidInputCopyWith<$Res> {
  _$BridgeError_InvalidInputCopyWithImpl(this._self, this._then);

  final BridgeError_InvalidInput _self;
  final $Res Function(BridgeError_InvalidInput) _then;

/// Create a copy of BridgeError
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? field0 = null,}) {
  return _then(BridgeError_InvalidInput(
null == field0 ? _self.field0 : field0 // ignore: cast_nullable_to_non_nullable
as String,
  ));
}


}

/// @nodoc


class BridgeError_ProtocolMismatch extends BridgeError {
  const BridgeError_ProtocolMismatch({required this.found, required this.expected}): super._();
  

/// Major version the frame carried.
 final  int found;
/// Major version this app speaks.
 final  int expected;

/// Create a copy of BridgeError
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$BridgeError_ProtocolMismatchCopyWith<BridgeError_ProtocolMismatch> get copyWith => _$BridgeError_ProtocolMismatchCopyWithImpl<BridgeError_ProtocolMismatch>(this, _$identity);



@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is BridgeError_ProtocolMismatch&&(identical(other.found, found) || other.found == found)&&(identical(other.expected, expected) || other.expected == expected));
}


@override
int get hashCode {
    return Object.hash(runtimeType,found,expected);
}

@override
String toString() {
    return 'BridgeError.protocolMismatch(found: $found, expected: $expected)';
}


}

/// @nodoc
abstract mixin class $BridgeError_ProtocolMismatchCopyWith<$Res> implements $BridgeErrorCopyWith<$Res> {
  factory $BridgeError_ProtocolMismatchCopyWith(BridgeError_ProtocolMismatch value, $Res Function(BridgeError_ProtocolMismatch) _then) = _$BridgeError_ProtocolMismatchCopyWithImpl;
@useResult
$Res call({
 int found, int expected
});




}
/// @nodoc
class _$BridgeError_ProtocolMismatchCopyWithImpl<$Res>
    implements $BridgeError_ProtocolMismatchCopyWith<$Res> {
  _$BridgeError_ProtocolMismatchCopyWithImpl(this._self, this._then);

  final BridgeError_ProtocolMismatch _self;
  final $Res Function(BridgeError_ProtocolMismatch) _then;

/// Create a copy of BridgeError
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? found = null,Object? expected = null,}) {
  return _then(BridgeError_ProtocolMismatch(
found: null == found ? _self.found : found // ignore: cast_nullable_to_non_nullable
as int,expected: null == expected ? _self.expected : expected // ignore: cast_nullable_to_non_nullable
as int,
  ));
}


}

/// @nodoc


class BridgeError_NoPose extends BridgeError {
  const BridgeError_NoPose(): super._();
  






@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is BridgeError_NoPose);
}


@override
int get hashCode => runtimeType.hashCode;

@override
String toString() {
    return 'BridgeError.noPose()';
}


}




/// @nodoc


class BridgeError_NotRecording extends BridgeError {
  const BridgeError_NotRecording(): super._();
  






@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is BridgeError_NotRecording);
}


@override
int get hashCode => runtimeType.hashCode;

@override
String toString() {
    return 'BridgeError.notRecording()';
}


}




/// @nodoc


class BridgeError_AlreadyRecording extends BridgeError {
  const BridgeError_AlreadyRecording(): super._();
  






@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is BridgeError_AlreadyRecording);
}


@override
int get hashCode => runtimeType.hashCode;

@override
String toString() {
    return 'BridgeError.alreadyRecording()';
}


}




/// @nodoc


class BridgeError_SessionFile extends BridgeError {
  const BridgeError_SessionFile(this.field0): super._();
  

 final  String field0;

/// Create a copy of BridgeError
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$BridgeError_SessionFileCopyWith<BridgeError_SessionFile> get copyWith => _$BridgeError_SessionFileCopyWithImpl<BridgeError_SessionFile>(this, _$identity);



@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is BridgeError_SessionFile&&(identical(other.field0, field0) || other.field0 == field0));
}


@override
int get hashCode {
    return Object.hash(runtimeType,field0);
}

@override
String toString() {
    return 'BridgeError.sessionFile(field0: $field0)';
}


}

/// @nodoc
abstract mixin class $BridgeError_SessionFileCopyWith<$Res> implements $BridgeErrorCopyWith<$Res> {
  factory $BridgeError_SessionFileCopyWith(BridgeError_SessionFile value, $Res Function(BridgeError_SessionFile) _then) = _$BridgeError_SessionFileCopyWithImpl;
@useResult
$Res call({
 String field0
});




}
/// @nodoc
class _$BridgeError_SessionFileCopyWithImpl<$Res>
    implements $BridgeError_SessionFileCopyWith<$Res> {
  _$BridgeError_SessionFileCopyWithImpl(this._self, this._then);

  final BridgeError_SessionFile _self;
  final $Res Function(BridgeError_SessionFile) _then;

/// Create a copy of BridgeError
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? field0 = null,}) {
  return _then(BridgeError_SessionFile(
null == field0 ? _self.field0 : field0 // ignore: cast_nullable_to_non_nullable
as String,
  ));
}


}

/// @nodoc


class BridgeError_Import extends BridgeError {
  const BridgeError_Import({required this.message, this.line}): super._();
  

/// What went wrong.
 final  String message;
/// One-based line of a malformed CSV row, when known.
 final  int? line;

/// Create a copy of BridgeError
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$BridgeError_ImportCopyWith<BridgeError_Import> get copyWith => _$BridgeError_ImportCopyWithImpl<BridgeError_Import>(this, _$identity);



@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is BridgeError_Import&&(identical(other.message, message) || other.message == message)&&(identical(other.line, line) || other.line == line));
}


@override
int get hashCode {
    return Object.hash(runtimeType,message,line);
}

@override
String toString() {
    return 'BridgeError.import_(message: $message, line: $line)';
}


}

/// @nodoc
abstract mixin class $BridgeError_ImportCopyWith<$Res> implements $BridgeErrorCopyWith<$Res> {
  factory $BridgeError_ImportCopyWith(BridgeError_Import value, $Res Function(BridgeError_Import) _then) = _$BridgeError_ImportCopyWithImpl;
@useResult
$Res call({
 String message, int? line
});




}
/// @nodoc
class _$BridgeError_ImportCopyWithImpl<$Res>
    implements $BridgeError_ImportCopyWith<$Res> {
  _$BridgeError_ImportCopyWithImpl(this._self, this._then);

  final BridgeError_Import _self;
  final $Res Function(BridgeError_Import) _then;

/// Create a copy of BridgeError
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? message = null,Object? line = freezed,}) {
  return _then(BridgeError_Import(
message: null == message ? _self.message : message // ignore: cast_nullable_to_non_nullable
as String,line: freezed == line ? _self.line : line // ignore: cast_nullable_to_non_nullable
as int?,
  ));
}


}

/// @nodoc


class BridgeError_Export extends BridgeError {
  const BridgeError_Export(this.field0): super._();
  

 final  String field0;

/// Create a copy of BridgeError
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$BridgeError_ExportCopyWith<BridgeError_Export> get copyWith => _$BridgeError_ExportCopyWithImpl<BridgeError_Export>(this, _$identity);



@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is BridgeError_Export&&(identical(other.field0, field0) || other.field0 == field0));
}


@override
int get hashCode {
    return Object.hash(runtimeType,field0);
}

@override
String toString() {
    return 'BridgeError.export_(field0: $field0)';
}


}

/// @nodoc
abstract mixin class $BridgeError_ExportCopyWith<$Res> implements $BridgeErrorCopyWith<$Res> {
  factory $BridgeError_ExportCopyWith(BridgeError_Export value, $Res Function(BridgeError_Export) _then) = _$BridgeError_ExportCopyWithImpl;
@useResult
$Res call({
 String field0
});




}
/// @nodoc
class _$BridgeError_ExportCopyWithImpl<$Res>
    implements $BridgeError_ExportCopyWith<$Res> {
  _$BridgeError_ExportCopyWithImpl(this._self, this._then);

  final BridgeError_Export _self;
  final $Res Function(BridgeError_Export) _then;

/// Create a copy of BridgeError
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? field0 = null,}) {
  return _then(BridgeError_Export(
null == field0 ? _self.field0 : field0 // ignore: cast_nullable_to_non_nullable
as String,
  ));
}


}

/// @nodoc


class BridgeError_Calibration extends BridgeError {
  const BridgeError_Calibration(this.field0): super._();
  

 final  String field0;

/// Create a copy of BridgeError
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$BridgeError_CalibrationCopyWith<BridgeError_Calibration> get copyWith => _$BridgeError_CalibrationCopyWithImpl<BridgeError_Calibration>(this, _$identity);



@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is BridgeError_Calibration&&(identical(other.field0, field0) || other.field0 == field0));
}


@override
int get hashCode {
    return Object.hash(runtimeType,field0);
}

@override
String toString() {
    return 'BridgeError.calibration(field0: $field0)';
}


}

/// @nodoc
abstract mixin class $BridgeError_CalibrationCopyWith<$Res> implements $BridgeErrorCopyWith<$Res> {
  factory $BridgeError_CalibrationCopyWith(BridgeError_Calibration value, $Res Function(BridgeError_Calibration) _then) = _$BridgeError_CalibrationCopyWithImpl;
@useResult
$Res call({
 String field0
});




}
/// @nodoc
class _$BridgeError_CalibrationCopyWithImpl<$Res>
    implements $BridgeError_CalibrationCopyWith<$Res> {
  _$BridgeError_CalibrationCopyWithImpl(this._self, this._then);

  final BridgeError_Calibration _self;
  final $Res Function(BridgeError_Calibration) _then;

/// Create a copy of BridgeError
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? field0 = null,}) {
  return _then(BridgeError_Calibration(
null == field0 ? _self.field0 : field0 // ignore: cast_nullable_to_non_nullable
as String,
  ));
}


}

/// @nodoc


class BridgeError_UnknownSeries extends BridgeError {
  const BridgeError_UnknownSeries(this.field0): super._();
  

 final  String field0;

/// Create a copy of BridgeError
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$BridgeError_UnknownSeriesCopyWith<BridgeError_UnknownSeries> get copyWith => _$BridgeError_UnknownSeriesCopyWithImpl<BridgeError_UnknownSeries>(this, _$identity);



@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is BridgeError_UnknownSeries&&(identical(other.field0, field0) || other.field0 == field0));
}


@override
int get hashCode {
    return Object.hash(runtimeType,field0);
}

@override
String toString() {
    return 'BridgeError.unknownSeries(field0: $field0)';
}


}

/// @nodoc
abstract mixin class $BridgeError_UnknownSeriesCopyWith<$Res> implements $BridgeErrorCopyWith<$Res> {
  factory $BridgeError_UnknownSeriesCopyWith(BridgeError_UnknownSeries value, $Res Function(BridgeError_UnknownSeries) _then) = _$BridgeError_UnknownSeriesCopyWithImpl;
@useResult
$Res call({
 String field0
});




}
/// @nodoc
class _$BridgeError_UnknownSeriesCopyWithImpl<$Res>
    implements $BridgeError_UnknownSeriesCopyWith<$Res> {
  _$BridgeError_UnknownSeriesCopyWithImpl(this._self, this._then);

  final BridgeError_UnknownSeries _self;
  final $Res Function(BridgeError_UnknownSeries) _then;

/// Create a copy of BridgeError
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? field0 = null,}) {
  return _then(BridgeError_UnknownSeries(
null == field0 ? _self.field0 : field0 // ignore: cast_nullable_to_non_nullable
as String,
  ));
}


}

// dart format on
