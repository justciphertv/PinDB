// SPDX-License-Identifier: MPL-2.0
// Copyright © 2026 Hive Foundry LLC

use crate::{Error, ErrorKind, Result, Value, ValueRef};

/// Converts a Rust value into a statement parameter.
///
/// Integers keep their width (`i32` becomes `Int32`); PinSQL accepts an integer of another
/// integer type when it fits the column. `None` becomes `NULL`.
pub trait ToValue {
    fn to_value(&self) -> Value;
}

/// Converts a column value into a Rust value.
///
/// Integers convert when they fit the target type. Reading `NULL` into anything but an
/// `Option` or a [`Value`] fails with [`ErrorKind::Type`].
pub trait FromValue: Sized {
    fn from_value(value: &Value) -> Result<Self>;

    /// Converts a borrowed value. The default copies it first; the text, blob and `Option`
    /// conversions copy only the payload they return.
    #[inline]
    fn from_value_ref(value: ValueRef<'_>) -> Result<Self> {
        Self::from_value(&value.to_owned())
    }
}

/// Statement parameters: `()`, `&[Value]`, `[Value; N]`, `Vec<Value>`, or [`params!`](crate::params).
pub trait Params {
    /// Calls `f` with the parameter values.
    fn with_values<R>(self, f: impl FnOnce(&[Value]) -> R) -> R;
}

impl Params for () {
    #[inline]
    fn with_values<R>(self, f: impl FnOnce(&[Value]) -> R) -> R {
        f(&[])
    }
}

impl Params for &[Value] {
    #[inline]
    fn with_values<R>(self, f: impl FnOnce(&[Value]) -> R) -> R {
        f(self)
    }
}

impl<const N: usize> Params for [Value; N] {
    #[inline]
    fn with_values<R>(self, f: impl FnOnce(&[Value]) -> R) -> R {
        f(&self)
    }
}

impl<const N: usize> Params for &[Value; N] {
    #[inline]
    fn with_values<R>(self, f: impl FnOnce(&[Value]) -> R) -> R {
        f(self)
    }
}

impl Params for Vec<Value> {
    #[inline]
    fn with_values<R>(self, f: impl FnOnce(&[Value]) -> R) -> R {
        f(&self)
    }
}

impl Params for &Vec<Value> {
    #[inline]
    fn with_values<R>(self, f: impl FnOnce(&[Value]) -> R) -> R {
        f(self)
    }
}

impl ToValue for Value {
    #[inline]
    fn to_value(&self) -> Value {
        self.clone()
    }
}

impl<T: ToValue + ?Sized> ToValue for &T {
    #[inline]
    fn to_value(&self) -> Value {
        (**self).to_value()
    }
}

impl<T: ToValue> ToValue for Option<T> {
    #[inline]
    fn to_value(&self) -> Value {
        self.as_ref().map_or(Value::Null, ToValue::to_value)
    }
}

macro_rules! to_value {
    ($($ty:ty => $variant:ident($convert:expr)),* $(,)?) => {$(
        impl ToValue for $ty {
            #[inline]
            fn to_value(&self) -> Value {
                #[allow(clippy::redundant_closure_call)]
                Value::$variant(($convert)(*self))
            }
        }
    )*};
}

to_value! {
    bool => Boolean(|v| v),
    i8 => Int8(|v| v),
    i16 => Int16(|v| v),
    i32 => Int32(|v| v),
    i64 => Int64(|v| v),
    u8 => Int16(i16::from),
    u16 => Int32(i32::from),
    u32 => Int64(i64::from),
    u64 => UInt64(|v| v),
    f32 => Float32(|v| v),
    f64 => Float64(|v| v),
}

impl ToValue for str {
    #[inline]
    fn to_value(&self) -> Value {
        Value::Text(self.to_owned())
    }
}

impl ToValue for String {
    #[inline]
    fn to_value(&self) -> Value {
        Value::Text(self.clone())
    }
}

impl ToValue for [u8] {
    #[inline]
    fn to_value(&self) -> Value {
        Value::Blob(self.to_vec())
    }
}

impl ToValue for Vec<u8> {
    #[inline]
    fn to_value(&self) -> Value {
        Value::Blob(self.clone())
    }
}

fn mismatch(value: &Value, target: &str) -> Error {
    let found = match value {
        Value::Null => "NULL".to_owned(),
        other => format!("{other:?}"),
    };
    Error::new(ErrorKind::Type, format!("cannot read {found} as {target}"))
}

/// The value of any integer variant, widened.
#[inline]
fn integer(value: &Value) -> Option<i128> {
    Some(match *value {
        Value::Int8(v) => v.into(),
        Value::Int16(v) => v.into(),
        Value::Int32(v) => v.into(),
        Value::Int64(v) => v.into(),
        Value::UInt64(v) => v.into(),
        _ => return None,
    })
}

