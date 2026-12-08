// GENERATED CODE - DO NOT MODIFY BY HAND
// coverage:ignore-file
// ignore_for_file: type=lint, type=warning, deprecated_member_use, deprecated_member_use_from_same_package
// ignore_for_file: unused_element, deprecated_member_use, deprecated_member_use_from_same_package, use_function_type_syntax_for_parameters, unnecessary_const, avoid_init_to_null, invalid_override_different_default_values_named, prefer_expression_function_bodies, annotate_overrides, invalid_annotation_target, unnecessary_question_mark

part of 'types.dart';

// **************************************************************************
// FreezedGenerator
// **************************************************************************

// GENERATED CODE - DO NOT MODIFY BY HAND
// dart format off
T _$identity<T>(T value) => value;
/// @nodoc
mixin _$CueCommand {





@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is CueCommand);
}


@override
int get hashCode => runtimeType.hashCode;

@override
String toString() {
    return 'CueCommand()';
}


}

/// @nodoc
class $CueCommandCopyWith<$Res>  {
$CueCommandCopyWith(CueCommand _, $Res Function(CueCommand) __);
}


/// Adds pattern-matching-related methods to [CueCommand].
extension CueCommandPatterns on CueCommand {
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

@optionalTypeArgs TResult maybeMap<TResult extends Object?>({TResult Function( CueCommand_Silence value)?  silence,TResult Function( CueCommand_Every value)?  every,required TResult orElse(),}){
final _that = this;
switch (_that) {
case CueCommand_Silence() when silence != null:
return silence(_that);case CueCommand_Every() when every != null:
return every(_that);case _:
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

@optionalTypeArgs TResult map<TResult extends Object?>({required TResult Function( CueCommand_Silence value)  silence,required TResult Function( CueCommand_Every value)  every,}){
final _that = this;
switch (_that) {
case CueCommand_Silence():
return silence(_that);case CueCommand_Every():
return every(_that);}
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

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>({TResult? Function( CueCommand_Silence value)?  silence,TResult? Function( CueCommand_Every value)?  every,}){
final _that = this;
switch (_that) {
case CueCommand_Silence() when silence != null:
return silence(_that);case CueCommand_Every() when every != null:
return every(_that);case _:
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

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>({TResult Function()?  silence,TResult Function( double field0)?  every,required TResult orElse(),}) {final _that = this;
switch (_that) {
case CueCommand_Silence() when silence != null:
return silence();case CueCommand_Every() when every != null:
return every(_that.field0);case _:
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

@optionalTypeArgs TResult when<TResult extends Object?>({required TResult Function()  silence,required TResult Function( double field0)  every,}) {final _that = this;
switch (_that) {
case CueCommand_Silence():
return silence();case CueCommand_Every():
return every(_that.field0);}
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

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>({TResult? Function()?  silence,TResult? Function( double field0)?  every,}) {final _that = this;
switch (_that) {
case CueCommand_Silence() when silence != null:
return silence();case CueCommand_Every() when every != null:
return every(_that.field0);case _:
  return null;

}
}

}

/// @nodoc


class CueCommand_Silence extends CueCommand {
  const CueCommand_Silence(): super._();
  






@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is CueCommand_Silence);
}


@override
int get hashCode => runtimeType.hashCode;

@override
String toString() {
    return 'CueCommand.silence()';
}


}




/// @nodoc


class CueCommand_Every extends CueCommand {
  const CueCommand_Every(this.field0): super._();
  

 final  double field0;

/// Create a copy of CueCommand
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$CueCommand_EveryCopyWith<CueCommand_Every> get copyWith => _$CueCommand_EveryCopyWithImpl<CueCommand_Every>(this, _$identity);



@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is CueCommand_Every&&(identical(other.field0, field0) || other.field0 == field0));
}


@override
int get hashCode {
    return Object.hash(runtimeType,field0);
}

@override
String toString() {
    return 'CueCommand.every(field0: $field0)';
}


}

/// @nodoc
abstract mixin class $CueCommand_EveryCopyWith<$Res> implements $CueCommandCopyWith<$Res> {
  factory $CueCommand_EveryCopyWith(CueCommand_Every value, $Res Function(CueCommand_Every) _then) = _$CueCommand_EveryCopyWithImpl;
@useResult
$Res call({
 double field0
});




}
/// @nodoc
class _$CueCommand_EveryCopyWithImpl<$Res>
    implements $CueCommand_EveryCopyWith<$Res> {
  _$CueCommand_EveryCopyWithImpl(this._self, this._then);

  final CueCommand_Every _self;
  final $Res Function(CueCommand_Every) _then;

/// Create a copy of CueCommand
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? field0 = null,}) {
  return _then(CueCommand_Every(
null == field0 ? _self.field0 : field0 // ignore: cast_nullable_to_non_nullable
as double,
  ));
}


}

/// @nodoc
mixin _$LiveEvent {





@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is LiveEvent);
}


@override
int get hashCode => runtimeType.hashCode;

@override
String toString() {
    return 'LiveEvent()';
}


}

/// @nodoc
class $LiveEventCopyWith<$Res>  {
$LiveEventCopyWith(LiveEvent _, $Res Function(LiveEvent) __);
}


