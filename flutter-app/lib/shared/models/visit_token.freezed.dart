// GENERATED CODE - DO NOT MODIFY BY HAND
// coverage:ignore-file
// ignore_for_file: type=lint, type=warning, deprecated_member_use, deprecated_member_use_from_same_package
// ignore_for_file: unused_element, deprecated_member_use, deprecated_member_use_from_same_package, use_function_type_syntax_for_parameters, unnecessary_const, avoid_init_to_null, invalid_override_different_default_values_named, prefer_expression_function_bodies, annotate_overrides, invalid_annotation_target, unnecessary_question_mark

part of 'visit_token.dart';

// **************************************************************************
// FreezedGenerator
// **************************************************************************

// GENERATED CODE - DO NOT MODIFY BY HAND
// dart format off
T _$identity<T>(T value) => value;

/// @nodoc
mixin _$VisitToken {

 int get id; int get visitId; String get patientName; String get tokenLabel; TokenStatus get status; String get createdAt; String? get calledAt;
/// Create a copy of VisitToken
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$VisitTokenCopyWith<VisitToken> get copyWith => _$VisitTokenCopyWithImpl<VisitToken>(this as VisitToken, _$identity);

  /// Serializes this VisitToken to a JSON map.
  Map<String, dynamic> toJson();


@override
bool operator ==(Object other) {
  final _this = this as VisitToken;
  return identical(this, other) || (other.runtimeType == runtimeType&&other is VisitToken&&(identical(other.id, _this.id) || other.id == _this.id)&&(identical(other.visitId, _this.visitId) || other.visitId == _this.visitId)&&(identical(other.patientName, _this.patientName) || other.patientName == _this.patientName)&&(identical(other.tokenLabel, _this.tokenLabel) || other.tokenLabel == _this.tokenLabel)&&(identical(other.status, _this.status) || other.status == _this.status)&&(identical(other.createdAt, _this.createdAt) || other.createdAt == _this.createdAt)&&(identical(other.calledAt, _this.calledAt) || other.calledAt == _this.calledAt));
}

@JsonKey(includeFromJson: false, includeToJson: false)
@override
int get hashCode {
  final _this = this as VisitToken;
  return Object.hash(runtimeType,_this.id,_this.visitId,_this.patientName,_this.tokenLabel,_this.status,_this.createdAt,_this.calledAt);
}

@override
String toString() {
  final _this = this as VisitToken;
  return 'VisitToken(id: ${_this.id}, visitId: ${_this.visitId}, patientName: ${_this.patientName}, tokenLabel: ${_this.tokenLabel}, status: ${_this.status}, createdAt: ${_this.createdAt}, calledAt: ${_this.calledAt})';
}


}

/// @nodoc
abstract mixin class $VisitTokenCopyWith<$Res>  {
  factory $VisitTokenCopyWith(VisitToken value, $Res Function(VisitToken) _then) = _$VisitTokenCopyWithImpl;
@useResult
$Res call({
 int id, int visitId, String patientName, String tokenLabel, TokenStatus status, String createdAt, String? calledAt
});




}
/// @nodoc
class _$VisitTokenCopyWithImpl<$Res>
    implements $VisitTokenCopyWith<$Res> {
  _$VisitTokenCopyWithImpl(this._self, this._then);

  final VisitToken _self;
  final $Res Function(VisitToken) _then;

/// Create a copy of VisitToken
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') @override $Res call({Object? id = null,Object? visitId = null,Object? patientName = null,Object? tokenLabel = null,Object? status = null,Object? createdAt = null,Object? calledAt = freezed,}) {
  return _then(VisitToken(
id: null == id ? _self.id : id // ignore: cast_nullable_to_non_nullable
as int,visitId: null == visitId ? _self.visitId : visitId // ignore: cast_nullable_to_non_nullable
as int,patientName: null == patientName ? _self.patientName : patientName // ignore: cast_nullable_to_non_nullable
as String,tokenLabel: null == tokenLabel ? _self.tokenLabel : tokenLabel // ignore: cast_nullable_to_non_nullable
as String,status: null == status ? _self.status : status // ignore: cast_nullable_to_non_nullable
as TokenStatus,createdAt: null == createdAt ? _self.createdAt : createdAt // ignore: cast_nullable_to_non_nullable
as String,calledAt: freezed == calledAt ? _self.calledAt : calledAt // ignore: cast_nullable_to_non_nullable
as String?,
  ));
}

}


