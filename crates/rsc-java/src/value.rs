//! What every Java value can do, and "Object", which can be any of them.

use crate::{Obj, Str, s, throw_new};
use std::any::Any;
use std::cmp::Ordering;
use std::rc::Rc;

/// A value that Java sees as a reference: it can be null, compared, hashed and shown.
pub trait Java: Clone + 'static {
    fn null() -> Self;
    fn is_null(&self) -> bool;
    fn equals(&self, other: &Self) -> bool;
    fn hash_code(&self) -> i32;
    fn text(&self) -> Str;
    fn obj(&self) -> Object;
    /// The value as this type, or None if it is of another.
    fn from_object(o: &Object) -> Option<Self>;
    /// The value itself. An error if it is null, as calling a method on it is in Java.
    #[track_caller]
    fn known(&self) -> &Self {
        if self.is_null() {
            throw_new("NullPointerException", &std::panic::Location::caller().to_string());
        }
        self
    }
    /// For sorted maps and sets.
    fn order(&self, _other: &Self) -> Ordering {
        throw_new("ClassCastException", "Comparable")
    }
}

/// The null of whatever type is wanted.
pub fn null<T: Java>() -> T {
    T::null()
}

pub trait Other {
    fn any(&self) -> &dyn Any;
    fn same_as(&self, other: &Object) -> bool;
    fn hash(&self) -> i32;
    fn show(&self) -> Str;
}

impl<T: Java> Other for T {
    fn any(&self) -> &dyn Any {
        self
    }
    fn same_as(&self, other: &Object) -> bool {
        other.as_other::<T>().is_some_and(|o| Java::equals(self, &o))
    }
    fn hash(&self) -> i32 {
        Java::hash_code(self)
    }
    fn show(&self) -> Str {
        Java::text(self)
    }
}

#[derive(Clone, Default)]
pub enum Object {
    #[default]
    Null,
    Obj(Obj),
    Str(Str),
    Bool(bool),
    Byte(i8),
    Short(i16),
    Char(u16),
    Int(i32),
    Long(i64),
    Float(f32),
    Double(f64),
    /// Collections, arrays, enums.
    Other(Rc<dyn Other>),
}

impl Object {
    pub const CLASS: crate::ClassRef = crate::ClassRef(None);

    pub fn new() -> Object {
        Object::Null
    }
    pub fn other<T: Java>(value: &T) -> Object {
        if value.is_null() { Object::Null } else { Object::Other(Rc::new(value.clone())) }
    }
    pub fn as_other<T: Java>(&self) -> Option<T> {
        match self {
            Object::Other(o) => o.any().downcast_ref::<T>().cloned(),
            _ => None,
        }
    }
    #[track_caller]
    pub fn cast<T: Java>(&self) -> T {
        if let Object::Null = self {
            return T::null();
        }
        T::from_object(self).unwrap_or_else(|| throw_new("ClassCastException", std::any::type_name::<T>()))
    }
    pub fn is<T: Java>(&self) -> bool {
        !matches!(self, Object::Null) && T::from_object(self).is_some()
    }
    pub fn class(&self) -> crate::ClassRef {
        match self {
            Object::Obj(o) => o.class(),
            _ => crate::ClassRef(None),
        }
    }
    pub fn same(&self, other: &Object) -> bool {
        match (self, other) {
            (Object::Obj(a), Object::Obj(b)) => a.same(b),
            (Object::Null, Object::Null) => true,
            (Object::Null, _) | (_, Object::Null) => false,
            _ => Java::equals(self, other),
        }
    }
}

impl From<Obj> for Object {
    fn from(o: Obj) -> Object {
        if o.is_null() { Object::Null } else { Object::Obj(o) }
    }
}

