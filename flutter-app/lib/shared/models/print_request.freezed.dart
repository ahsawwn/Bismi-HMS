// GENERATED CODE - DO NOT MODIFY BY HAND
// coverage:ignore-file
// ignore_for_file: type=lint, type=warning, deprecated_member_use, deprecated_member_use_from_same_package
// ignore_for_file: unused_element, deprecated_member_use, deprecated_member_use_from_same_package, use_function_type_syntax_for_parameters, unnecessary_const, avoid_init_to_null, invalid_override_different_default_values_named, prefer_expression_function_bodies, annotate_overrides, invalid_annotation_target, unnecessary_question_mark

part of 'print_request.dart';

// **************************************************************************
// FreezedGenerator
// **************************************************************************

// GENERATED CODE - DO NOT MODIFY BY HAND
// dart format off
T _$identity<T>(T value) => value;

/// @nodoc
mixin _$PrintRequest {

 int get id; int get visitId; PrintKind get kind; String get requestedBy; String get createdAt; String get patientName; String? get doctorName; String? get tokenLabel;
/// Create a copy of PrintRequest
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$PrintRequestCopyWith<PrintRequest> get copyWith => _$PrintRequestCopyWithImpl<PrintRequest>(this as PrintRequest, _$identity);

  /// Serializes this PrintRequest to a JSON map.
  Map<String, dynamic> toJson();


@override
bool operator ==(Object other) {
  final _this = this as PrintRequest;
  return identical(this, other) || (other.runtimeType == runtimeType&&other is PrintRequest&&(identical(other.id, _this.id) || other.id == _this.id)&&(identical(other.visitId, _this.visitId) || other.visitId == _this.visitId)&&(identical(other.kind, _this.kind) || other.kind == _this.kind)&&(identical(other.requestedBy, _this.requestedBy) || other.requestedBy == _this.requestedBy)&&(identical(other.createdAt, _this.createdAt) || other.createdAt == _this.createdAt)&&(identical(other.patientName, _this.patientName) || other.patientName == _this.patientName)&&(identical(other.doctorName, _this.doctorName) || other.doctorName == _this.doctorName)&&(identical(other.tokenLabel, _this.tokenLabel) || other.tokenLabel == _this.tokenLabel));
}

@JsonKey(includeFromJson: false, includeToJson: false)
@override
int get hashCode {
  final _this = this as PrintRequest;
  return Object.hash(runtimeType,_this.id,_this.visitId,_this.kind,_this.requestedBy,_this.createdAt,_this.patientName,_this.doctorName,_this.tokenLabel);
}

@override
String toString() {
  final _this = this as PrintRequest;
  return 'PrintRequest(id: ${_this.id}, visitId: ${_this.visitId}, kind: ${_this.kind}, requestedBy: ${_this.requestedBy}, createdAt: ${_this.createdAt}, patientName: ${_this.patientName}, doctorName: ${_this.doctorName}, tokenLabel: ${_this.tokenLabel})';
}


}

/// @nodoc
abstract mixin class $PrintRequestCopyWith<$Res>  {
  factory $PrintRequestCopyWith(PrintRequest value, $Res Function(PrintRequest) _then) = _$PrintRequestCopyWithImpl;
@useResult
$Res call({
 int id, int visitId, PrintKind kind, String requestedBy, String createdAt, String patientName, String? doctorName, String? tokenLabel
});




}
/// @nodoc
class _$PrintRequestCopyWithImpl<$Res>
    implements $PrintRequestCopyWith<$Res> {
  _$PrintRequestCopyWithImpl(this._self, this._then);

  final PrintRequest _self;
  final $Res Function(PrintRequest) _then;

/// Create a copy of PrintRequest
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') @override $Res call({Object? id = null,Object? visitId = null,Object? kind = null,Object? requestedBy = null,Object? createdAt = null,Object? patientName = null,Object? doctorName = freezed,Object? tokenLabel = freezed,}) {
  return _then(PrintRequest(
id: null == id ? _self.id : id // ignore: cast_nullable_to_non_nullable
as int,visitId: null == visitId ? _self.visitId : visitId // ignore: cast_nullable_to_non_nullable
as int,kind: null == kind ? _self.kind : kind // ignore: cast_nullable_to_non_nullable
as PrintKind,requestedBy: null == requestedBy ? _self.requestedBy : requestedBy // ignore: cast_nullable_to_non_nullable
as String,createdAt: null == createdAt ? _self.createdAt : createdAt // ignore: cast_nullable_to_non_nullable
as String,patientName: null == patientName ? _self.patientName : patientName // ignore: cast_nullable_to_non_nullable
as String,doctorName: freezed == doctorName ? _self.doctorName : doctorName // ignore: cast_nullable_to_non_nullable
as String?,tokenLabel: freezed == tokenLabel ? _self.tokenLabel : tokenLabel // ignore: cast_nullable_to_non_nullable
as String?,
  ));
}

}


