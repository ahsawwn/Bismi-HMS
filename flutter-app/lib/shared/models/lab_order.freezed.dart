// GENERATED CODE - DO NOT MODIFY BY HAND
// coverage:ignore-file
// ignore_for_file: type=lint, type=warning, deprecated_member_use, deprecated_member_use_from_same_package
// ignore_for_file: unused_element, deprecated_member_use, deprecated_member_use_from_same_package, use_function_type_syntax_for_parameters, unnecessary_const, avoid_init_to_null, invalid_override_different_default_values_named, prefer_expression_function_bodies, annotate_overrides, invalid_annotation_target, unnecessary_question_mark

part of 'lab_order.dart';

// **************************************************************************
// FreezedGenerator
// **************************************************************************

// GENERATED CODE - DO NOT MODIFY BY HAND
// dart format off
T _$identity<T>(T value) => value;

/// @nodoc
mixin _$LabOrderSummary {

 int get id; int get visitId; LabStatus get status; String get orderedAt; int get testCount; String? get patientName; String? get completedAt;
/// Create a copy of LabOrderSummary
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$LabOrderSummaryCopyWith<LabOrderSummary> get copyWith => _$LabOrderSummaryCopyWithImpl<LabOrderSummary>(this as LabOrderSummary, _$identity);

  /// Serializes this LabOrderSummary to a JSON map.
  Map<String, dynamic> toJson();


@override
bool operator ==(Object other) {
  final _this = this as LabOrderSummary;
  return identical(this, other) || (other.runtimeType == runtimeType&&other is LabOrderSummary&&(identical(other.id, _this.id) || other.id == _this.id)&&(identical(other.visitId, _this.visitId) || other.visitId == _this.visitId)&&(identical(other.status, _this.status) || other.status == _this.status)&&(identical(other.orderedAt, _this.orderedAt) || other.orderedAt == _this.orderedAt)&&(identical(other.testCount, _this.testCount) || other.testCount == _this.testCount)&&(identical(other.patientName, _this.patientName) || other.patientName == _this.patientName)&&(identical(other.completedAt, _this.completedAt) || other.completedAt == _this.completedAt));
}

@JsonKey(includeFromJson: false, includeToJson: false)
@override
int get hashCode {
  final _this = this as LabOrderSummary;
  return Object.hash(runtimeType,_this.id,_this.visitId,_this.status,_this.orderedAt,_this.testCount,_this.patientName,_this.completedAt);
}

@override
String toString() {
  final _this = this as LabOrderSummary;
  return 'LabOrderSummary(id: ${_this.id}, visitId: ${_this.visitId}, status: ${_this.status}, orderedAt: ${_this.orderedAt}, testCount: ${_this.testCount}, patientName: ${_this.patientName}, completedAt: ${_this.completedAt})';
}


}

/// @nodoc
abstract mixin class $LabOrderSummaryCopyWith<$Res>  {
  factory $LabOrderSummaryCopyWith(LabOrderSummary value, $Res Function(LabOrderSummary) _then) = _$LabOrderSummaryCopyWithImpl;
@useResult
$Res call({
 int id, int visitId, LabStatus status, String orderedAt, int testCount, String? patientName, String? completedAt
});




}
/// @nodoc
class _$LabOrderSummaryCopyWithImpl<$Res>
    implements $LabOrderSummaryCopyWith<$Res> {
  _$LabOrderSummaryCopyWithImpl(this._self, this._then);

  final LabOrderSummary _self;
  final $Res Function(LabOrderSummary) _then;

/// Create a copy of LabOrderSummary
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') @override $Res call({Object? id = null,Object? visitId = null,Object? status = null,Object? orderedAt = null,Object? testCount = null,Object? patientName = freezed,Object? completedAt = freezed,}) {
  return _then(LabOrderSummary(
id: null == id ? _self.id : id // ignore: cast_nullable_to_non_nullable
as int,visitId: null == visitId ? _self.visitId : visitId // ignore: cast_nullable_to_non_nullable
as int,status: null == status ? _self.status : status // ignore: cast_nullable_to_non_nullable
as LabStatus,orderedAt: null == orderedAt ? _self.orderedAt : orderedAt // ignore: cast_nullable_to_non_nullable
as String,testCount: null == testCount ? _self.testCount : testCount // ignore: cast_nullable_to_non_nullable
as int,patientName: freezed == patientName ? _self.patientName : patientName // ignore: cast_nullable_to_non_nullable
as String?,completedAt: freezed == completedAt ? _self.completedAt : completedAt // ignore: cast_nullable_to_non_nullable
as String?,
  ));
}

}