/// Adds pattern-matching-related methods to [LiveEvent].
extension LiveEventPatterns on LiveEvent {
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

@optionalTypeArgs TResult maybeMap<TResult extends Object?>({TResult Function( LiveEvent_Button value)?  button,TResult Function( LiveEvent_LongPressReached value)?  longPressReached,TResult Function( LiveEvent_Battery value)?  battery,TResult Function( LiveEvent_Diagnostics value)?  diagnostics,TResult Function( LiveEvent_Gap value)?  gap,TResult Function( LiveEvent_PowerNotice value)?  powerNotice,TResult Function( LiveEvent_DeviceInfo value)?  deviceInfo,TResult Function( LiveEvent_ConfigReport value)?  configReport,TResult Function( LiveEvent_BootChanged value)?  bootChanged,TResult Function( LiveEvent_MagDisturbed value)?  magDisturbed,TResult Function( LiveEvent_MagRecovered value)?  magRecovered,TResult Function( LiveEvent_DriftSuspected value)?  driftSuspected,TResult Function( LiveEvent_DriftCleared value)?  driftCleared,required TResult orElse(),}){
final _that = this;
switch (_that) {
case LiveEvent_Button() when button != null:
return button(_that);case LiveEvent_LongPressReached() when longPressReached != null:
return longPressReached(_that);case LiveEvent_Battery() when battery != null:
return battery(_that);case LiveEvent_Diagnostics() when diagnostics != null:
return diagnostics(_that);case LiveEvent_Gap() when gap != null:
return gap(_that);case LiveEvent_PowerNotice() when powerNotice != null:
return powerNotice(_that);case LiveEvent_DeviceInfo() when deviceInfo != null:
return deviceInfo(_that);case LiveEvent_ConfigReport() when configReport != null:
return configReport(_that);case LiveEvent_BootChanged() when bootChanged != null:
return bootChanged(_that);case LiveEvent_MagDisturbed() when magDisturbed != null:
return magDisturbed(_that);case LiveEvent_MagRecovered() when magRecovered != null:
return magRecovered(_that);case LiveEvent_DriftSuspected() when driftSuspected != null:
return driftSuspected(_that);case LiveEvent_DriftCleared() when driftCleared != null:
return driftCleared(_that);case _:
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

@optionalTypeArgs TResult map<TResult extends Object?>({required TResult Function( LiveEvent_Button value)  button,required TResult Function( LiveEvent_LongPressReached value)  longPressReached,required TResult Function( LiveEvent_Battery value)  battery,required TResult Function( LiveEvent_Diagnostics value)  diagnostics,required TResult Function( LiveEvent_Gap value)  gap,required TResult Function( LiveEvent_PowerNotice value)  powerNotice,required TResult Function( LiveEvent_DeviceInfo value)  deviceInfo,required TResult Function( LiveEvent_ConfigReport value)  configReport,required TResult Function( LiveEvent_BootChanged value)  bootChanged,required TResult Function( LiveEvent_MagDisturbed value)  magDisturbed,required TResult Function( LiveEvent_MagRecovered value)  magRecovered,required TResult Function( LiveEvent_DriftSuspected value)  driftSuspected,required TResult Function( LiveEvent_DriftCleared value)  driftCleared,}){
final _that = this;
switch (_that) {
case LiveEvent_Button():
return button(_that);case LiveEvent_LongPressReached():
return longPressReached(_that);case LiveEvent_Battery():
return battery(_that);case LiveEvent_Diagnostics():
return diagnostics(_that);case LiveEvent_Gap():
return gap(_that);case LiveEvent_PowerNotice():
return powerNotice(_that);case LiveEvent_DeviceInfo():
return deviceInfo(_that);case LiveEvent_ConfigReport():
return configReport(_that);case LiveEvent_BootChanged():
return bootChanged(_that);case LiveEvent_MagDisturbed():
return magDisturbed(_that);case LiveEvent_MagRecovered():
return magRecovered(_that);case LiveEvent_DriftSuspected():
return driftSuspected(_that);case LiveEvent_DriftCleared():
return driftCleared(_that);}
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

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>({TResult? Function( LiveEvent_Button value)?  button,TResult? Function( LiveEvent_LongPressReached value)?  longPressReached,TResult? Function( LiveEvent_Battery value)?  battery,TResult? Function( LiveEvent_Diagnostics value)?  diagnostics,TResult? Function( LiveEvent_Gap value)?  gap,TResult? Function( LiveEvent_PowerNotice value)?  powerNotice,TResult? Function( LiveEvent_DeviceInfo value)?  deviceInfo,TResult? Function( LiveEvent_ConfigReport value)?  configReport,TResult? Function( LiveEvent_BootChanged value)?  bootChanged,TResult? Function( LiveEvent_MagDisturbed value)?  magDisturbed,TResult? Function( LiveEvent_MagRecovered value)?  magRecovered,TResult? Function( LiveEvent_DriftSuspected value)?  driftSuspected,TResult? Function( LiveEvent_DriftCleared value)?  driftCleared,}){
final _that = this;
switch (_that) {
case LiveEvent_Button() when button != null:
return button(_that);case LiveEvent_LongPressReached() when longPressReached != null:
return longPressReached(_that);case LiveEvent_Battery() when battery != null:
return battery(_that);case LiveEvent_Diagnostics() when diagnostics != null:
return diagnostics(_that);case LiveEvent_Gap() when gap != null:
return gap(_that);case LiveEvent_PowerNotice() when powerNotice != null:
return powerNotice(_that);case LiveEvent_DeviceInfo() when deviceInfo != null:
return deviceInfo(_that);case LiveEvent_ConfigReport() when configReport != null:
return configReport(_that);case LiveEvent_BootChanged() when bootChanged != null:
return bootChanged(_that);case LiveEvent_MagDisturbed() when magDisturbed != null:
return magDisturbed(_that);case LiveEvent_MagRecovered() when magRecovered != null:
return magRecovered(_that);case LiveEvent_DriftSuspected() when driftSuspected != null:
return driftSuspected(_that);case LiveEvent_DriftCleared() when driftCleared != null:
return driftCleared(_that);case _:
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

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>({TResult Function( ButtonEdge edge,  int tUs,  GestureDto? gesture)?  button,TResult Function()?  longPressReached,TResult Function( BatteryDto field0)?  battery,TResult Function( DiagnosticsDto field0)?  diagnostics,TResult Function( EndId end,  int startSeq,  int endSeq)?  gap,TResult Function()?  powerNotice,TResult Function( DeviceInfoDto field0)?  deviceInfo,TResult Function( ConfigReportDto field0)?  configReport,TResult Function()?  bootChanged,TResult Function( double sinceS,  double dUt)?  magDisturbed,TResult Function( double atS)?  magRecovered,TResult Function( double estimatedDeg)?  driftSuspected,TResult Function()?  driftCleared,required TResult orElse(),}) {final _that = this;
switch (_that) {
case LiveEvent_Button() when button != null:
return button(_that.edge,_that.tUs,_that.gesture);case LiveEvent_LongPressReached() when longPressReached != null:
return longPressReached();case LiveEvent_Battery() when battery != null:
return battery(_that.field0);case LiveEvent_Diagnostics() when diagnostics != null:
return diagnostics(_that.field0);case LiveEvent_Gap() when gap != null:
return gap(_that.end,_that.startSeq,_that.endSeq);case LiveEvent_PowerNotice() when powerNotice != null:
return powerNotice();case LiveEvent_DeviceInfo() when deviceInfo != null:
return deviceInfo(_that.field0);case LiveEvent_ConfigReport() when configReport != null:
return configReport(_that.field0);case LiveEvent_BootChanged() when bootChanged != null:
return bootChanged();case LiveEvent_MagDisturbed() when magDisturbed != null:
return magDisturbed(_that.sinceS,_that.dUt);case LiveEvent_MagRecovered() when magRecovered != null:
return magRecovered(_that.atS);case LiveEvent_DriftSuspected() when driftSuspected != null:
return driftSuspected(_that.estimatedDeg);case LiveEvent_DriftCleared() when driftCleared != null:
return driftCleared();case _:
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

@optionalTypeArgs TResult when<TResult extends Object?>({required TResult Function( ButtonEdge edge,  int tUs,  GestureDto? gesture)  button,required TResult Function()  longPressReached,required TResult Function( BatteryDto field0)  battery,required TResult Function( DiagnosticsDto field0)  diagnostics,required TResult Function( EndId end,  int startSeq,  int endSeq)  gap,required TResult Function()  powerNotice,required TResult Function( DeviceInfoDto field0)  deviceInfo,required TResult Function( ConfigReportDto field0)  configReport,required TResult Function()  bootChanged,required TResult Function( double sinceS,  double dUt)  magDisturbed,required TResult Function( double atS)  magRecovered,required TResult Function( double estimatedDeg)  driftSuspected,required TResult Function()  driftCleared,}) {final _that = this;
switch (_that) {
case LiveEvent_Button():
return button(_that.edge,_that.tUs,_that.gesture);case LiveEvent_LongPressReached():
return longPressReached();case LiveEvent_Battery():
return battery(_that.field0);case LiveEvent_Diagnostics():
return diagnostics(_that.field0);case LiveEvent_Gap():
return gap(_that.end,_that.startSeq,_that.endSeq);case LiveEvent_PowerNotice():
return powerNotice();case LiveEvent_DeviceInfo():
return deviceInfo(_that.field0);case LiveEvent_ConfigReport():
return configReport(_that.field0);case LiveEvent_BootChanged():
return bootChanged();case LiveEvent_MagDisturbed():
return magDisturbed(_that.sinceS,_that.dUt);case LiveEvent_MagRecovered():
return magRecovered(_that.atS);case LiveEvent_DriftSuspected():
return driftSuspected(_that.estimatedDeg);case LiveEvent_DriftCleared():
return driftCleared();}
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

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>({TResult? Function( ButtonEdge edge,  int tUs,  GestureDto? gesture)?  button,TResult? Function()?  longPressReached,TResult? Function( BatteryDto field0)?  battery,TResult? Function( DiagnosticsDto field0)?  diagnostics,TResult? Function( EndId end,  int startSeq,  int endSeq)?  gap,TResult? Function()?  powerNotice,TResult? Function( DeviceInfoDto field0)?  deviceInfo,TResult? Function( ConfigReportDto field0)?  configReport,TResult? Function()?  bootChanged,TResult? Function( double sinceS,  double dUt)?  magDisturbed,TResult? Function( double atS)?  magRecovered,TResult? Function( double estimatedDeg)?  driftSuspected,TResult? Function()?  driftCleared,}) {final _that = this;
switch (_that) {
case LiveEvent_Button() when button != null:
return button(_that.edge,_that.tUs,_that.gesture);case LiveEvent_LongPressReached() when longPressReached != null:
return longPressReached();case LiveEvent_Battery() when battery != null:
return battery(_that.field0);case LiveEvent_Diagnostics() when diagnostics != null:
return diagnostics(_that.field0);case LiveEvent_Gap() when gap != null:
return gap(_that.end,_that.startSeq,_that.endSeq);case LiveEvent_PowerNotice() when powerNotice != null:
return powerNotice();case LiveEvent_DeviceInfo() when deviceInfo != null:
return deviceInfo(_that.field0);case LiveEvent_ConfigReport() when configReport != null:
return configReport(_that.field0);case LiveEvent_BootChanged() when bootChanged != null:
return bootChanged();case LiveEvent_MagDisturbed() when magDisturbed != null:
return magDisturbed(_that.sinceS,_that.dUt);case LiveEvent_MagRecovered() when magRecovered != null:
return magRecovered(_that.atS);case LiveEvent_DriftSuspected() when driftSuspected != null:
return driftSuspected(_that.estimatedDeg);case LiveEvent_DriftCleared() when driftCleared != null:
return driftCleared();case _:
  return null;

}
}

}

/// @nodoc


class LiveEvent_Button extends LiveEvent {
  const LiveEvent_Button({required this.edge, required this.tUs, this.gesture}): super._();
  

/// Which edge.
 final  ButtonEdge edge;
/// Gateway time, microseconds.
 final  int tUs;
/// Click or long press, when this frame decided one.
 final  GestureDto? gesture;

/// Create a copy of LiveEvent
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$LiveEvent_ButtonCopyWith<LiveEvent_Button> get copyWith => _$LiveEvent_ButtonCopyWithImpl<LiveEvent_Button>(this, _$identity);



@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is LiveEvent_Button&&(identical(other.edge, edge) || other.edge == edge)&&(identical(other.tUs, tUs) || other.tUs == tUs)&&(identical(other.gesture, gesture) || other.gesture == gesture));
}


@override
int get hashCode {
    return Object.hash(runtimeType,edge,tUs,gesture);
}

@override
String toString() {
    return 'LiveEvent.button(edge: $edge, tUs: $tUs, gesture: $gesture)';
}


}

/// @nodoc
abstract mixin class $LiveEvent_ButtonCopyWith<$Res> implements $LiveEventCopyWith<$Res> {
  factory $LiveEvent_ButtonCopyWith(LiveEvent_Button value, $Res Function(LiveEvent_Button) _then) = _$LiveEvent_ButtonCopyWithImpl;
@useResult
$Res call({
 ButtonEdge edge, int tUs, GestureDto? gesture
});




}
/// @nodoc
class _$LiveEvent_ButtonCopyWithImpl<$Res>
    implements $LiveEvent_ButtonCopyWith<$Res> {
  _$LiveEvent_ButtonCopyWithImpl(this._self, this._then);

  final LiveEvent_Button _self;
  final $Res Function(LiveEvent_Button) _then;

/// Create a copy of LiveEvent
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? edge = null,Object? tUs = null,Object? gesture = freezed,}) {
  return _then(LiveEvent_Button(
edge: null == edge ? _self.edge : edge // ignore: cast_nullable_to_non_nullable
as ButtonEdge,tUs: null == tUs ? _self.tUs : tUs // ignore: cast_nullable_to_non_nullable
as int,gesture: freezed == gesture ? _self.gesture : gesture // ignore: cast_nullable_to_non_nullable
as GestureDto?,
  ));
}


}

/// @nodoc


class LiveEvent_LongPressReached extends LiveEvent {
  const LiveEvent_LongPressReached(): super._();
  






@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is LiveEvent_LongPressReached);
}


@override
int get hashCode => runtimeType.hashCode;

@override
String toString() {
    return 'LiveEvent.longPressReached()';
}


}




/// @nodoc


class LiveEvent_Battery extends LiveEvent {
  const LiveEvent_Battery(this.field0): super._();
  

 final  BatteryDto field0;

/// Create a copy of LiveEvent
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$LiveEvent_BatteryCopyWith<LiveEvent_Battery> get copyWith => _$LiveEvent_BatteryCopyWithImpl<LiveEvent_Battery>(this, _$identity);



@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is LiveEvent_Battery&&(identical(other.field0, field0) || other.field0 == field0));
}


@override
int get hashCode {
    return Object.hash(runtimeType,field0);
}

@override
String toString() {
    return 'LiveEvent.battery(field0: $field0)';
}


}