impl Java for Object {
    fn null() -> Self {
        Object::Null
    }
    fn is_null(&self) -> bool {
        matches!(self, Object::Null)
    }
    fn equals(&self, other: &Self) -> bool {
        match (self, other) {
            (Object::Null, _) => throw_new("NullPointerException", "equals"),
            (Object::Obj(a), _) => match a.find::<fn(&Obj, &Object) -> bool>(crate::EQUALS) {
                Some(f) => f(a, other),
                None => matches!(other, Object::Obj(b) if a.same(b)),
            },
            (Object::Str(a), Object::Str(b)) => a.equals(b),
            (Object::Bool(a), Object::Bool(b)) => a == b,
            (Object::Byte(a), Object::Byte(b)) => a == b,
            (Object::Short(a), Object::Short(b)) => a == b,
            (Object::Char(a), Object::Char(b)) => a == b,
            (Object::Int(a), Object::Int(b)) => a == b,
            (Object::Long(a), Object::Long(b)) => a == b,
            (Object::Float(a), Object::Float(b)) => a == b,
            (Object::Double(a), Object::Double(b)) => a == b,
            (Object::Other(a), _) => a.same_as(other),
            _ => false,
        }
    }
    fn hash_code(&self) -> i32 {
        match self {
            Object::Null => throw_new("NullPointerException", "hashCode"),
            Object::Obj(o) => Java::hash_code(o),
            Object::Str(v) => Java::hash_code(v),
            Object::Bool(v) => Some(*v).hash_code(),
            Object::Byte(v) => Some(*v).hash_code(),
            Object::Short(v) => Some(*v).hash_code(),
            Object::Char(v) => Some(*v).hash_code(),
            Object::Int(v) => Some(*v).hash_code(),
            Object::Long(v) => Some(*v).hash_code(),
            Object::Float(v) => Some(*v).hash_code(),
            Object::Double(v) => Some(*v).hash_code(),
            Object::Other(v) => v.hash(),
        }
    }
    fn text(&self) -> Str {
        match self {
            Object::Null => s("null"),
            Object::Obj(o) => Java::text(o),
            Object::Str(v) => v.clone(),
            Object::Other(v) => v.show(),
            Object::Bool(v) => Str::of(v),
            Object::Byte(v) => Str::of(v),
            Object::Short(v) => Str::of(v),
            Object::Char(v) => Str::of(v),
            Object::Int(v) => Str::of(v),
            Object::Long(v) => Str::of(v),
            Object::Float(v) => Str::of(v),
            Object::Double(v) => Str::of(v),
        }
    }
    fn obj(&self) -> Object {
        self.clone()
    }
    fn from_object(o: &Object) -> Option<Self> {
        Some(o.clone())
    }
}

/// Numbers, characters and booleans. In a box ("Integer") they are an Option, where None is null.
pub trait Plain: Copy {
    fn obj(self) -> Object;
}

macro_rules! plain {
    ($($type:ty, $kind:ident, $hash:expr, $order:expr;)*) => {$(
        impl Plain for $type {
            fn obj(self) -> Object {
                Object::$kind(self)
            }
        }
        impl From<$type> for Object {
            fn from(v: $type) -> Object {
                Object::$kind(v)
            }
        }
        impl Java for Option<$type> {
            fn null() -> Self {
                None
            }
            fn is_null(&self) -> bool {
                self.is_none()
            }
            fn equals(&self, other: &Self) -> bool {
                if self.is_none() {
                    throw_new("NullPointerException", "equals");
                }
                self == other
            }
            fn hash_code(&self) -> i32 {
                let hash: fn($type) -> i32 = $hash;
                hash(self.unwrap_or_else(|| throw_new("NullPointerException", "hashCode")))
            }
            fn text(&self) -> Str {
                match self {
                    Some(v) => Str::of(v),
                    None => s("null"),
                }
            }
            fn obj(&self) -> Object {
                self.map_or(Object::Null, Object::$kind)
            }
            fn from_object(o: &Object) -> Option<Self> {
                match o {
                    Object::$kind(v) => Some(Some(*v)),
                    _ => None,
                }
            }
            fn order(&self, other: &Self) -> Ordering {
                let order: fn($type, $type) -> Ordering = $order;
                match (self, other) {
                    (Some(a), Some(b)) => order(*a, *b),
                    _ => throw_new("NullPointerException", "compareTo"),
                }
            }
        }
        impl Same for Option<$type> {
            fn same(&self, other: &Self) -> bool {
                self == other
            }
        }
    )*};
}

/// "==" between two boxed numbers. Java only promises that for small ones; here it is about the number.
pub trait Same {
    fn same(&self, other: &Self) -> bool;
}

plain! {
    bool, Bool, |v| if v { 1231 } else { 1237 }, |a, b| a.cmp(&b);
    i8, Byte, |v| v as i32, |a, b| a.cmp(&b);
    i16, Short, |v| v as i32, |a, b| a.cmp(&b);
    u16, Char, |v| v as i32, |a, b| a.cmp(&b);
    i32, Int, |v| v, |a, b| a.cmp(&b);
    i64, Long, |v| (v ^ ((v as u64) >> 32) as i64) as i32, |a, b| a.cmp(&b);
    f32, Float, |v| v.to_bits() as i32, |a, b| a.total_cmp(&b);
    f64, Double, |v| { let b = v.to_bits(); (b ^ (b >> 32)) as i32 }, |a, b| a.total_cmp(&b);
}

/// For methods that give nothing back.
impl Java for () {
    fn null() -> Self {}
    fn is_null(&self) -> bool {
        true
    }
    fn equals(&self, _: &Self) -> bool {
        true
    }
    fn hash_code(&self) -> i32 {
        0
    }
    fn text(&self) -> Str {
        s("")
    }
    fn obj(&self) -> Object {
        Object::Null
    }
    fn from_object(_: &Object) -> Option<Self> {
        Some(())
    }
}
