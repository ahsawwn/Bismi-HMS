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

 int get id; int get visitId; LabStatus get status; String get orderedAt; int get testCount; String? get patientName; String? get doctorName; String? get tokenLabel; String? get completedAt;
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
  return identical(this, other) || (other.runtimeType == runtimeType&&other is LabOrderSummary&&(identical(other.id, _this.id) || other.id == _this.id)&&(identical(other.visitId, _this.visitId) || other.visitId == _this.visitId)&&(identical(other.status, _this.status) || other.status == _this.status)&&(identical(other.orderedAt, _this.orderedAt) || other.orderedAt == _this.orderedAt)&&(identical(other.testCount, _this.testCount) || other.testCount == _this.testCount)&&(identical(other.patientName, _this.patientName) || other.patientName == _this.patientName)&&(identical(other.doctorName, _this.doctorName) || other.doctorName == _this.doctorName)&&(identical(other.tokenLabel, _this.tokenLabel) || other.tokenLabel == _this.tokenLabel)&&(identical(other.completedAt, _this.completedAt) || other.completedAt == _this.completedAt));
}

@JsonKey(includeFromJson: false, includeToJson: false)
@override
int get hashCode {
  final _this = this as LabOrderSummary;
  return Object.hash(runtimeType,_this.id,_this.visitId,_this.status,_this.orderedAt,_this.testCount,_this.patientName,_this.doctorName,_this.tokenLabel,_this.completedAt);
}

@override
String toString() {
  final _this = this as LabOrderSummary;
  return 'LabOrderSummary(id: ${_this.id}, visitId: ${_this.visitId}, status: ${_this.status}, orderedAt: ${_this.orderedAt}, testCount: ${_this.testCount}, patientName: ${_this.patientName}, doctorName: ${_this.doctorName}, tokenLabel: ${_this.tokenLabel}, completedAt: ${_this.completedAt})';
}


}