/// @nodoc
abstract mixin class $LiveEvent_BatteryCopyWith<$Res> implements $LiveEventCopyWith<$Res> {
  factory $LiveEvent_BatteryCopyWith(LiveEvent_Battery value, $Res Function(LiveEvent_Battery) _then) = _$LiveEvent_BatteryCopyWithImpl;
@useResult
$Res call({
 BatteryDto field0
});




}
/// @nodoc
class _$LiveEvent_BatteryCopyWithImpl<$Res>
    implements $LiveEvent_BatteryCopyWith<$Res> {
  _$LiveEvent_BatteryCopyWithImpl(this._self, this._then);

  final LiveEvent_Battery _self;
  final $Res Function(LiveEvent_Battery) _then;

/// Create a copy of LiveEvent
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? field0 = null,}) {
  return _then(LiveEvent_Battery(
null == field0 ? _self.field0 : field0 // ignore: cast_nullable_to_non_nullable
as BatteryDto,
  ));
}


}

/// @nodoc


class LiveEvent_Diagnostics extends LiveEvent {
  const LiveEvent_Diagnostics(this.field0): super._();
  

 final  DiagnosticsDto field0;

/// Create a copy of LiveEvent
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$LiveEvent_DiagnosticsCopyWith<LiveEvent_Diagnostics> get copyWith => _$LiveEvent_DiagnosticsCopyWithImpl<LiveEvent_Diagnostics>(this, _$identity);



@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is LiveEvent_Diagnostics&&(identical(other.field0, field0) || other.field0 == field0));
}