/// Adds pattern-matching-related methods to [VisitToken].
extension VisitTokenPatterns on VisitToken {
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

@optionalTypeArgs TResult maybeMap<TResult extends Object?>(TResult Function( _VisitToken value)?  $default,{required TResult orElse(),}){
final _that = this;
switch (_that) {
case _VisitToken() when $default != null:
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

@optionalTypeArgs TResult map<TResult extends Object?>(TResult Function( _VisitToken value)  $default,){
final _that = this;
switch (_that) {
case _VisitToken():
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

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>(TResult? Function( _VisitToken value)?  $default,){
final _that = this;
switch (_that) {
case _VisitToken() when $default != null:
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

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>(TResult Function( int id,  int visitId,  String patientName,  String tokenLabel,  TokenStatus status,  String createdAt,  String? calledAt)?  $default,{required TResult orElse(),}) {final _that = this;
switch (_that) {
case _VisitToken() when $default != null:
return $default(_that.id,_that.visitId,_that.patientName,_that.tokenLabel,_that.status,_that.createdAt,_that.calledAt);case _:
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

@optionalTypeArgs TResult when<TResult extends Object?>(TResult Function( int id,  int visitId,  String patientName,  String tokenLabel,  TokenStatus status,  String createdAt,  String? calledAt)  $default,) {final _that = this;
switch (_that) {
case _VisitToken():
return $default(_that.id,_that.visitId,_that.patientName,_that.tokenLabel,_that.status,_that.createdAt,_that.calledAt);case _:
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

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>(TResult? Function( int id,  int visitId,  String patientName,  String tokenLabel,  TokenStatus status,  String createdAt,  String? calledAt)?  $default,) {final _that = this;
switch (_that) {
case _VisitToken() when $default != null:
return $default(_that.id,_that.visitId,_that.patientName,_that.tokenLabel,_that.status,_that.createdAt,_that.calledAt);case _:
  return null;

}
}

}

/// @nodoc
@JsonSerializable()

class _VisitToken implements VisitToken {
  const _VisitToken({required this.id, required this.visitId, required this.patientName, required this.tokenLabel, required this.status, required this.createdAt, this.calledAt});
  factory _VisitToken.fromJson(Map<String, dynamic> json) => _$VisitTokenFromJson(json);

@override final  int id;
@override final  int visitId;
@override final  String patientName;
@override final  String tokenLabel;
@override final  TokenStatus status;
@override final  String createdAt;
@override final  String? calledAt;

/// Create a copy of VisitToken
/// with the given fields replaced by the non-null parameter values.
@override @JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
_$VisitTokenCopyWith<_VisitToken> get copyWith => __$VisitTokenCopyWithImpl<_VisitToken>(this, _$identity);

@override
Map<String, dynamic> toJson() {
  return _$VisitTokenToJson(this, );
}

@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is _VisitToken&&(identical(other.id, id) || other.id == id)&&(identical(other.visitId, visitId) || other.visitId == visitId)&&(identical(other.patientName, patientName) || other.patientName == patientName)&&(identical(other.tokenLabel, tokenLabel) || other.tokenLabel == tokenLabel)&&(identical(other.status, status) || other.status == status)&&(identical(other.createdAt, createdAt) || other.createdAt == createdAt)&&(identical(other.calledAt, calledAt) || other.calledAt == calledAt));
}

@JsonKey(includeFromJson: false, includeToJson: false)
@override
int get hashCode {
    return Object.hash(runtimeType,id,visitId,patientName,tokenLabel,status,createdAt,calledAt);
}

@override
String toString() {
    return 'VisitToken(id: $id, visitId: $visitId, patientName: $patientName, tokenLabel: $tokenLabel, status: $status, createdAt: $createdAt, calledAt: $calledAt)';
}


}

/// @nodoc
abstract mixin class _$VisitTokenCopyWith<$Res> implements $VisitTokenCopyWith<$Res> {
  factory _$VisitTokenCopyWith(_VisitToken value, $Res Function(_VisitToken) _then) = __$VisitTokenCopyWithImpl;
@override @useResult
$Res call({
 int id, int visitId, String patientName, String tokenLabel, TokenStatus status, String createdAt, String? calledAt
});




}
/// @nodoc
class __$VisitTokenCopyWithImpl<$Res>
    implements _$VisitTokenCopyWith<$Res> {
  __$VisitTokenCopyWithImpl(this._self, this._then);

  final _VisitToken _self;
  final $Res Function(_VisitToken) _then;

/// Create a copy of VisitToken
/// with the given fields replaced by the non-null parameter values.
@override @pragma('vm:prefer-inline') $Res call({Object? id = null,Object? visitId = null,Object? patientName = null,Object? tokenLabel = null,Object? status = null,Object? createdAt = null,Object? calledAt = freezed,}) {
  return _then(_VisitToken(
id: null == id ? _self.id : id // ignore: cast_nullable_to_non_nullable
as int,visitId: null == visitId ? _self.visitId : visitId // ignore: cast_nullable_to_non_nullable
as int,patientName: null == patientName ? _self.patientName : patientName // ignore: cast_nullable_to_non_nullable
as String,tokenLabel: null == tokenLabel ? _self.tokenLabel : tokenLabel // ignore: cast_nullable_to_non_nullable
as String,status: null == status ? _self.status : status // ignore: cast_nullable_to_non_nullable
as TokenStatus,createdAt: null == createdAt ? _self.createdAt : createdAt // ignore: cast_nullable_to_non_nullable
as String,calledAt: freezed == calledAt ? _self.calledAt : calledAt // ignore: cast_nullable_to_non_nullable
as String?,
  ));
}


}


/// @nodoc
mixin _$QueueGroup {

 int get doctorId; String get doctorName; List<VisitToken> get waiting; VisitToken? get inConsult;/// Seen today, newest first as the server sends them.
 List<VisitToken> get recentlyDone;
/// Create a copy of QueueGroup
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$QueueGroupCopyWith<QueueGroup> get copyWith => _$QueueGroupCopyWithImpl<QueueGroup>(this as QueueGroup, _$identity);

  /// Serializes this QueueGroup to a JSON map.
  Map<String, dynamic> toJson();


@override
bool operator ==(Object other) {
  final _this = this as QueueGroup;
  return identical(this, other) || (other.runtimeType == runtimeType&&other is QueueGroup&&(identical(other.doctorId, _this.doctorId) || other.doctorId == _this.doctorId)&&(identical(other.doctorName, _this.doctorName) || other.doctorName == _this.doctorName)&&const DeepCollectionEquality().equals(other.waiting, _this.waiting)&&(identical(other.inConsult, _this.inConsult) || other.inConsult == _this.inConsult)&&const DeepCollectionEquality().equals(other.recentlyDone, _this.recentlyDone));
}

@JsonKey(includeFromJson: false, includeToJson: false)
@override
int get hashCode {
  final _this = this as QueueGroup;
  return Object.hash(runtimeType,_this.doctorId,_this.doctorName,const DeepCollectionEquality().hash(_this.waiting),_this.inConsult,const DeepCollectionEquality().hash(_this.recentlyDone));
}

@override
String toString() {
  final _this = this as QueueGroup;
  return 'QueueGroup(doctorId: ${_this.doctorId}, doctorName: ${_this.doctorName}, waiting: ${_this.waiting}, inConsult: ${_this.inConsult}, recentlyDone: ${_this.recentlyDone})';
}


}

/// @nodoc
abstract mixin class $QueueGroupCopyWith<$Res>  {
  factory $QueueGroupCopyWith(QueueGroup value, $Res Function(QueueGroup) _then) = _$QueueGroupCopyWithImpl;
@useResult
$Res call({
 int doctorId, String doctorName, List<VisitToken> waiting, VisitToken? inConsult, List<VisitToken> recentlyDone
});


$VisitTokenCopyWith<$Res>? get inConsult;

}
/// @nodoc
class _$QueueGroupCopyWithImpl<$Res>
    implements $QueueGroupCopyWith<$Res> {
  _$QueueGroupCopyWithImpl(this._self, this._then);

  final QueueGroup _self;
  final $Res Function(QueueGroup) _then;

/// Create a copy of QueueGroup
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') @override $Res call({Object? doctorId = null,Object? doctorName = null,Object? waiting = null,Object? inConsult = freezed,Object? recentlyDone = null,}) {
  return _then(QueueGroup(
doctorId: null == doctorId ? _self.doctorId : doctorId // ignore: cast_nullable_to_non_nullable
as int,doctorName: null == doctorName ? _self.doctorName : doctorName // ignore: cast_nullable_to_non_nullable
as String,waiting: null == waiting ? _self.waiting : waiting // ignore: cast_nullable_to_non_nullable
as List<VisitToken>,inConsult: freezed == inConsult ? _self.inConsult : inConsult // ignore: cast_nullable_to_non_nullable
as VisitToken?,recentlyDone: null == recentlyDone ? _self.recentlyDone : recentlyDone // ignore: cast_nullable_to_non_nullable
as List<VisitToken>,
  ));
}
/// Create a copy of QueueGroup
/// with the given fields replaced by the non-null parameter values.
@override
@pragma('vm:prefer-inline')
$VisitTokenCopyWith<$Res>? get inConsult {
    if (_self.inConsult == null) {
    return null;
  }

  return $VisitTokenCopyWith<$Res>(_self.inConsult!, (value) {
    return _then(_self.copyWith(inConsult: value));
  });
}
}


/// Adds pattern-matching-related methods to [QueueGroup].
extension QueueGroupPatterns on QueueGroup {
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

@optionalTypeArgs TResult maybeMap<TResult extends Object?>(TResult Function( _QueueGroup value)?  $default,{required TResult orElse(),}){
final _that = this;
switch (_that) {
case _QueueGroup() when $default != null:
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

@optionalTypeArgs TResult map<TResult extends Object?>(TResult Function( _QueueGroup value)  $default,){
final _that = this;
switch (_that) {
case _QueueGroup():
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

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>(TResult? Function( _QueueGroup value)?  $default,){
final _that = this;
switch (_that) {
case _QueueGroup() when $default != null:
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

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>(TResult Function( int doctorId,  String doctorName,  List<VisitToken> waiting,  VisitToken? inConsult,  List<VisitToken> recentlyDone)?  $default,{required TResult orElse(),}) {final _that = this;
switch (_that) {
case _QueueGroup() when $default != null:
return $default(_that.doctorId,_that.doctorName,_that.waiting,_that.inConsult,_that.recentlyDone);case _:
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

@optionalTypeArgs TResult when<TResult extends Object?>(TResult Function( int doctorId,  String doctorName,  List<VisitToken> waiting,  VisitToken? inConsult,  List<VisitToken> recentlyDone)  $default,) {final _that = this;
switch (_that) {
case _QueueGroup():
return $default(_that.doctorId,_that.doctorName,_that.waiting,_that.inConsult,_that.recentlyDone);case _:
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

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>(TResult? Function( int doctorId,  String doctorName,  List<VisitToken> waiting,  VisitToken? inConsult,  List<VisitToken> recentlyDone)?  $default,) {final _that = this;
switch (_that) {
case _QueueGroup() when $default != null:
return $default(_that.doctorId,_that.doctorName,_that.waiting,_that.inConsult,_that.recentlyDone);case _:
  return null;

}
}

}

/// @nodoc
@JsonSerializable()

class _QueueGroup implements QueueGroup {
  const _QueueGroup({required this.doctorId, required this.doctorName, required  List<VisitToken> waiting, this.inConsult,  List<VisitToken> recentlyDone = const <VisitToken>[]}): _waiting = waiting,_recentlyDone = recentlyDone;
  factory _QueueGroup.fromJson(Map<String, dynamic> json) => _$QueueGroupFromJson(json);

@override final  int doctorId;
@override final  String doctorName;
 final  List<VisitToken> _waiting;
@override List<VisitToken> get waiting {
  if (_waiting is EqualUnmodifiableListView) return _waiting;
  // ignore: implicit_dynamic_type
  return EqualUnmodifiableListView(_waiting);
}

@override final  VisitToken? inConsult;
/// Seen today, newest first as the server sends them.
 final  List<VisitToken> _recentlyDone;
/// Seen today, newest first as the server sends them.
@override@JsonKey() List<VisitToken> get recentlyDone {
  if (_recentlyDone is EqualUnmodifiableListView) return _recentlyDone;
  // ignore: implicit_dynamic_type
  return EqualUnmodifiableListView(_recentlyDone);
}


/// Create a copy of QueueGroup
/// with the given fields replaced by the non-null parameter values.
@override @JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
_$QueueGroupCopyWith<_QueueGroup> get copyWith => __$QueueGroupCopyWithImpl<_QueueGroup>(this, _$identity);

@override
Map<String, dynamic> toJson() {
  return _$QueueGroupToJson(this, );
}

@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is _QueueGroup&&(identical(other.doctorId, doctorId) || other.doctorId == doctorId)&&(identical(other.doctorName, doctorName) || other.doctorName == doctorName)&&const DeepCollectionEquality().equals(other.waiting, _waiting)&&(identical(other.inConsult, inConsult) || other.inConsult == inConsult)&&const DeepCollectionEquality().equals(other.recentlyDone, _recentlyDone));
}

@JsonKey(includeFromJson: false, includeToJson: false)
@override
int get hashCode {
    return Object.hash(runtimeType,doctorId,doctorName,const DeepCollectionEquality().hash(_waiting),inConsult,const DeepCollectionEquality().hash(_recentlyDone));
}

@override
String toString() {
    return 'QueueGroup(doctorId: $doctorId, doctorName: $doctorName, waiting: $waiting, inConsult: $inConsult, recentlyDone: $recentlyDone)';
}


}

/// @nodoc
abstract mixin class _$QueueGroupCopyWith<$Res> implements $QueueGroupCopyWith<$Res> {
  factory _$QueueGroupCopyWith(_QueueGroup value, $Res Function(_QueueGroup) _then) = __$QueueGroupCopyWithImpl;
@override @useResult
$Res call({
 int doctorId, String doctorName, List<VisitToken> waiting, VisitToken? inConsult, List<VisitToken> recentlyDone
});


@override $VisitTokenCopyWith<$Res>? get inConsult;

}
/// @nodoc
class __$QueueGroupCopyWithImpl<$Res>
    implements _$QueueGroupCopyWith<$Res> {
  __$QueueGroupCopyWithImpl(this._self, this._then);

  final _QueueGroup _self;
  final $Res Function(_QueueGroup) _then;

/// Create a copy of QueueGroup
/// with the given fields replaced by the non-null parameter values.
@override @pragma('vm:prefer-inline') $Res call({Object? doctorId = null,Object? doctorName = null,Object? waiting = null,Object? inConsult = freezed,Object? recentlyDone = null,}) {
  return _then(_QueueGroup(
doctorId: null == doctorId ? _self.doctorId : doctorId // ignore: cast_nullable_to_non_nullable
as int,doctorName: null == doctorName ? _self.doctorName : doctorName // ignore: cast_nullable_to_non_nullable
as String,waiting: null == waiting ? _self._waiting : waiting // ignore: cast_nullable_to_non_nullable
as List<VisitToken>,inConsult: freezed == inConsult ? _self.inConsult : inConsult // ignore: cast_nullable_to_non_nullable
as VisitToken?,recentlyDone: null == recentlyDone ? _self._recentlyDone : recentlyDone // ignore: cast_nullable_to_non_nullable
as List<VisitToken>,
  ));
}

/// Create a copy of QueueGroup
/// with the given fields replaced by the non-null parameter values.
@override
@pragma('vm:prefer-inline')
$VisitTokenCopyWith<$Res>? get inConsult {
    if (_self.inConsult == null) {
    return null;
  }

  return $VisitTokenCopyWith<$Res>(_self.inConsult!, (value) {
    return _then(_self.copyWith(inConsult: value));
  });
}
}

// dart format on