macro_rules! from_integer {
    ($($ty:ty),*) => {$(
        impl FromValue for $ty {
            #[inline]
            fn from_value(value: &Value) -> Result<Self> {
                integer(value)
                    .and_then(|v| <$ty>::try_from(v).ok())
                    .ok_or_else(|| mismatch(value, stringify!($ty)))
            }
        }
    )*};
}

from_integer!(i8, i16, i32, i64, u8, u16, u32, u64);

impl FromValue for bool {
    #[inline]
    fn from_value(value: &Value) -> Result<Self> {
        match value {
            Value::Boolean(v) => Ok(*v),
            other => Err(mismatch(other, "bool")),
        }
    }
}

impl FromValue for f64 {
    #[inline]
    fn from_value(value: &Value) -> Result<Self> {
        match value {
            Value::Float64(v) => Ok(*v),
            Value::Float32(v) => Ok(f64::from(*v)),
            other => Err(mismatch(other, "f64")),
        }
    }
}

impl FromValue for f32 {
    #[inline]
    fn from_value(value: &Value) -> Result<Self> {
        match value {
            Value::Float32(v) => Ok(*v),
            other => Err(mismatch(other, "f32")),
        }
    }
}

impl FromValue for String {
    #[inline]
    fn from_value(value: &Value) -> Result<Self> {
        match value {
            Value::Text(v) => Ok(v.clone()),
            other => Err(mismatch(other, "String")),
        }
    }

    #[inline]
    fn from_value_ref(value: ValueRef<'_>) -> Result<Self> {
        match value {
            ValueRef::Text(v) => Ok(v.to_owned()),
            other => Err(mismatch(&other.to_owned(), "String")),
        }
    }
}

impl FromValue for Vec<u8> {
    #[inline]
    fn from_value(value: &Value) -> Result<Self> {
        match value {
            Value::Blob(v) => Ok(v.clone()),
            other => Err(mismatch(other, "Vec<u8>")),
        }
    }

    #[inline]
    fn from_value_ref(value: ValueRef<'_>) -> Result<Self> {
        match value {
            ValueRef::Blob(v) => Ok(v.to_vec()),
            other => Err(mismatch(&other.to_owned(), "Vec<u8>")),
        }
    }
}

impl FromValue for Value {
    #[inline]
    fn from_value(value: &Value) -> Result<Self> {
        Ok(value.clone())
    }
}

impl<T: FromValue> FromValue for Option<T> {
    #[inline]
    fn from_value(value: &Value) -> Result<Self> {
        match value {
            Value::Null => Ok(None),
            other => T::from_value(other).map(Some),
        }
    }

    #[inline]
    fn from_value_ref(value: ValueRef<'_>) -> Result<Self> {
        match value {
            ValueRef::Null => Ok(None),
            other => T::from_value_ref(other).map(Some),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn integers_convert_when_they_fit() {
        assert_eq!(i64::from_value(&Value::Int8(-3)).unwrap(), -3);
        assert_eq!(u8::from_value(&Value::Int64(255)).unwrap(), 255);
        assert_eq!(i64::from_value(&Value::UInt64(1 << 40)).unwrap(), 1 << 40);
        let error = u8::from_value(&Value::Int64(256)).unwrap_err();
        assert_eq!(error.kind(), ErrorKind::Type);
        assert!(i64::from_value(&Value::UInt64(u64::MAX)).is_err());
        assert!(u32::from_value(&Value::Int32(-1)).is_err());
        assert!(i64::from_value(&Value::Text("1".into())).is_err());
    }

    #[test]
    fn null_reads_only_into_option_or_value() {
        assert_eq!(Option::<i64>::from_value(&Value::Null).unwrap(), None);
        assert_eq!(
            Option::<String>::from_value(&Value::Text("a".into())).unwrap(),
            Some("a".into())
        );
        assert_eq!(Value::from_value(&Value::Null).unwrap(), Value::Null);
        let error = String::from_value(&Value::Null).unwrap_err();
        assert_eq!(error.kind(), ErrorKind::Type);
        assert!(error.message().contains("NULL"), "{error}");
    }

    #[test]
    fn rust_values_become_the_matching_variant() {
        assert_eq!(7i32.to_value(), Value::Int32(7));
        assert_eq!(7u32.to_value(), Value::Int64(7));
        assert_eq!("ada".to_value(), Value::Text("ada".into()));
        assert_eq!(b"\x01".as_slice().to_value(), Value::Blob(vec![1]));
        assert_eq!(None::<i64>.to_value(), Value::Null);
        assert_eq!(Some(2.5f64).to_value(), Value::Float64(2.5));
        assert_eq!(
            crate::params![1i64, "x"],
            [Value::Int64(1), Value::Text("x".into())]
        );
        assert!(crate::params![].is_empty());
    }
}