@override
int get hashCode {
    return Object.hash(runtimeType,field0);
}

@override
String toString() {
    return 'LiveEvent.diagnostics(field0: $field0)';
}


}

/// @nodoc
abstract mixin class $LiveEvent_DiagnosticsCopyWith<$Res> implements $LiveEventCopyWith<$Res> {
  factory $LiveEvent_DiagnosticsCopyWith(LiveEvent_Diagnostics value, $Res Function(LiveEvent_Diagnostics) _then) = _$LiveEvent_DiagnosticsCopyWithImpl;
@useResult
$Res call({
 DiagnosticsDto field0
});




}
/// @nodoc
class _$LiveEvent_DiagnosticsCopyWithImpl<$Res>
    implements $LiveEvent_DiagnosticsCopyWith<$Res> {
  _$LiveEvent_DiagnosticsCopyWithImpl(this._self, this._then);

  final LiveEvent_Diagnostics _self;
  final $Res Function(LiveEvent_Diagnostics) _then;

/// Create a copy of LiveEvent
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? field0 = null,}) {
  return _then(LiveEvent_Diagnostics(
null == field0 ? _self.field0 : field0 // ignore: cast_nullable_to_non_nullable
as DiagnosticsDto,
  ));
}


}

/// @nodoc


class LiveEvent_Gap extends LiveEvent {
  const LiveEvent_Gap({required this.end, required this.startSeq, required this.endSeq}): super._();
  

/// Which end.
 final  EndId end;
/// First lost sequence number.
 final  int startSeq;
/// Last lost sequence number.
 final  int endSeq;

/// Create a copy of LiveEvent
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$LiveEvent_GapCopyWith<LiveEvent_Gap> get copyWith => _$LiveEvent_GapCopyWithImpl<LiveEvent_Gap>(this, _$identity);



@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is LiveEvent_Gap&&(identical(other.end, end) || other.end == end)&&(identical(other.startSeq, startSeq) || other.startSeq == startSeq)&&(identical(other.endSeq, endSeq) || other.endSeq == endSeq));
}