/// Adds pattern-matching-related methods to [LabOrderSummary].
extension LabOrderSummaryPatterns on LabOrderSummary {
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

@optionalTypeArgs TResult maybeMap<TResult extends Object?>(TResult Function( _LabOrderSummary value)?  $default,{required TResult orElse(),}){
final _that = this;
switch (_that) {
case _LabOrderSummary() when $default != null:
return $default(_that);case _:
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

@optionalTypeArgs TResult map<TResult extends Object?>(TResult Function( _LabOrderSummary value)  $default,){
final _that = this;
switch (_that) {
case _LabOrderSummary():
return $default(_that);case _:
  throw StateError('Unexpected subclass');

}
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

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>(TResult? Function( _LabOrderSummary value)?  $default,){
final _that = this;
switch (_that) {
case _LabOrderSummary() when $default != null:
return $default(_that);case _:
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

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>(TResult Function( int id,  int visitId,  LabStatus status,  String orderedAt,  int testCount,  String? patientName,  String? completedAt)?  $default,{required TResult orElse(),}) {final _that = this;
switch (_that) {
case _LabOrderSummary() when $default != null:
return $default(_that.id,_that.visitId,_that.status,_that.orderedAt,_that.testCount,_that.patientName,_that.completedAt);case _:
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

@optionalTypeArgs TResult when<TResult extends Object?>(TResult Function( int id,  int visitId,  LabStatus status,  String orderedAt,  int testCount,  String? patientName,  String? completedAt)  $default,) {final _that = this;
switch (_that) {
case _LabOrderSummary():
return $default(_that.id,_that.visitId,_that.status,_that.orderedAt,_that.testCount,_that.patientName,_that.completedAt);case _:
  throw StateError('Unexpected subclass');

}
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

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>(TResult? Function( int id,  int visitId,  LabStatus status,  String orderedAt,  int testCount,  String? patientName,  String? completedAt)?  $default,) {final _that = this;
switch (_that) {
case _LabOrderSummary() when $default != null:
return $default(_that.id,_that.visitId,_that.status,_that.orderedAt,_that.testCount,_that.patientName,_that.completedAt);case _:
  return null;

}
}

}

/// @nodoc
@JsonSerializable()

class _LabOrderSummary implements LabOrderSummary {
  const _LabOrderSummary({required this.id, required this.visitId, required this.status, required this.orderedAt, required this.testCount, this.patientName, this.completedAt});
  factory _LabOrderSummary.fromJson(Map<String, dynamic> json) => _$LabOrderSummaryFromJson(json);

@override final  int id;
@override final  int visitId;
@override final  LabStatus status;
@override final  String orderedAt;
@override final  int testCount;
@override final  String? patientName;
@override final  String? completedAt;

/// Create a copy of LabOrderSummary
/// with the given fields replaced by the non-null parameter values.
@override @JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
_$LabOrderSummaryCopyWith<_LabOrderSummary> get copyWith => __$LabOrderSummaryCopyWithImpl<_LabOrderSummary>(this, _$identity);

@override
Map<String, dynamic> toJson() {
  return _$LabOrderSummaryToJson(this, );
}

@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is _LabOrderSummary&&(identical(other.id, id) || other.id == id)&&(identical(other.visitId, visitId) || other.visitId == visitId)&&(identical(other.status, status) || other.status == status)&&(identical(other.orderedAt, orderedAt) || other.orderedAt == orderedAt)&&(identical(other.testCount, testCount) || other.testCount == testCount)&&(identical(other.patientName, patientName) || other.patientName == patientName)&&(identical(other.completedAt, completedAt) || other.completedAt == completedAt));
}

@JsonKey(includeFromJson: false, includeToJson: false)
@override
int get hashCode {
    return Object.hash(runtimeType,id,visitId,status,orderedAt,testCount,patientName,completedAt);
}

@override
String toString() {
    return 'LabOrderSummary(id: $id, visitId: $visitId, status: $status, orderedAt: $orderedAt, testCount: $testCount, patientName: $patientName, completedAt: $completedAt)';
}


}

/// @nodoc
abstract mixin class _$LabOrderSummaryCopyWith<$Res> implements $LabOrderSummaryCopyWith<$Res> {
  factory _$LabOrderSummaryCopyWith(_LabOrderSummary value, $Res Function(_LabOrderSummary) _then) = __$LabOrderSummaryCopyWithImpl;
@override @useResult
$Res call({
 int id, int visitId, LabStatus status, String orderedAt, int testCount, String? patientName, String? completedAt
});




}
/// @nodoc
class __$LabOrderSummaryCopyWithImpl<$Res>
    implements _$LabOrderSummaryCopyWith<$Res> {
  __$LabOrderSummaryCopyWithImpl(this._self, this._then);

  final _LabOrderSummary _self;
  final $Res Function(_LabOrderSummary) _then;

/// Create a copy of LabOrderSummary
/// with the given fields replaced by the non-null parameter values.
@override @pragma('vm:prefer-inline') $Res call({Object? id = null,Object? visitId = null,Object? status = null,Object? orderedAt = null,Object? testCount = null,Object? patientName = freezed,Object? completedAt = freezed,}) {
  return _then(_LabOrderSummary(
id: null == id ? _self.id : id // ignore: cast_nullable_to_non_nullable
as int,visitId: null == visitId ? _self.visitId : visitId // ignore: cast_nullable_to_non_nullable
as int,status: null == status ? _self.status : status // ignore: cast_nullable_to_non_nullable
as LabStatus,orderedAt: null == orderedAt ? _self.orderedAt : orderedAt // ignore: cast_nullable_to_non_nullable
as String,testCount: null == testCount ? _self.testCount : testCount // ignore: cast_nullable_to_non_nullable
as int,patientName: freezed == patientName ? _self.patientName : patientName // ignore: cast_nullable_to_non_nullable
as String?,completedAt: freezed == completedAt ? _self.completedAt : completedAt // ignore: cast_nullable_to_non_nullable
as String?,
  ));
}


}

// dart format on