/// @nodoc
abstract mixin class $LabOrderSummaryCopyWith<$Res>  {
  factory $LabOrderSummaryCopyWith(LabOrderSummary value, $Res Function(LabOrderSummary) _then) = _$LabOrderSummaryCopyWithImpl;
@useResult
$Res call({
 int id, int visitId, LabStatus status, String orderedAt, int testCount, String? patientName, String? doctorName, String? tokenLabel, String? completedAt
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
@pragma('vm:prefer-inline') @override $Res call({Object? id = null,Object? visitId = null,Object? status = null,Object? orderedAt = null,Object? testCount = null,Object? patientName = freezed,Object? doctorName = freezed,Object? tokenLabel = freezed,Object? completedAt = freezed,}) {
  return _then(LabOrderSummary(
id: null == id ? _self.id : id // ignore: cast_nullable_to_non_nullable
as int,visitId: null == visitId ? _self.visitId : visitId // ignore: cast_nullable_to_non_nullable
as int,status: null == status ? _self.status : status // ignore: cast_nullable_to_non_nullable
as LabStatus,orderedAt: null == orderedAt ? _self.orderedAt : orderedAt // ignore: cast_nullable_to_non_nullable
as String,testCount: null == testCount ? _self.testCount : testCount // ignore: cast_nullable_to_non_nullable
as int,patientName: freezed == patientName ? _self.patientName : patientName // ignore: cast_nullable_to_non_nullable
as String?,doctorName: freezed == doctorName ? _self.doctorName : doctorName // ignore: cast_nullable_to_non_nullable
as String?,tokenLabel: freezed == tokenLabel ? _self.tokenLabel : tokenLabel // ignore: cast_nullable_to_non_nullable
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

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>(TResult Function( int id,  int visitId,  LabStatus status,  String orderedAt,  int testCount,  String? patientName,  String? doctorName,  String? tokenLabel,  String? completedAt)?  $default,{required TResult orElse(),}) {final _that = this;
switch (_that) {
case _LabOrderSummary() when $default != null:
return $default(_that.id,_that.visitId,_that.status,_that.orderedAt,_that.testCount,_that.patientName,_that.doctorName,_that.tokenLabel,_that.completedAt);case _:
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

@optionalTypeArgs TResult when<TResult extends Object?>(TResult Function( int id,  int visitId,  LabStatus status,  String orderedAt,  int testCount,  String? patientName,  String? doctorName,  String? tokenLabel,  String? completedAt)  $default,) {final _that = this;
switch (_that) {
case _LabOrderSummary():
return $default(_that.id,_that.visitId,_that.status,_that.orderedAt,_that.testCount,_that.patientName,_that.doctorName,_that.tokenLabel,_that.completedAt);case _:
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

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>(TResult? Function( int id,  int visitId,  LabStatus status,  String orderedAt,  int testCount,  String? patientName,  String? doctorName,  String? tokenLabel,  String? completedAt)?  $default,) {final _that = this;
switch (_that) {
case _LabOrderSummary() when $default != null:
return $default(_that.id,_that.visitId,_that.status,_that.orderedAt,_that.testCount,_that.patientName,_that.doctorName,_that.tokenLabel,_that.completedAt);case _:
  return null;

}
}

}

/// @nodoc
@JsonSerializable()

class _LabOrderSummary implements LabOrderSummary {
  const _LabOrderSummary({required this.id, required this.visitId, required this.status, required this.orderedAt, required this.testCount, this.patientName, this.doctorName, this.tokenLabel, this.completedAt});
  factory _LabOrderSummary.fromJson(Map<String, dynamic> json) => _$LabOrderSummaryFromJson(json);

@override final  int id;
@override final  int visitId;
@override final  LabStatus status;
@override final  String orderedAt;
@override final  int testCount;
@override final  String? patientName;
@override final  String? doctorName;
@override final  String? tokenLabel;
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
    return identical(this, other) || (other.runtimeType == runtimeType&&other is _LabOrderSummary&&(identical(other.id, id) || other.id == id)&&(identical(other.visitId, visitId) || other.visitId == visitId)&&(identical(other.status, status) || other.status == status)&&(identical(other.orderedAt, orderedAt) || other.orderedAt == orderedAt)&&(identical(other.testCount, testCount) || other.testCount == testCount)&&(identical(other.patientName, patientName) || other.patientName == patientName)&&(identical(other.doctorName, doctorName) || other.doctorName == doctorName)&&(identical(other.tokenLabel, tokenLabel) || other.tokenLabel == tokenLabel)&&(identical(other.completedAt, completedAt) || other.completedAt == completedAt));
}

@JsonKey(includeFromJson: false, includeToJson: false)
@override
int get hashCode {
    return Object.hash(runtimeType,id,visitId,status,orderedAt,testCount,patientName,doctorName,tokenLabel,completedAt);
}

@override
String toString() {
    return 'LabOrderSummary(id: $id, visitId: $visitId, status: $status, orderedAt: $orderedAt, testCount: $testCount, patientName: $patientName, doctorName: $doctorName, tokenLabel: $tokenLabel, completedAt: $completedAt)';
}


}

/// @nodoc
abstract mixin class _$LabOrderSummaryCopyWith<$Res> implements $LabOrderSummaryCopyWith<$Res> {
  factory _$LabOrderSummaryCopyWith(_LabOrderSummary value, $Res Function(_LabOrderSummary) _then) = __$LabOrderSummaryCopyWithImpl;
@override @useResult
$Res call({
 int id, int visitId, LabStatus status, String orderedAt, int testCount, String? patientName, String? doctorName, String? tokenLabel, String? completedAt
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
@override @pragma('vm:prefer-inline') $Res call({Object? id = null,Object? visitId = null,Object? status = null,Object? orderedAt = null,Object? testCount = null,Object? patientName = freezed,Object? doctorName = freezed,Object? tokenLabel = freezed,Object? completedAt = freezed,}) {
  return _then(_LabOrderSummary(
id: null == id ? _self.id : id // ignore: cast_nullable_to_non_nullable
as int,visitId: null == visitId ? _self.visitId : visitId // ignore: cast_nullable_to_non_nullable
as int,status: null == status ? _self.status : status // ignore: cast_nullable_to_non_nullable
as LabStatus,orderedAt: null == orderedAt ? _self.orderedAt : orderedAt // ignore: cast_nullable_to_non_nullable
as String,testCount: null == testCount ? _self.testCount : testCount // ignore: cast_nullable_to_non_nullable
as int,patientName: freezed == patientName ? _self.patientName : patientName // ignore: cast_nullable_to_non_nullable
as String?,doctorName: freezed == doctorName ? _self.doctorName : doctorName // ignore: cast_nullable_to_non_nullable
as String?,tokenLabel: freezed == tokenLabel ? _self.tokenLabel : tokenLabel // ignore: cast_nullable_to_non_nullable
as String?,completedAt: freezed == completedAt ? _self.completedAt : completedAt // ignore: cast_nullable_to_non_nullable
as String?,
  ));
}


}


/// @nodoc
mixin _$LabOrder {

 int get id; int get visitId; LabStatus get status; String get orderedAt; List<LabItem> get items; int? get patientId; String? get patientName; String? get doctorName; String? get tokenLabel; String? get completedAt; String? get notes;
/// Create a copy of LabOrder
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$LabOrderCopyWith<LabOrder> get copyWith => _$LabOrderCopyWithImpl<LabOrder>(this as LabOrder, _$identity);

  /// Serializes this LabOrder to a JSON map.
  Map<String, dynamic> toJson();


@override
bool operator ==(Object other) {
  final _this = this as LabOrder;
  return identical(this, other) || (other.runtimeType == runtimeType&&other is LabOrder&&(identical(other.id, _this.id) || other.id == _this.id)&&(identical(other.visitId, _this.visitId) || other.visitId == _this.visitId)&&(identical(other.status, _this.status) || other.status == _this.status)&&(identical(other.orderedAt, _this.orderedAt) || other.orderedAt == _this.orderedAt)&&const DeepCollectionEquality().equals(other.items, _this.items)&&(identical(other.patientId, _this.patientId) || other.patientId == _this.patientId)&&(identical(other.patientName, _this.patientName) || other.patientName == _this.patientName)&&(identical(other.doctorName, _this.doctorName) || other.doctorName == _this.doctorName)&&(identical(other.tokenLabel, _this.tokenLabel) || other.tokenLabel == _this.tokenLabel)&&(identical(other.completedAt, _this.completedAt) || other.completedAt == _this.completedAt)&&(identical(other.notes, _this.notes) || other.notes == _this.notes));
}

@JsonKey(includeFromJson: false, includeToJson: false)
@override
int get hashCode {
  final _this = this as LabOrder;
  return Object.hash(runtimeType,_this.id,_this.visitId,_this.status,_this.orderedAt,const DeepCollectionEquality().hash(_this.items),_this.patientId,_this.patientName,_this.doctorName,_this.tokenLabel,_this.completedAt,_this.notes);
}

@override
String toString() {
  final _this = this as LabOrder;
  return 'LabOrder(id: ${_this.id}, visitId: ${_this.visitId}, status: ${_this.status}, orderedAt: ${_this.orderedAt}, items: ${_this.items}, patientId: ${_this.patientId}, patientName: ${_this.patientName}, doctorName: ${_this.doctorName}, tokenLabel: ${_this.tokenLabel}, completedAt: ${_this.completedAt}, notes: ${_this.notes})';
}


}

/// @nodoc
abstract mixin class $LabOrderCopyWith<$Res>  {
  factory $LabOrderCopyWith(LabOrder value, $Res Function(LabOrder) _then) = _$LabOrderCopyWithImpl;
@useResult
$Res call({
 int id, int visitId, LabStatus status, String orderedAt, List<LabItem> items, int? patientId, String? patientName, String? doctorName, String? tokenLabel, String? completedAt, String? notes
});




}
/// @nodoc
class _$LabOrderCopyWithImpl<$Res>
    implements $LabOrderCopyWith<$Res> {
  _$LabOrderCopyWithImpl(this._self, this._then);

  final LabOrder _self;
  final $Res Function(LabOrder) _then;

/// Create a copy of LabOrder
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') @override $Res call({Object? id = null,Object? visitId = null,Object? status = null,Object? orderedAt = null,Object? items = null,Object? patientId = freezed,Object? patientName = freezed,Object? doctorName = freezed,Object? tokenLabel = freezed,Object? completedAt = freezed,Object? notes = freezed,}) {
  return _then(LabOrder(
id: null == id ? _self.id : id // ignore: cast_nullable_to_non_nullable
as int,visitId: null == visitId ? _self.visitId : visitId // ignore: cast_nullable_to_non_nullable
as int,status: null == status ? _self.status : status // ignore: cast_nullable_to_non_nullable
as LabStatus,orderedAt: null == orderedAt ? _self.orderedAt : orderedAt // ignore: cast_nullable_to_non_nullable
as String,items: null == items ? _self.items : items // ignore: cast_nullable_to_non_nullable
as List<LabItem>,patientId: freezed == patientId ? _self.patientId : patientId // ignore: cast_nullable_to_non_nullable
as int?,patientName: freezed == patientName ? _self.patientName : patientName // ignore: cast_nullable_to_non_nullable
as String?,doctorName: freezed == doctorName ? _self.doctorName : doctorName // ignore: cast_nullable_to_non_nullable
as String?,tokenLabel: freezed == tokenLabel ? _self.tokenLabel : tokenLabel // ignore: cast_nullable_to_non_nullable
as String?,completedAt: freezed == completedAt ? _self.completedAt : completedAt // ignore: cast_nullable_to_non_nullable
as String?,notes: freezed == notes ? _self.notes : notes // ignore: cast_nullable_to_non_nullable
as String?,
  ));
}

}


/// Adds pattern-matching-related methods to [LabOrder].
extension LabOrderPatterns on LabOrder {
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

@optionalTypeArgs TResult maybeMap<TResult extends Object?>(TResult Function( _LabOrder value)?  $default,{required TResult orElse(),}){
final _that = this;
switch (_that) {
case _LabOrder() when $default != null:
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

@optionalTypeArgs TResult map<TResult extends Object?>(TResult Function( _LabOrder value)  $default,){
final _that = this;
switch (_that) {
case _LabOrder():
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

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>(TResult? Function( _LabOrder value)?  $default,){
final _that = this;
switch (_that) {
case _LabOrder() when $default != null:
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

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>(TResult Function( int id,  int visitId,  LabStatus status,  String orderedAt,  List<LabItem> items,  int? patientId,  String? patientName,  String? doctorName,  String? tokenLabel,  String? completedAt,  String? notes)?  $default,{required TResult orElse(),}) {final _that = this;
switch (_that) {
case _LabOrder() when $default != null:
return $default(_that.id,_that.visitId,_that.status,_that.orderedAt,_that.items,_that.patientId,_that.patientName,_that.doctorName,_that.tokenLabel,_that.completedAt,_that.notes);case _:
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

@optionalTypeArgs TResult when<TResult extends Object?>(TResult Function( int id,  int visitId,  LabStatus status,  String orderedAt,  List<LabItem> items,  int? patientId,  String? patientName,  String? doctorName,  String? tokenLabel,  String? completedAt,  String? notes)  $default,) {final _that = this;
switch (_that) {
case _LabOrder():
return $default(_that.id,_that.visitId,_that.status,_that.orderedAt,_that.items,_that.patientId,_that.patientName,_that.doctorName,_that.tokenLabel,_that.completedAt,_that.notes);case _:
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

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>(TResult? Function( int id,  int visitId,  LabStatus status,  String orderedAt,  List<LabItem> items,  int? patientId,  String? patientName,  String? doctorName,  String? tokenLabel,  String? completedAt,  String? notes)?  $default,) {final _that = this;
switch (_that) {
case _LabOrder() when $default != null:
return $default(_that.id,_that.visitId,_that.status,_that.orderedAt,_that.items,_that.patientId,_that.patientName,_that.doctorName,_that.tokenLabel,_that.completedAt,_that.notes);case _:
  return null;

}
}

}

/// @nodoc
@JsonSerializable()

class _LabOrder implements LabOrder {
  const _LabOrder({required this.id, required this.visitId, required this.status, required this.orderedAt, required  List<LabItem> items, this.patientId, this.patientName, this.doctorName, this.tokenLabel, this.completedAt, this.notes}): _items = items;
  factory _LabOrder.fromJson(Map<String, dynamic> json) => _$LabOrderFromJson(json);

@override final  int id;
@override final  int visitId;
@override final  LabStatus status;
@override final  String orderedAt;
 final  List<LabItem> _items;
@override List<LabItem> get items {
  if (_items is EqualUnmodifiableListView) return _items;
  // ignore: implicit_dynamic_type
  return EqualUnmodifiableListView(_items);
}

@override final  int? patientId;
@override final  String? patientName;
@override final  String? doctorName;
@override final  String? tokenLabel;
@override final  String? completedAt;
@override final  String? notes;

/// Create a copy of LabOrder
/// with the given fields replaced by the non-null parameter values.
@override @JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
_$LabOrderCopyWith<_LabOrder> get copyWith => __$LabOrderCopyWithImpl<_LabOrder>(this, _$identity);

@override
Map<String, dynamic> toJson() {
  return _$LabOrderToJson(this, );
}

@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is _LabOrder&&(identical(other.id, id) || other.id == id)&&(identical(other.visitId, visitId) || other.visitId == visitId)&&(identical(other.status, status) || other.status == status)&&(identical(other.orderedAt, orderedAt) || other.orderedAt == orderedAt)&&const DeepCollectionEquality().equals(other.items, _items)&&(identical(other.patientId, patientId) || other.patientId == patientId)&&(identical(other.patientName, patientName) || other.patientName == patientName)&&(identical(other.doctorName, doctorName) || other.doctorName == doctorName)&&(identical(other.tokenLabel, tokenLabel) || other.tokenLabel == tokenLabel)&&(identical(other.completedAt, completedAt) || other.completedAt == completedAt)&&(identical(other.notes, notes) || other.notes == notes));
}

@JsonKey(includeFromJson: false, includeToJson: false)
@override
int get hashCode {
    return Object.hash(runtimeType,id,visitId,status,orderedAt,const DeepCollectionEquality().hash(_items),patientId,patientName,doctorName,tokenLabel,completedAt,notes);
}

@override
String toString() {
    return 'LabOrder(id: $id, visitId: $visitId, status: $status, orderedAt: $orderedAt, items: $items, patientId: $patientId, patientName: $patientName, doctorName: $doctorName, tokenLabel: $tokenLabel, completedAt: $completedAt, notes: $notes)';
}


}

/// @nodoc
abstract mixin class _$LabOrderCopyWith<$Res> implements $LabOrderCopyWith<$Res> {
  factory _$LabOrderCopyWith(_LabOrder value, $Res Function(_LabOrder) _then) = __$LabOrderCopyWithImpl;
@override @useResult
$Res call({
 int id, int visitId, LabStatus status, String orderedAt, List<LabItem> items, int? patientId, String? patientName, String? doctorName, String? tokenLabel, String? completedAt, String? notes
});




}
/// @nodoc
class __$LabOrderCopyWithImpl<$Res>
    implements _$LabOrderCopyWith<$Res> {
  __$LabOrderCopyWithImpl(this._self, this._then);

  final _LabOrder _self;
  final $Res Function(_LabOrder) _then;

/// Create a copy of LabOrder
/// with the given fields replaced by the non-null parameter values.
@override @pragma('vm:prefer-inline') $Res call({Object? id = null,Object? visitId = null,Object? status = null,Object? orderedAt = null,Object? items = null,Object? patientId = freezed,Object? patientName = freezed,Object? doctorName = freezed,Object? tokenLabel = freezed,Object? completedAt = freezed,Object? notes = freezed,}) {
  return _then(_LabOrder(
id: null == id ? _self.id : id // ignore: cast_nullable_to_non_nullable
as int,visitId: null == visitId ? _self.visitId : visitId // ignore: cast_nullable_to_non_nullable
as int,status: null == status ? _self.status : status // ignore: cast_nullable_to_non_nullable
as LabStatus,orderedAt: null == orderedAt ? _self.orderedAt : orderedAt // ignore: cast_nullable_to_non_nullable
as String,items: null == items ? _self._items : items // ignore: cast_nullable_to_non_nullable
as List<LabItem>,patientId: freezed == patientId ? _self.patientId : patientId // ignore: cast_nullable_to_non_nullable
as int?,patientName: freezed == patientName ? _self.patientName : patientName // ignore: cast_nullable_to_non_nullable
as String?,doctorName: freezed == doctorName ? _self.doctorName : doctorName // ignore: cast_nullable_to_non_nullable
as String?,tokenLabel: freezed == tokenLabel ? _self.tokenLabel : tokenLabel // ignore: cast_nullable_to_non_nullable
as String?,completedAt: freezed == completedAt ? _self.completedAt : completedAt // ignore: cast_nullable_to_non_nullable
as String?,notes: freezed == notes ? _self.notes : notes // ignore: cast_nullable_to_non_nullable
as String?,
  ));
}


}


/// @nodoc
mixin _$LabItem {

 int get id; int get labTestId; String get testName; LabResultType get resultType; bool get isCalculated; List<String> get pendingInputs; String? get resultValue; String? get resultNotes; String? get completedAt; String? get refusedAt; String? get refusedReason; LabRange? get referenceRange; String? get manualOverrideReason; int? get manualOverrideBy; String? get manualOverrideByName; String? get manualOverrideAt;
/// Create a copy of LabItem
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$LabItemCopyWith<LabItem> get copyWith => _$LabItemCopyWithImpl<LabItem>(this as LabItem, _$identity);

  /// Serializes this LabItem to a JSON map.
  Map<String, dynamic> toJson();


@override
bool operator ==(Object other) {
  final _this = this as LabItem;
  return identical(this, other) || (other.runtimeType == runtimeType&&other is LabItem&&(identical(other.id, _this.id) || other.id == _this.id)&&(identical(other.labTestId, _this.labTestId) || other.labTestId == _this.labTestId)&&(identical(other.testName, _this.testName) || other.testName == _this.testName)&&(identical(other.resultType, _this.resultType) || other.resultType == _this.resultType)&&(identical(other.isCalculated, _this.isCalculated) || other.isCalculated == _this.isCalculated)&&const DeepCollectionEquality().equals(other.pendingInputs, _this.pendingInputs)&&(identical(other.resultValue, _this.resultValue) || other.resultValue == _this.resultValue)&&(identical(other.resultNotes, _this.resultNotes) || other.resultNotes == _this.resultNotes)&&(identical(other.completedAt, _this.completedAt) || other.completedAt == _this.completedAt)&&(identical(other.refusedAt, _this.refusedAt) || other.refusedAt == _this.refusedAt)&&(identical(other.refusedReason, _this.refusedReason) || other.refusedReason == _this.refusedReason)&&(identical(other.referenceRange, _this.referenceRange) || other.referenceRange == _this.referenceRange)&&(identical(other.manualOverrideReason, _this.manualOverrideReason) || other.manualOverrideReason == _this.manualOverrideReason)&&(identical(other.manualOverrideBy, _this.manualOverrideBy) || other.manualOverrideBy == _this.manualOverrideBy)&&(identical(other.manualOverrideByName, _this.manualOverrideByName) || other.manualOverrideByName == _this.manualOverrideByName)&&(identical(other.manualOverrideAt, _this.manualOverrideAt) || other.manualOverrideAt == _this.manualOverrideAt));
}

@JsonKey(includeFromJson: false, includeToJson: false)
@override
int get hashCode {
  final _this = this as LabItem;
  return Object.hash(runtimeType,_this.id,_this.labTestId,_this.testName,_this.resultType,_this.isCalculated,const DeepCollectionEquality().hash(_this.pendingInputs),_this.resultValue,_this.resultNotes,_this.completedAt,_this.refusedAt,_this.refusedReason,_this.referenceRange,_this.manualOverrideReason,_this.manualOverrideBy,_this.manualOverrideByName,_this.manualOverrideAt);
}

@override
String toString() {
  final _this = this as LabItem;
  return 'LabItem(id: ${_this.id}, labTestId: ${_this.labTestId}, testName: ${_this.testName}, resultType: ${_this.resultType}, isCalculated: ${_this.isCalculated}, pendingInputs: ${_this.pendingInputs}, resultValue: ${_this.resultValue}, resultNotes: ${_this.resultNotes}, completedAt: ${_this.completedAt}, refusedAt: ${_this.refusedAt}, refusedReason: ${_this.refusedReason}, referenceRange: ${_this.referenceRange}, manualOverrideReason: ${_this.manualOverrideReason}, manualOverrideBy: ${_this.manualOverrideBy}, manualOverrideByName: ${_this.manualOverrideByName}, manualOverrideAt: ${_this.manualOverrideAt})';
}


}

/// @nodoc
abstract mixin class $LabItemCopyWith<$Res>  {
  factory $LabItemCopyWith(LabItem value, $Res Function(LabItem) _then) = _$LabItemCopyWithImpl;
@useResult
$Res call({
 int id, int labTestId, String testName, LabResultType resultType, bool isCalculated, List<String> pendingInputs, String? resultValue, String? resultNotes, String? completedAt, String? refusedAt, String? refusedReason, LabRange? referenceRange, String? manualOverrideReason, int? manualOverrideBy, String? manualOverrideByName, String? manualOverrideAt
});


$LabRangeCopyWith<$Res>? get referenceRange;

}
/// @nodoc
class _$LabItemCopyWithImpl<$Res>
    implements $LabItemCopyWith<$Res> {
  _$LabItemCopyWithImpl(this._self, this._then);

  final LabItem _self;
  final $Res Function(LabItem) _then;

/// Create a copy of LabItem
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') @override $Res call({Object? id = null,Object? labTestId = null,Object? testName = null,Object? resultType = null,Object? isCalculated = null,Object? pendingInputs = null,Object? resultValue = freezed,Object? resultNotes = freezed,Object? completedAt = freezed,Object? refusedAt = freezed,Object? refusedReason = freezed,Object? referenceRange = freezed,Object? manualOverrideReason = freezed,Object? manualOverrideBy = freezed,Object? manualOverrideByName = freezed,Object? manualOverrideAt = freezed,}) {
  return _then(LabItem(
id: null == id ? _self.id : id // ignore: cast_nullable_to_non_nullable
as int,labTestId: null == labTestId ? _self.labTestId : labTestId // ignore: cast_nullable_to_non_nullable
as int,testName: null == testName ? _self.testName : testName // ignore: cast_nullable_to_non_nullable
as String,resultType: null == resultType ? _self.resultType : resultType // ignore: cast_nullable_to_non_nullable
as LabResultType,isCalculated: null == isCalculated ? _self.isCalculated : isCalculated // ignore: cast_nullable_to_non_nullable
as bool,pendingInputs: null == pendingInputs ? _self.pendingInputs : pendingInputs // ignore: cast_nullable_to_non_nullable
as List<String>,resultValue: freezed == resultValue ? _self.resultValue : resultValue // ignore: cast_nullable_to_non_nullable
as String?,resultNotes: freezed == resultNotes ? _self.resultNotes : resultNotes // ignore: cast_nullable_to_non_nullable
as String?,completedAt: freezed == completedAt ? _self.completedAt : completedAt // ignore: cast_nullable_to_non_nullable
as String?,refusedAt: freezed == refusedAt ? _self.refusedAt : refusedAt // ignore: cast_nullable_to_non_nullable
as String?,refusedReason: freezed == refusedReason ? _self.refusedReason : refusedReason // ignore: cast_nullable_to_non_nullable
as String?,referenceRange: freezed == referenceRange ? _self.referenceRange : referenceRange // ignore: cast_nullable_to_non_nullable
as LabRange?,manualOverrideReason: freezed == manualOverrideReason ? _self.manualOverrideReason : manualOverrideReason // ignore: cast_nullable_to_non_nullable
as String?,manualOverrideBy: freezed == manualOverrideBy ? _self.manualOverrideBy : manualOverrideBy // ignore: cast_nullable_to_non_nullable
as int?,manualOverrideByName: freezed == manualOverrideByName ? _self.manualOverrideByName : manualOverrideByName // ignore: cast_nullable_to_non_nullable
as String?,manualOverrideAt: freezed == manualOverrideAt ? _self.manualOverrideAt : manualOverrideAt // ignore: cast_nullable_to_non_nullable
as String?,
  ));
}
/// Create a copy of LabItem
/// with the given fields replaced by the non-null parameter values.
@override
@pragma('vm:prefer-inline')
$LabRangeCopyWith<$Res>? get referenceRange {
    if (_self.referenceRange == null) {
    return null;
  }

  return $LabRangeCopyWith<$Res>(_self.referenceRange!, (value) {
    return _then(_self.copyWith(referenceRange: value));
  });
}
}


/// Adds pattern-matching-related methods to [LabItem].
extension LabItemPatterns on LabItem {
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

@optionalTypeArgs TResult maybeMap<TResult extends Object?>(TResult Function( _LabItem value)?  $default,{required TResult orElse(),}){
final _that = this;
switch (_that) {
case _LabItem() when $default != null:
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

@optionalTypeArgs TResult map<TResult extends Object?>(TResult Function( _LabItem value)  $default,){
final _that = this;
switch (_that) {
case _LabItem():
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

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>(TResult? Function( _LabItem value)?  $default,){
final _that = this;
switch (_that) {
case _LabItem() when $default != null:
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

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>(TResult Function( int id,  int labTestId,  String testName,  LabResultType resultType,  bool isCalculated,  List<String> pendingInputs,  String? resultValue,  String? resultNotes,  String? completedAt,  String? refusedAt,  String? refusedReason,  LabRange? referenceRange,  String? manualOverrideReason,  int? manualOverrideBy,  String? manualOverrideByName,  String? manualOverrideAt)?  $default,{required TResult orElse(),}) {final _that = this;
switch (_that) {
case _LabItem() when $default != null:
return $default(_that.id,_that.labTestId,_that.testName,_that.resultType,_that.isCalculated,_that.pendingInputs,_that.resultValue,_that.resultNotes,_that.completedAt,_that.refusedAt,_that.refusedReason,_that.referenceRange,_that.manualOverrideReason,_that.manualOverrideBy,_that.manualOverrideByName,_that.manualOverrideAt);case _:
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

@optionalTypeArgs TResult when<TResult extends Object?>(TResult Function( int id,  int labTestId,  String testName,  LabResultType resultType,  bool isCalculated,  List<String> pendingInputs,  String? resultValue,  String? resultNotes,  String? completedAt,  String? refusedAt,  String? refusedReason,  LabRange? referenceRange,  String? manualOverrideReason,  int? manualOverrideBy,  String? manualOverrideByName,  String? manualOverrideAt)  $default,) {final _that = this;
switch (_that) {
case _LabItem():
return $default(_that.id,_that.labTestId,_that.testName,_that.resultType,_that.isCalculated,_that.pendingInputs,_that.resultValue,_that.resultNotes,_that.completedAt,_that.refusedAt,_that.refusedReason,_that.referenceRange,_that.manualOverrideReason,_that.manualOverrideBy,_that.manualOverrideByName,_that.manualOverrideAt);case _:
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

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>(TResult? Function( int id,  int labTestId,  String testName,  LabResultType resultType,  bool isCalculated,  List<String> pendingInputs,  String? resultValue,  String? resultNotes,  String? completedAt,  String? refusedAt,  String? refusedReason,  LabRange? referenceRange,  String? manualOverrideReason,  int? manualOverrideBy,  String? manualOverrideByName,  String? manualOverrideAt)?  $default,) {final _that = this;
switch (_that) {
case _LabItem() when $default != null:
return $default(_that.id,_that.labTestId,_that.testName,_that.resultType,_that.isCalculated,_that.pendingInputs,_that.resultValue,_that.resultNotes,_that.completedAt,_that.refusedAt,_that.refusedReason,_that.referenceRange,_that.manualOverrideReason,_that.manualOverrideBy,_that.manualOverrideByName,_that.manualOverrideAt);case _:
  return null;

}
}

}

/// @nodoc
@JsonSerializable()

class _LabItem implements LabItem {
  const _LabItem({required this.id, required this.labTestId, required this.testName, required this.resultType, required this.isCalculated, required  List<String> pendingInputs, this.resultValue, this.resultNotes, this.completedAt, this.refusedAt, this.refusedReason, this.referenceRange, this.manualOverrideReason, this.manualOverrideBy, this.manualOverrideByName, this.manualOverrideAt}): _pendingInputs = pendingInputs;
  factory _LabItem.fromJson(Map<String, dynamic> json) => _$LabItemFromJson(json);

@override final  int id;
@override final  int labTestId;
@override final  String testName;
@override final  LabResultType resultType;
@override final  bool isCalculated;
 final  List<String> _pendingInputs;
@override List<String> get pendingInputs {
  if (_pendingInputs is EqualUnmodifiableListView) return _pendingInputs;
  // ignore: implicit_dynamic_type
  return EqualUnmodifiableListView(_pendingInputs);
}

@override final  String? resultValue;
@override final  String? resultNotes;
@override final  String? completedAt;
@override final  String? refusedAt;
@override final  String? refusedReason;
@override final  LabRange? referenceRange;
@override final  String? manualOverrideReason;
@override final  int? manualOverrideBy;
@override final  String? manualOverrideByName;
@override final  String? manualOverrideAt;

/// Create a copy of LabItem
/// with the given fields replaced by the non-null parameter values.
@override @JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
_$LabItemCopyWith<_LabItem> get copyWith => __$LabItemCopyWithImpl<_LabItem>(this, _$identity);

@override
Map<String, dynamic> toJson() {
  return _$LabItemToJson(this, );
}

@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is _LabItem&&(identical(other.id, id) || other.id == id)&&(identical(other.labTestId, labTestId) || other.labTestId == labTestId)&&(identical(other.testName, testName) || other.testName == testName)&&(identical(other.resultType, resultType) || other.resultType == resultType)&&(identical(other.isCalculated, isCalculated) || other.isCalculated == isCalculated)&&const DeepCollectionEquality().equals(other.pendingInputs, _pendingInputs)&&(identical(other.resultValue, resultValue) || other.resultValue == resultValue)&&(identical(other.resultNotes, resultNotes) || other.resultNotes == resultNotes)&&(identical(other.completedAt, completedAt) || other.completedAt == completedAt)&&(identical(other.refusedAt, refusedAt) || other.refusedAt == refusedAt)&&(identical(other.refusedReason, refusedReason) || other.refusedReason == refusedReason)&&(identical(other.referenceRange, referenceRange) || other.referenceRange == referenceRange)&&(identical(other.manualOverrideReason, manualOverrideReason) || other.manualOverrideReason == manualOverrideReason)&&(identical(other.manualOverrideBy, manualOverrideBy) || other.manualOverrideBy == manualOverrideBy)&&(identical(other.manualOverrideByName, manualOverrideByName) || other.manualOverrideByName == manualOverrideByName)&&(identical(other.manualOverrideAt, manualOverrideAt) || other.manualOverrideAt == manualOverrideAt));
}

@JsonKey(includeFromJson: false, includeToJson: false)
@override
int get hashCode {
    return Object.hash(runtimeType,id,labTestId,testName,resultType,isCalculated,const DeepCollectionEquality().hash(_pendingInputs),resultValue,resultNotes,completedAt,refusedAt,refusedReason,referenceRange,manualOverrideReason,manualOverrideBy,manualOverrideByName,manualOverrideAt);
}

@override
String toString() {
    return 'LabItem(id: $id, labTestId: $labTestId, testName: $testName, resultType: $resultType, isCalculated: $isCalculated, pendingInputs: $pendingInputs, resultValue: $resultValue, resultNotes: $resultNotes, completedAt: $completedAt, refusedAt: $refusedAt, refusedReason: $refusedReason, referenceRange: $referenceRange, manualOverrideReason: $manualOverrideReason, manualOverrideBy: $manualOverrideBy, manualOverrideByName: $manualOverrideByName, manualOverrideAt: $manualOverrideAt)';
}


}

/// @nodoc
abstract mixin class _$LabItemCopyWith<$Res> implements $LabItemCopyWith<$Res> {
  factory _$LabItemCopyWith(_LabItem value, $Res Function(_LabItem) _then) = __$LabItemCopyWithImpl;
@override @useResult
$Res call({
 int id, int labTestId, String testName, LabResultType resultType, bool isCalculated, List<String> pendingInputs, String? resultValue, String? resultNotes, String? completedAt, String? refusedAt, String? refusedReason, LabRange? referenceRange, String? manualOverrideReason, int? manualOverrideBy, String? manualOverrideByName, String? manualOverrideAt
});


@override $LabRangeCopyWith<$Res>? get referenceRange;

}
/// @nodoc
class __$LabItemCopyWithImpl<$Res>
    implements _$LabItemCopyWith<$Res> {
  __$LabItemCopyWithImpl(this._self, this._then);

  final _LabItem _self;
  final $Res Function(_LabItem) _then;

/// Create a copy of LabItem
/// with the given fields replaced by the non-null parameter values.
@override @pragma('vm:prefer-inline') $Res call({Object? id = null,Object? labTestId = null,Object? testName = null,Object? resultType = null,Object? isCalculated = null,Object? pendingInputs = null,Object? resultValue = freezed,Object? resultNotes = freezed,Object? completedAt = freezed,Object? refusedAt = freezed,Object? refusedReason = freezed,Object? referenceRange = freezed,Object? manualOverrideReason = freezed,Object? manualOverrideBy = freezed,Object? manualOverrideByName = freezed,Object? manualOverrideAt = freezed,}) {
  return _then(_LabItem(
id: null == id ? _self.id : id // ignore: cast_nullable_to_non_nullable
as int,labTestId: null == labTestId ? _self.labTestId : labTestId // ignore: cast_nullable_to_non_nullable
as int,testName: null == testName ? _self.testName : testName // ignore: cast_nullable_to_non_nullable
as String,resultType: null == resultType ? _self.resultType : resultType // ignore: cast_nullable_to_non_nullable
as LabResultType,isCalculated: null == isCalculated ? _self.isCalculated : isCalculated // ignore: cast_nullable_to_non_nullable
as bool,pendingInputs: null == pendingInputs ? _self._pendingInputs : pendingInputs // ignore: cast_nullable_to_non_nullable
as List<String>,resultValue: freezed == resultValue ? _self.resultValue : resultValue // ignore: cast_nullable_to_non_nullable
as String?,resultNotes: freezed == resultNotes ? _self.resultNotes : resultNotes // ignore: cast_nullable_to_non_nullable
as String?,completedAt: freezed == completedAt ? _self.completedAt : completedAt // ignore: cast_nullable_to_non_nullable
as String?,refusedAt: freezed == refusedAt ? _self.refusedAt : refusedAt // ignore: cast_nullable_to_non_nullable
as String?,refusedReason: freezed == refusedReason ? _self.refusedReason : refusedReason // ignore: cast_nullable_to_non_nullable
as String?,referenceRange: freezed == referenceRange ? _self.referenceRange : referenceRange // ignore: cast_nullable_to_non_nullable
as LabRange?,manualOverrideReason: freezed == manualOverrideReason ? _self.manualOverrideReason : manualOverrideReason // ignore: cast_nullable_to_non_nullable
as String?,manualOverrideBy: freezed == manualOverrideBy ? _self.manualOverrideBy : manualOverrideBy // ignore: cast_nullable_to_non_nullable
as int?,manualOverrideByName: freezed == manualOverrideByName ? _self.manualOverrideByName : manualOverrideByName // ignore: cast_nullable_to_non_nullable
as String?,manualOverrideAt: freezed == manualOverrideAt ? _self.manualOverrideAt : manualOverrideAt // ignore: cast_nullable_to_non_nullable
as String?,
  ));
}

/// Create a copy of LabItem
/// with the given fields replaced by the non-null parameter values.
@override
@pragma('vm:prefer-inline')
$LabRangeCopyWith<$Res>? get referenceRange {
    if (_self.referenceRange == null) {
    return null;
  }

  return $LabRangeCopyWith<$Res>(_self.referenceRange!, (value) {
    return _then(_self.copyWith(referenceRange: value));
  });
}
}


/// @nodoc
mixin _$LabRange {

 double? get minValue; double? get maxValue; String? get textRange; String? get unit;
/// Create a copy of LabRange
/// with the given fields replaced by the non-null parameter values.
@JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
$LabRangeCopyWith<LabRange> get copyWith => _$LabRangeCopyWithImpl<LabRange>(this as LabRange, _$identity);

  /// Serializes this LabRange to a JSON map.
  Map<String, dynamic> toJson();


@override
bool operator ==(Object other) {
  final _this = this as LabRange;
  return identical(this, other) || (other.runtimeType == runtimeType&&other is LabRange&&(identical(other.minValue, _this.minValue) || other.minValue == _this.minValue)&&(identical(other.maxValue, _this.maxValue) || other.maxValue == _this.maxValue)&&(identical(other.textRange, _this.textRange) || other.textRange == _this.textRange)&&(identical(other.unit, _this.unit) || other.unit == _this.unit));
}

@JsonKey(includeFromJson: false, includeToJson: false)
@override
int get hashCode {
  final _this = this as LabRange;
  return Object.hash(runtimeType,_this.minValue,_this.maxValue,_this.textRange,_this.unit);
}

@override
String toString() {
  final _this = this as LabRange;
  return 'LabRange(minValue: ${_this.minValue}, maxValue: ${_this.maxValue}, textRange: ${_this.textRange}, unit: ${_this.unit})';
}


}

/// @nodoc
abstract mixin class $LabRangeCopyWith<$Res>  {
  factory $LabRangeCopyWith(LabRange value, $Res Function(LabRange) _then) = _$LabRangeCopyWithImpl;
@useResult
$Res call({
 double? minValue, double? maxValue, String? textRange, String? unit
});




}
/// @nodoc
class _$LabRangeCopyWithImpl<$Res>
    implements $LabRangeCopyWith<$Res> {
  _$LabRangeCopyWithImpl(this._self, this._then);

  final LabRange _self;
  final $Res Function(LabRange) _then;

/// Create a copy of LabRange
/// with the given fields replaced by the non-null parameter values.
@pragma('vm:prefer-inline') @override $Res call({Object? minValue = freezed,Object? maxValue = freezed,Object? textRange = freezed,Object? unit = freezed,}) {
  return _then(LabRange(
minValue: freezed == minValue ? _self.minValue : minValue // ignore: cast_nullable_to_non_nullable
as double?,maxValue: freezed == maxValue ? _self.maxValue : maxValue // ignore: cast_nullable_to_non_nullable
as double?,textRange: freezed == textRange ? _self.textRange : textRange // ignore: cast_nullable_to_non_nullable
as String?,unit: freezed == unit ? _self.unit : unit // ignore: cast_nullable_to_non_nullable
as String?,
  ));
}

}


/// Adds pattern-matching-related methods to [LabRange].
extension LabRangePatterns on LabRange {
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

@optionalTypeArgs TResult maybeMap<TResult extends Object?>(TResult Function( _LabRange value)?  $default,{required TResult orElse(),}){
final _that = this;
switch (_that) {
case _LabRange() when $default != null:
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

@optionalTypeArgs TResult map<TResult extends Object?>(TResult Function( _LabRange value)  $default,){
final _that = this;
switch (_that) {
case _LabRange():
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

@optionalTypeArgs TResult? mapOrNull<TResult extends Object?>(TResult? Function( _LabRange value)?  $default,){
final _that = this;
switch (_that) {
case _LabRange() when $default != null:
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

@optionalTypeArgs TResult maybeWhen<TResult extends Object?>(TResult Function( double? minValue,  double? maxValue,  String? textRange,  String? unit)?  $default,{required TResult orElse(),}) {final _that = this;
switch (_that) {
case _LabRange() when $default != null:
return $default(_that.minValue,_that.maxValue,_that.textRange,_that.unit);case _:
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

@optionalTypeArgs TResult when<TResult extends Object?>(TResult Function( double? minValue,  double? maxValue,  String? textRange,  String? unit)  $default,) {final _that = this;
switch (_that) {
case _LabRange():
return $default(_that.minValue,_that.maxValue,_that.textRange,_that.unit);case _:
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

@optionalTypeArgs TResult? whenOrNull<TResult extends Object?>(TResult? Function( double? minValue,  double? maxValue,  String? textRange,  String? unit)?  $default,) {final _that = this;
switch (_that) {
case _LabRange() when $default != null:
return $default(_that.minValue,_that.maxValue,_that.textRange,_that.unit);case _:
  return null;

}
}

}

/// @nodoc
@JsonSerializable()

class _LabRange implements LabRange {
  const _LabRange({this.minValue, this.maxValue, this.textRange, this.unit});
  factory _LabRange.fromJson(Map<String, dynamic> json) => _$LabRangeFromJson(json);

@override final  double? minValue;
@override final  double? maxValue;
@override final  String? textRange;
@override final  String? unit;

/// Create a copy of LabRange
/// with the given fields replaced by the non-null parameter values.
@override @JsonKey(includeFromJson: false, includeToJson: false)
@pragma('vm:prefer-inline')
_$LabRangeCopyWith<_LabRange> get copyWith => __$LabRangeCopyWithImpl<_LabRange>(this, _$identity);

@override
Map<String, dynamic> toJson() {
  return _$LabRangeToJson(this, );
}

@override
bool operator ==(Object other) {
    return identical(this, other) || (other.runtimeType == runtimeType&&other is _LabRange&&(identical(other.minValue, minValue) || other.minValue == minValue)&&(identical(other.maxValue, maxValue) || other.maxValue == maxValue)&&(identical(other.textRange, textRange) || other.textRange == textRange)&&(identical(other.unit, unit) || other.unit == unit));
}

@JsonKey(includeFromJson: false, includeToJson: false)
@override
int get hashCode {
    return Object.hash(runtimeType,minValue,maxValue,textRange,unit);
}

@override
String toString() {
    return 'LabRange(minValue: $minValue, maxValue: $maxValue, textRange: $textRange, unit: $unit)';
}


}

/// @nodoc
abstract mixin class _$LabRangeCopyWith<$Res> implements $LabRangeCopyWith<$Res> {
  factory _$LabRangeCopyWith(_LabRange value, $Res Function(_LabRange) _then) = __$LabRangeCopyWithImpl;
@override @useResult
$Res call({
 double? minValue, double? maxValue, String? textRange, String? unit
});




}
/// @nodoc
class __$LabRangeCopyWithImpl<$Res>
    implements _$LabRangeCopyWith<$Res> {
  __$LabRangeCopyWithImpl(this._self, this._then);

  final _LabRange _self;
  final $Res Function(_LabRange) _then;

/// Create a copy of LabRange
/// with the given fields replaced by the non-null parameter values.
@override @pragma('vm:prefer-inline') $Res call({Object? minValue = freezed,Object? maxValue = freezed,Object? textRange = freezed,Object? unit = freezed,}) {
  return _then(_LabRange(
minValue: freezed == minValue ? _self.minValue : minValue // ignore: cast_nullable_to_non_nullable
as double?,maxValue: freezed == maxValue ? _self.maxValue : maxValue // ignore: cast_nullable_to_non_nullable
as double?,textRange: freezed == textRange ? _self.textRange : textRange // ignore: cast_nullable_to_non_nullable
as String?,unit: freezed == unit ? _self.unit : unit // ignore: cast_nullable_to_non_nullable
as String?,
  ));
}


}

// dart format on