@override
int get hashCode {
    return Object.hash(runtimeType,end,startSeq,endSeq);
}

@override
String toString() {
    return 'LiveEvent.gap(end: $end, startSeq: $startSeq, endSeq: $endSeq)';
}


}

/// @nodoc
abstract mixin class $LiveEvent_GapCopyWith<$Res> implements $LiveEventCopyWith<$Res> {
  factory $LiveEvent_GapCopyWith(LiveEvent_Gap value, $Res Function(LiveEvent_Gap) _then) = _$LiveEvent_GapCopyWithImpl;
@useResult
$Res call({
 EndId end, int startSeq, int endSeq
});




}
/// @nodoc
class _$LiveEvent_GapCopyWithImpl<$Res>
    implements $LiveEvent_GapCopyWith<$Res> {
  _$LiveEvent_GapCopyWithImpl(this._self, this._then);

  final LiveEvent_Gap _self;
  final $Res Function(LiveEvent_Gap) _then;

/// Create a copy of LiveEvent
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? end = null,Object? startSeq = null,Object? endSeq = null,}) {
  return _then(LiveEvent_Gap(
end: null == end ? _self.end : end // ignore: cast_nullable_to_non_nullable
as EndId,startSeq: null == startSeq ? _self.startSeq : startSeq // ignore: cast_nullable_to_non_nullable
as int,endSeq: null == endSeq ? _self.endSeq : endSeq // ignore: cast_nullable_to_non_nullable
as int,
  ));
}


}

/// @nodoc


class LiveEvent_PowerNotice extends LiveEvent {
  const LiveEvent_PowerNotice(): super._();
  






@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is LiveEvent_PowerNotice);
}


@override
int get hashCode => runtimeType.hashCode;

@override
String toString() {
    return 'LiveEvent.powerNotice()';
}


}




/// @nodoc


class LiveEvent_DeviceInfo extends LiveEvent {
  const LiveEvent_DeviceInfo(this.field0): super._();
  

 final  DeviceInfoDto field0;

/// Create a copy of LiveEvent
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$LiveEvent_DeviceInfoCopyWith<LiveEvent_DeviceInfo> get copyWith => _$LiveEvent_DeviceInfoCopyWithImpl<LiveEvent_DeviceInfo>(this, _$identity);



@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is LiveEvent_DeviceInfo&&(identical(other.field0, field0) || other.field0 == field0));
}


@override
int get hashCode {
    return Object.hash(runtimeType,field0);
}

@override
String toString() {
    return 'LiveEvent.deviceInfo(field0: $field0)';
}


}

/// @nodoc
abstract mixin class $LiveEvent_DeviceInfoCopyWith<$Res> implements $LiveEventCopyWith<$Res> {
  factory $LiveEvent_DeviceInfoCopyWith(LiveEvent_DeviceInfo value, $Res Function(LiveEvent_DeviceInfo) _then) = _$LiveEvent_DeviceInfoCopyWithImpl;
@useResult
$Res call({
 DeviceInfoDto field0
});




}
/// @nodoc
class _$LiveEvent_DeviceInfoCopyWithImpl<$Res>
    implements $LiveEvent_DeviceInfoCopyWith<$Res> {
  _$LiveEvent_DeviceInfoCopyWithImpl(this._self, this._then);

  final LiveEvent_DeviceInfo _self;
  final $Res Function(LiveEvent_DeviceInfo) _then;

/// Create a copy of LiveEvent
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? field0 = null,}) {
  return _then(LiveEvent_DeviceInfo(
null == field0 ? _self.field0 : field0 // ignore: cast_nullable_to_non_nullable
as DeviceInfoDto,
  ));
}


}

/// @nodoc


class LiveEvent_ConfigReport extends LiveEvent {
  const LiveEvent_ConfigReport(this.field0): super._();
  

 final  ConfigReportDto field0;

/// Create a copy of LiveEvent
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$LiveEvent_ConfigReportCopyWith<LiveEvent_ConfigReport> get copyWith => _$LiveEvent_ConfigReportCopyWithImpl<LiveEvent_ConfigReport>(this, _$identity);



@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is LiveEvent_ConfigReport&&(identical(other.field0, field0) || other.field0 == field0));
}


@override
int get hashCode {
    return Object.hash(runtimeType,field0);
}

@override
String toString() {
    return 'LiveEvent.configReport(field0: $field0)';
}


}