/// Adds pattern-matching-related methods to [PrintRequest].
extension PrintRequestPatterns on PrintRequest {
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

@optionalTypeArgs TResult maybeMap<TResult extends Object?>(TResult Function( _PrintRequest value)?  $default,{required TResult orElse(),}){
final _that = this;
switch (_that) {
case _PrintRequest() when $default != null:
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

@optionalTypeArgs TResult map<TResult extends Object?>(TResult Function( _PrintRequest value)  $default,){
final _that = this;
switch (_that) {
case _PrintRequest():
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

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>(TResult? Function( _PrintRequest value)?  $default,){
final _that = this;
switch (_that) {
case _PrintRequest() when $default != null:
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

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>(TResult Function( int id,  int visitId,  PrintKind kind,  String requestedBy,  String createdAt,  String patientName,  String? doctorName,  String? tokenLabel)?  $default,{required TResult orElse(),}) {final _that = this;
switch (_that) {
case _PrintRequest() when $default != null:
return $default(_that.id,_that.visitId,_that.kind,_that.requestedBy,_that.createdAt,_that.patientName,_that.doctorName,_that.tokenLabel);case _:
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

@optionalTypeArgs TResult when<TResult extends Object?>(TResult Function( int id,  int visitId,  PrintKind kind,  String requestedBy,  String createdAt,  String patientName,  String? doctorName,  String? tokenLabel)  $default,) {final _that = this;
switch (_that) {
case _PrintRequest():
return $default(_that.id,_that.visitId,_that.kind,_that.requestedBy,_that.createdAt,_that.patientName,_that.doctorName,_that.tokenLabel);case _:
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

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>(TResult? Function( int id,  int visitId,  PrintKind kind,  String requestedBy,  String createdAt,  String patientName,  String? doctorName,  String? tokenLabel)?  $default,) {final _that = this;
switch (_that) {
case _PrintRequest() when $default != null:
return $default(_that.id,_that.visitId,_that.kind,_that.requestedBy,_that.createdAt,_that.patientName,_that.doctorName,_that.tokenLabel);case _:
  return null;

}
}

}

/// @nodoc
@JsonSerializable()

class _PrintRequest implements PrintRequest {
  const _PrintRequest({required this.id, required this.visitId, required this.kind, required this.requestedBy, required this.createdAt, required this.patientName, this.doctorName, this.tokenLabel});
  factory _PrintRequest.fromJson(Map<String, dynamic> json) => _$PrintRequestFromJson(json);

@override final  int id;
@override final  int visitId;
@override final  PrintKind kind;
@override final  String requestedBy;
@override final  String createdAt;
@override final  String patientName;
@override final  String? doctorName;
@override final  String? tokenLabel;

/// Create a copy of PrintRequest
/// with the given fields replaced by the non-null parameter values.
@override @JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
_$PrintRequestCopyWith<_PrintRequest> get copyWith => __$PrintRequestCopyWithImpl<_PrintRequest>(this, _$identity);

@override
Map<String, dynamic> toJson() {
  return _$PrintRequestToJson(this, );
}

@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is _PrintRequest&&(identical(other.id, id) || other.id == id)&&(identical(other.visitId, visitId) || other.visitId == visitId)&&(identical(other.kind, kind) || other.kind == kind)&&(identical(other.requestedBy, requestedBy) || other.requestedBy == requestedBy)&&(identical(other.createdAt, createdAt) || other.createdAt == createdAt)&&(identical(other.patientName, patientName) || other.patientName == patientName)&&(identical(other.doctorName, doctorName) || other.doctorName == doctorName)&&(identical(other.tokenLabel, tokenLabel) || other.tokenLabel == tokenLabel));
}

@JsonKey(includeFromJson: false, includeToJson: false)
@override
int get hashCode {
    return Object.hash(runtimeType,id,visitId,kind,requestedBy,createdAt,patientName,doctorName,tokenLabel);
}

@override
String toString() {
    return 'PrintRequest(id: $id, visitId: $visitId, kind: $kind, requestedBy: $requestedBy, createdAt: $createdAt, patientName: $patientName, doctorName: $doctorName, tokenLabel: $tokenLabel)';
}


}

/// @nodoc
abstract mixin class _$PrintRequestCopyWith<$Res> implements $PrintRequestCopyWith<$Res> {
  factory _$PrintRequestCopyWith(_PrintRequest value, $Res Function(_PrintRequest) _then) = __$PrintRequestCopyWithImpl;
@override @useResult
$Res call({
 int id, int visitId, PrintKind kind, String requestedBy, String createdAt, String patientName, String? doctorName, String? tokenLabel
});




}
/// @nodoc
class __$PrintRequestCopyWithImpl<$Res>
    implements _$PrintRequestCopyWith<$Res> {
  __$PrintRequestCopyWithImpl(this._self, this._then);

  final _PrintRequest _self;
  final $Res Function(_PrintRequest) _then;

/// Create a copy of PrintRequest
/// with the given fields replaced by the non-null parameter values.
@override @pragma('vm:prefer-inline') $Res call({Object? id = null,Object? visitId = null,Object? kind = null,Object? requestedBy = null,Object? createdAt = null,Object? patientName = null,Object? doctorName = freezed,Object? tokenLabel = freezed,}) {
  return _then(_PrintRequest(
id: null == id ? _self.id : id // ignore: cast_nullable_to_non_nullable
as int,visitId: null == visitId ? _self.visitId : visitId // ignore: cast_nullable_to_non_nullable
as int,kind: null == kind ? _self.kind : kind // ignore: cast_nullable_to_non_nullable
as PrintKind,requestedBy: null == requestedBy ? _self.requestedBy : requestedBy // ignore: cast_nullable_to_non_nullable
as String,createdAt: null == createdAt ? _self.createdAt : createdAt // ignore: cast_nullable_to_non_nullable
as String,patientName: null == patientName ? _self.patientName : patientName // ignore: cast_nullable_to_non_nullable
as String,doctorName: freezed == doctorName ? _self.doctorName : doctorName // ignore: cast_nullable_to_non_nullable
as String?,tokenLabel: freezed == tokenLabel ? _self.tokenLabel : tokenLabel // ignore: cast_nullable_to_non_nullable
as String?,
  ));
}


}

// dart format on