/// @nodoc
abstract mixin class $LiveEvent_ConfigReportCopyWith<$Res> implements $LiveEventCopyWith<$Res> {
  factory $LiveEvent_ConfigReportCopyWith(LiveEvent_ConfigReport value, $Res Function(LiveEvent_ConfigReport) _then) = _$LiveEvent_ConfigReportCopyWithImpl;
@useResult
$Res call({
 ConfigReportDto field0
});




}
/// @nodoc
class _$LiveEvent_ConfigReportCopyWithImpl<$Res>
    implements $LiveEvent_ConfigReportCopyWith<$Res> {
  _$LiveEvent_ConfigReportCopyWithImpl(this._self, this._then);

  final LiveEvent_ConfigReport _self;
  final $Res Function(LiveEvent_ConfigReport) _then;

/// Create a copy of LiveEvent
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? field0 = null,}) {
  return _then(LiveEvent_ConfigReport(
null == field0 ? _self.field0 : field0 // ignore: cast_nullable_to_non_nullable
as ConfigReportDto,
  ));
}


}

/// @nodoc


class LiveEvent_BootChanged extends LiveEvent {
  const LiveEvent_BootChanged(): super._();
  






@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is LiveEvent_BootChanged);
}


@override
int get hashCode => runtimeType.hashCode;

@override
String toString() {
    return 'LiveEvent.bootChanged()';
}


}




/// @nodoc


class LiveEvent_MagDisturbed extends LiveEvent {
  const LiveEvent_MagDisturbed({required this.sinceS, required this.dUt}): super._();
  

/// Seconds since session-zero when the disturbance began.
 final  double sinceS;
/// Disagreement of the two magnetometers, µT.
 final  double dUt;

/// Create a copy of LiveEvent
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$LiveEvent_MagDisturbedCopyWith<LiveEvent_MagDisturbed> get copyWith => _$LiveEvent_MagDisturbedCopyWithImpl<LiveEvent_MagDisturbed>(this, _$identity);



@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is LiveEvent_MagDisturbed&&(identical(other.sinceS, sinceS) || other.sinceS == sinceS)&&(identical(other.dUt, dUt) || other.dUt == dUt));
}


@override
int get hashCode {
    return Object.hash(runtimeType,sinceS,dUt);
}

@override
String toString() {
    return 'LiveEvent.magDisturbed(sinceS: $sinceS, dUt: $dUt)';
}


}

/// @nodoc
abstract mixin class $LiveEvent_MagDisturbedCopyWith<$Res> implements $LiveEventCopyWith<$Res> {
  factory $LiveEvent_MagDisturbedCopyWith(LiveEvent_MagDisturbed value, $Res Function(LiveEvent_MagDisturbed) _then) = _$LiveEvent_MagDisturbedCopyWithImpl;
@useResult
$Res call({
 double sinceS, double dUt
});




}
/// @nodoc
class _$LiveEvent_MagDisturbedCopyWithImpl<$Res>
    implements $LiveEvent_MagDisturbedCopyWith<$Res> {
  _$LiveEvent_MagDisturbedCopyWithImpl(this._self, this._then);

  final LiveEvent_MagDisturbed _self;
  final $Res Function(LiveEvent_MagDisturbed) _then;

/// Create a copy of LiveEvent
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? sinceS = null,Object? dUt = null,}) {
  return _then(LiveEvent_MagDisturbed(
sinceS: null == sinceS ? _self.sinceS : sinceS // ignore: cast_nullable_to_non_nullable
as double,dUt: null == dUt ? _self.dUt : dUt // ignore: cast_nullable_to_non_nullable
as double,
  ));
}


}

/// @nodoc


class LiveEvent_MagRecovered extends LiveEvent {
  const LiveEvent_MagRecovered({required this.atS}): super._();
  

/// Seconds since session-zero.
 final  double atS;

/// Create a copy of LiveEvent
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$LiveEvent_MagRecoveredCopyWith<LiveEvent_MagRecovered> get copyWith => _$LiveEvent_MagRecoveredCopyWithImpl<LiveEvent_MagRecovered>(this, _$identity);



@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is LiveEvent_MagRecovered&&(identical(other.atS, atS) || other.atS == atS));
}


@override
int get hashCode {
    return Object.hash(runtimeType,atS);
}

@override
String toString() {
    return 'LiveEvent.magRecovered(atS: $atS)';
}


}

/// @nodoc
abstract mixin class $LiveEvent_MagRecoveredCopyWith<$Res> implements $LiveEventCopyWith<$Res> {
  factory $LiveEvent_MagRecoveredCopyWith(LiveEvent_MagRecovered value, $Res Function(LiveEvent_MagRecovered) _then) = _$LiveEvent_MagRecoveredCopyWithImpl;
@useResult
$Res call({
 double atS
});




}
/// @nodoc
class _$LiveEvent_MagRecoveredCopyWithImpl<$Res>
    implements $LiveEvent_MagRecoveredCopyWith<$Res> {
  _$LiveEvent_MagRecoveredCopyWithImpl(this._self, this._then);

  final LiveEvent_MagRecovered _self;
  final $Res Function(LiveEvent_MagRecovered) _then;

/// Create a copy of LiveEvent
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? atS = null,}) {
  return _then(LiveEvent_MagRecovered(
atS: null == atS ? _self.atS : atS // ignore: cast_nullable_to_non_nullable
as double,
  ));
}


}

/// @nodoc


class LiveEvent_DriftSuspected extends LiveEvent {
  const LiveEvent_DriftSuspected({required this.estimatedDeg}): super._();
  

/// The uncertainty bound, degrees.
 final  double estimatedDeg;

/// Create a copy of LiveEvent
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$LiveEvent_DriftSuspectedCopyWith<LiveEvent_DriftSuspected> get copyWith => _$LiveEvent_DriftSuspectedCopyWithImpl<LiveEvent_DriftSuspected>(this, _$identity);



@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is LiveEvent_DriftSuspected&&(identical(other.estimatedDeg, estimatedDeg) || other.estimatedDeg == estimatedDeg));
}


@override
int get hashCode {
    return Object.hash(runtimeType,estimatedDeg);
}

@override
String toString() {
    return 'LiveEvent.driftSuspected(estimatedDeg: $estimatedDeg)';
}


}

/// @nodoc
abstract mixin class $LiveEvent_DriftSuspectedCopyWith<$Res> implements $LiveEventCopyWith<$Res> {
  factory $LiveEvent_DriftSuspectedCopyWith(LiveEvent_DriftSuspected value, $Res Function(LiveEvent_DriftSuspected) _then) = _$LiveEvent_DriftSuspectedCopyWithImpl;
@useResult
$Res call({
 double estimatedDeg
});




}
/// @nodoc
class _$LiveEvent_DriftSuspectedCopyWithImpl<$Res>
    implements $LiveEvent_DriftSuspectedCopyWith<$Res> {
  _$LiveEvent_DriftSuspectedCopyWithImpl(this._self, this._then);

  final LiveEvent_DriftSuspected _self;
  final $Res Function(LiveEvent_DriftSuspected) _then;

/// Create a copy of LiveEvent
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? estimatedDeg = null,}) {
  return _then(LiveEvent_DriftSuspected(
estimatedDeg: null == estimatedDeg ? _self.estimatedDeg : estimatedDeg // ignore: cast_nullable_to_non_nullable
as double,
  ));
}


}

/// @nodoc


class LiveEvent_DriftCleared extends LiveEvent {
  const LiveEvent_DriftCleared(): super._();
  






@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is LiveEvent_DriftCleared);
}


@override
int get hashCode => runtimeType.hashCode;

@override
String toString() {
    return 'LiveEvent.driftCleared()';
}


}




/// @nodoc
mixin _$LiveMode {





@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is LiveMode);
}


@override
int get hashCode => runtimeType.hashCode;

@override
String toString() {
    return 'LiveMode()';
}


}

/// @nodoc
class $LiveModeCopyWith<$Res>  {
$LiveModeCopyWith(LiveMode _, $Res Function(LiveMode) __);
}


/// Adds pattern-matching-related methods to [LiveMode].
extension LiveModePatterns on LiveMode {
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

@optionalTypeArgs TResult maybeMap<TResult extends Object?>({TResult Function( LiveMode_Free value)?  free,TResult Function( LiveMode_Drill value)?  drill,required TResult orElse(),}){
final _that = this;
switch (_that) {
case LiveMode_Free() when free != null:
return free(_that);case LiveMode_Drill() when drill != null:
return drill(_that);case _:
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

@optionalTypeArgs TResult map<TResult extends Object?>({required TResult Function( LiveMode_Free value)  free,required TResult Function( LiveMode_Drill value)  drill,}){
final _that = this;
switch (_that) {
case LiveMode_Free():
return free(_that);case LiveMode_Drill():
return drill(_that);}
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

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>({TResult? Function( LiveMode_Free value)?  free,TResult? Function( LiveMode_Drill value)?  drill,}){
final _that = this;
switch (_that) {
case LiveMode_Free() when free != null:
return free(_that);case LiveMode_Drill() when drill != null:
return drill(_that);case _:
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

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>({TResult Function()?  free,TResult Function( DrillConfig field0)?  drill,required TResult orElse(),}) {final _that = this;
switch (_that) {
case LiveMode_Free() when free != null:
return free();case LiveMode_Drill() when drill != null:
return drill(_that.field0);case _:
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

@optionalTypeArgs TResult when<TResult extends Object?>({required TResult Function()  free,required TResult Function( DrillConfig field0)  drill,}) {final _that = this;
switch (_that) {
case LiveMode_Free():
return free();case LiveMode_Drill():
return drill(_that.field0);}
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

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>({TResult? Function()?  free,TResult? Function( DrillConfig field0)?  drill,}) {final _that = this;
switch (_that) {
case LiveMode_Free() when free != null:
return free();case LiveMode_Drill() when drill != null:
return drill(_that.field0);case _:
  return null;

}
}

}

/// @nodoc


class LiveMode_Free extends LiveMode {
  const LiveMode_Free(): super._();
  






@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is LiveMode_Free);
}


@override
int get hashCode => runtimeType.hashCode;

@override
String toString() {
    return 'LiveMode.free()';
}


}




/// @nodoc


class LiveMode_Drill extends LiveMode {
  const LiveMode_Drill(this.field0): super._();
  

 final  DrillConfig field0;

/// Create a copy of LiveMode
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$LiveMode_DrillCopyWith<LiveMode_Drill> get copyWith => _$LiveMode_DrillCopyWithImpl<LiveMode_Drill>(this, _$identity);



@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is LiveMode_Drill&&(identical(other.field0, field0) || other.field0 == field0));
}


@override
int get hashCode {
    return Object.hash(runtimeType,field0);
}

@override
String toString() {
    return 'LiveMode.drill(field0: $field0)';
}


}

/// @nodoc
abstract mixin class $LiveMode_DrillCopyWith<$Res> implements $LiveModeCopyWith<$Res> {
  factory $LiveMode_DrillCopyWith(LiveMode_Drill value, $Res Function(LiveMode_Drill) _then) = _$LiveMode_DrillCopyWithImpl;
@useResult
$Res call({
 DrillConfig field0
});




}
/// @nodoc
class _$LiveMode_DrillCopyWithImpl<$Res>
    implements $LiveMode_DrillCopyWith<$Res> {
  _$LiveMode_DrillCopyWithImpl(this._self, this._then);

  final LiveMode_Drill _self;
  final $Res Function(LiveMode_Drill) _then;

/// Create a copy of LiveMode
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? field0 = null,}) {
  return _then(LiveMode_Drill(
null == field0 ? _self.field0 : field0 // ignore: cast_nullable_to_non_nullable
as DrillConfig,
  ));
}


}

/// @nodoc
mixin _$TrackingState {





@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is TrackingState);
}


@override
int get hashCode => runtimeType.hashCode;

@override
String toString() {
    return 'TrackingState()';
}


}

/// @nodoc
class $TrackingStateCopyWith<$Res>  {
$TrackingStateCopyWith(TrackingState _, $Res Function(TrackingState) __);
}


/// Adds pattern-matching-related methods to [TrackingState].
extension TrackingStatePatterns on TrackingState {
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

@optionalTypeArgs TResult maybeMap<TResult extends Object?>({TResult Function( TrackingState_Ok value)?  ok,TResult Function( TrackingState_NoPose value)?  noPose,TResult Function( TrackingState_MissingEnd value)?  missingEnd,required TResult orElse(),}){
final _that = this;
switch (_that) {
case TrackingState_Ok() when ok != null:
return ok(_that);case TrackingState_NoPose() when noPose != null:
return noPose(_that);case TrackingState_MissingEnd() when missingEnd != null:
return missingEnd(_that);case _:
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

@optionalTypeArgs TResult map<TResult extends Object?>({required TResult Function( TrackingState_Ok value)  ok,required TResult Function( TrackingState_NoPose value)  noPose,required TResult Function( TrackingState_MissingEnd value)  missingEnd,}){
final _that = this;
switch (_that) {
case TrackingState_Ok():
return ok(_that);case TrackingState_NoPose():
return noPose(_that);case TrackingState_MissingEnd():
return missingEnd(_that);}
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

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>({TResult? Function( TrackingState_Ok value)?  ok,TResult? Function( TrackingState_NoPose value)?  noPose,TResult? Function( TrackingState_MissingEnd value)?  missingEnd,}){
final _that = this;
switch (_that) {
case TrackingState_Ok() when ok != null:
return ok(_that);case TrackingState_NoPose() when noPose != null:
return noPose(_that);case TrackingState_MissingEnd() when missingEnd != null:
return missingEnd(_that);case _:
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

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>({TResult Function()?  ok,TResult Function()?  noPose,TResult Function( EndId field0)?  missingEnd,required TResult orElse(),}) {final _that = this;
switch (_that) {
case TrackingState_Ok() when ok != null:
return ok();case TrackingState_NoPose() when noPose != null:
return noPose();case TrackingState_MissingEnd() when missingEnd != null:
return missingEnd(_that.field0);case _:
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

@optionalTypeArgs TResult when<TResult extends Object?>({required TResult Function()  ok,required TResult Function()  noPose,required TResult Function( EndId field0)  missingEnd,}) {final _that = this;
switch (_that) {
case TrackingState_Ok():
return ok();case TrackingState_NoPose():
return noPose();case TrackingState_MissingEnd():
return missingEnd(_that.field0);}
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

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>({TResult? Function()?  ok,TResult? Function()?  noPose,TResult? Function( EndId field0)?  missingEnd,}) {final _that = this;
switch (_that) {
case TrackingState_Ok() when ok != null:
return ok();case TrackingState_NoPose() when noPose != null:
return noPose();case TrackingState_MissingEnd() when missingEnd != null:
return missingEnd(_that.field0);case _:
  return null;

}
}

}

/// @nodoc


class TrackingState_Ok extends TrackingState {
  const TrackingState_Ok(): super._();
  






@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is TrackingState_Ok);
}


@override
int get hashCode => runtimeType.hashCode;

@override
String toString() {
    return 'TrackingState.ok()';
}


}




/// @nodoc


class TrackingState_NoPose extends TrackingState {
  const TrackingState_NoPose(): super._();
  






@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is TrackingState_NoPose);
}


@override
int get hashCode => runtimeType.hashCode;

@override
String toString() {
    return 'TrackingState.noPose()';
}


}




/// @nodoc


class TrackingState_MissingEnd extends TrackingState {
  const TrackingState_MissingEnd(this.field0): super._();
  

 final  EndId field0;

/// Create a copy of TrackingState
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$TrackingState_MissingEndCopyWith<TrackingState_MissingEnd> get copyWith => _$TrackingState_MissingEndCopyWithImpl<TrackingState_MissingEnd>(this, _$identity);



@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is TrackingState_MissingEnd&&(identical(other.field0, field0) || other.field0 == field0));
}


@override
int get hashCode {
    return Object.hash(runtimeType,field0);
}

@override
String toString() {
    return 'TrackingState.missingEnd(field0: $field0)';
}


}

/// @nodoc
abstract mixin class $TrackingState_MissingEndCopyWith<$Res> implements $TrackingStateCopyWith<$Res> {
  factory $TrackingState_MissingEndCopyWith(TrackingState_MissingEnd value, $Res Function(TrackingState_MissingEnd) _then) = _$TrackingState_MissingEndCopyWithImpl;
@useResult
$Res call({
 EndId field0
});




}
/// @nodoc
class _$TrackingState_MissingEndCopyWithImpl<$Res>
    implements $TrackingState_MissingEndCopyWith<$Res> {
  _$TrackingState_MissingEndCopyWithImpl(this._self, this._then);

  final TrackingState_MissingEnd _self;
  final $Res Function(TrackingState_MissingEnd) _then;

/// Create a copy of TrackingState
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') $Res call({Object? field0 = null,}) {
  return _then(TrackingState_MissingEnd(
null == field0 ? _self.field0 : field0 // ignore: cast_nullable_to_non_nullable
as EndId,
  ));
}


}

// dart format on
