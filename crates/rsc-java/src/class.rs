//! Objects. A Java class becomes a handle: a pointer to a shared object, or null.
//!
//! The fields of a class begin with those of its parent, so that a handle of any class that an object is of finds its own at
//! the same place. A method that something overrides is looked up by number in the tables of the object's class.

use crate::{Array, Java, Object, Str, s, throw_new};
use std::any::Any;
use std::cell::RefCell;
use std::rc::Rc;

/// A field, or a static variable.
#[derive(Default)]
pub struct Field<T>(RefCell<T>);

impl<T: Clone> Field<T> {
    pub fn new(value: T) -> Self {
        Field(RefCell::new(value))
    }
    pub fn get(&self) -> T {
        self.0.borrow().clone()
    }
    pub fn set(&self, value: T) {
        // The old value goes only after the borrow has ended, as dropping it may run into this field again.
        let old = self.0.replace(value);
        drop(old);
    }
}

impl<T: Copy + std::ops::Add<Output = T> + std::ops::Sub<Output = T>> Field<T> {
    pub fn add(&self, by: T) {
        let now = *self.0.borrow();
        *self.0.borrow_mut() = now + by;
    }
    pub fn sub(&self, by: T) {
        let now = *self.0.borrow();
        *self.0.borrow_mut() = now - by;
    }
}

pub struct Class {
    pub name: &'static str,
    pub parent: ClassRef,
    pub interfaces: &'static [ClassRef],
    pub fields: fn() -> Box<dyn Any>,
    pub methods: &'static [(u32, &'static (dyn Any + Sync))],
}

#[derive(Clone, Copy, Default)]
pub struct ClassRef(pub Option<&'static Class>);

impl ClassRef {
    pub const CLASS: ClassRef = ClassRef(None);
    fn class(self) -> &'static Class {
        self.0.unwrap_or_else(|| throw_new("NullPointerException", "class"))
    }
    pub fn same(&self, other: &ClassRef) -> bool {
        match (self.0, other.0) {
            (Some(a), Some(b)) => std::ptr::eq(a, b),
            (None, None) => true,
            _ => false,
        }
    }
    pub fn get_name(&self) -> Str {
        s(self.class().name)
    }
    /// Making an object of a class that is only known at run time, for those whose constructors do nothing.
    pub fn get_constructor(self) -> ClassRef {
        self
    }
    pub fn new_instance(self) -> Object {
        Obj::create(self).obj()
    }
    pub fn get_simple_name(&self) -> Str {
        s(self.class().name.rsplit(['.', '$']).next().unwrap_or(""))
    }
    /// Whether objects of this class are also of the other.
    pub fn is_a(self, other: ClassRef) -> bool {
        self.same(&other) || self.0.is_some_and(|c| c.parent.is_a(other) || c.interfaces.iter().any(|i| i.is_a(other)))
    }
}

/// An object, with the fields of its class.
pub struct Instance {
    class: &'static Class,
    fields: Box<dyn Any>,
}

/// A handle that says nothing about the class. All others can be used as one.
#[derive(Clone, Default)]
#[repr(transparent)]
pub struct Obj(Option<Rc<Instance>>);

/// The numbers of the methods that every Java object has.
pub const EQUALS: u32 = 1;
pub const HASH_CODE: u32 = 2;
pub const TO_STRING: u32 = 3;
/// Only of those that are Comparable, with others of their class.
pub const COMPARE_TO: u32 = 4;

impl Obj {
    pub const NULL: Obj = Obj(None);

    pub fn create(class: ClassRef) -> Obj {
        let class = class.class();
        Obj(Some(Rc::new(Instance { class, fields: (class.fields)() })))
    }

    #[inline]
    #[track_caller]
    fn instance(&self) -> &Instance {
        match &self.0 {
            Some(i) => i,
            None => throw_new("NullPointerException", &std::panic::Location::caller().to_string()),
        }
    }

    /// The fields that every object of this class has.
    #[inline]
    #[track_caller]
    pub fn fields<T: Handle>(&self) -> &T::Fields {
        let instance = self.instance();
        let want: *const Class = T::THE_CLASS.0.map_or(std::ptr::null(), |c| c);
        let mut at = instance.class;
        while !std::ptr::eq(at, want) {
            at = at.parent.0.expect("an object of this class");
        }
        // Sound: the object is of this class, as was just seen. "class!" makes the fields of a class (repr(C)) begin with
        // those of its parent, and makes objects only with the fields of their own class.
        unsafe { &*(&*instance.fields as *const dyn Any as *const T::Fields) }
    }

    /// The method with this number, unless no class of the object has one.
    #[track_caller]
    pub fn find<F: Copy + 'static>(&self, id: u32) -> Option<F> {
        let mut at = Some(self.instance().class);
        while let Some(c) = at {
            if let Some((_, f)) = c.methods.iter().find(|m| m.0 == id) {
                return Some(*(*f as &dyn Any).downcast_ref::<F>().unwrap_or_else(|| panic!("method {id} of {} has another shape", c.name)));
            }
            at = c.parent.0;
        }
        None
    }

    pub fn obj_ref(&self) -> &Obj {
        self
    }
    pub fn of(obj: &Obj) -> &Obj {
        obj
    }
    /// Whether both are the same object, or both null.
    pub fn same(&self, other: &Obj) -> bool {
        match (&self.0, &other.0) {
            (Some(a), Some(b)) => Rc::ptr_eq(a, b),
            (None, None) => true,
            _ => false,
        }
    }
    #[track_caller]
    pub fn class(&self) -> ClassRef {
        ClassRef(Some(self.instance().class))
    }
    pub fn class_or_null(&self) -> ClassRef {
        ClassRef(self.0.as_ref().map(|i| i.class))
    }
    pub fn address(&self) -> usize {
        self.0.as_ref().map_or(0, |i| Rc::as_ptr(i) as usize)
    }
    /// The same object as another of its classes, where that is known to be right.
    pub fn up<T: Handle>(&self) -> T {
        T::of(self).clone()
    }
    pub fn is<T: Java>(&self) -> bool {
        self.0.is_some() && T::from_object(&Object::Obj(self.clone())).is_some()
    }
    pub fn cast<T: Java>(&self) -> T {
        Object::from(self.clone()).cast()
    }
}

/// What the macros below give every handle.
///
/// # Safety
///
/// `Fields` has to be what `THE_CLASS` makes for its objects, and has to begin with the `Fields` of the class's parent.
pub unsafe trait Handle: Java {
    type Fields: Default + 'static;
    const THE_CLASS: ClassRef;
    fn of(obj: &Obj) -> &Self;
}

unsafe impl Handle for Obj {
    type Fields = ();
    const THE_CLASS: ClassRef = ClassRef(None);
    fn of(obj: &Obj) -> &Self {
        obj
    }
}

/// A handle for a class or an interface, and what all of them can do.
#[macro_export]
macro_rules! handle {
    ($name:ident, $parent:ident) => {
        #[derive(Clone, Default)]
        #[repr(transparent)]
        pub struct $name($crate::Obj);

        impl $crate::Deref for $name {
            type Target = $parent;
            fn deref(&self) -> &$parent {
                <$parent>::of(&self.0)
            }
        }

        impl $name {
            pub const CLASS: $crate::ClassRef = <$name as $crate::Handle>::THE_CLASS;
            pub fn of(obj: &$crate::Obj) -> &$name {
                // Sound: a handle is nothing but an Obj (repr(transparent)).
                unsafe { &*(obj as *const $crate::Obj as *const $name) }
            }
        }

        impl $crate::Java for $name {
            fn null() -> Self {
                Self::default()
            }
            fn is_null(&self) -> bool {
                self.0.is_null()
            }
            fn equals(&self, other: &Self) -> bool {
                $crate::Java::equals(&self.0, &other.0)
            }
            fn hash_code(&self) -> i32 {
                $crate::Java::hash_code(&self.0)
            }
            fn text(&self) -> $crate::Str {
                $crate::Java::text(&self.0)
            }
            fn obj(&self) -> $crate::Object {
                $crate::Java::obj(&self.0)
            }
            fn from_object(o: &$crate::Object) -> Option<Self> {
                match o {
                    $crate::Object::Obj(o) if o.class_or_null().is_a(Self::CLASS) => Some($name(o.clone())),
                    _ => None,
                }
            }
            fn order(&self, other: &Self) -> std::cmp::Ordering {
                $crate::Java::order(&self.0, &other.0)
            }
        }
    };
}

#[macro_export]
macro_rules! class {
    ($(#[$note:meta])* pub $name:ident($fields:ident): $parent:ident, $java:literal [$($interface:ident),*] { $($(#[$about:meta])* $field:ident: $type:ty,)* }
     methods { $($id:ident: $shape:ty = $body:expr;)* }) => {
        $crate::handle!($name, $parent);

        #[derive(Default)]
        #[repr(C)]
        pub struct $fields {
            _parent: <$parent as $crate::Handle>::Fields,
            $($(#[$about])* pub $field: $crate::Field<$type>,)*
        }

        unsafe impl $crate::Handle for $name {
            type Fields = $fields;
            const THE_CLASS: $crate::ClassRef = {
                static THE: $crate::Class = $crate::Class {
                    name: $java,
                    parent: <$parent as $crate::Handle>::THE_CLASS,
                    interfaces: &[$(<$interface as $crate::Handle>::THE_CLASS),*],
                    fields: || Box::new($fields::default()),
                    methods: &[$(($id, { const F: $shape = $body; &F })),*],
                };
                $crate::ClassRef(Some(&THE))
            };
            fn of(obj: &$crate::Obj) -> &Self {
                $name::of(obj)
            }
        }

        impl $name {
            /// An object with nothing in its fields yet.
            pub fn create() -> Self {
                $name($crate::Obj::create(Self::CLASS))
            }
            #[inline]
            #[track_caller]
            pub fn f(&self) -> &$fields {
                self.0.fields::<$name>()
            }
        }
    };
}

#[macro_export]
macro_rules! interface {
    (pub $name:ident $java:literal [$($interface:ident),*]) => {
        $crate::handle!($name, Obj);

        unsafe impl $crate::Handle for $name {
            type Fields = ();
            const THE_CLASS: $crate::ClassRef = {
                static THE: $crate::Class = $crate::Class {
                    name: $java,
                    parent: $crate::ClassRef(None),
                    interfaces: &[$(<$interface as $crate::Handle>::THE_CLASS),*],
                    fields: || Box::new(()),
                    methods: &[],
                };
                $crate::ClassRef(Some(&THE))
            };
            fn of(obj: &$crate::Obj) -> &Self {
                $name::of(obj)
            }
        }
    };
}

/// An enum. Its constants are numbers, and their fields are in a table that is filled in on first use.
#[macro_export]
macro_rules! java_enum {
    (pub $name:ident($fields:ident) $java:literal [$($interface:ident),*] { $($field:ident: $type:ty,)* }
     constants { $($constant:ident = $at:literal => $init:expr;)* }) => {
        #[derive(Clone, Copy, PartialEq, Eq)]
        pub struct $name(pub u16);

        #[derive(Default)]
        pub struct $fields {
            $(pub $field: $crate::Field<$type>,)*
        }

        #[allow(non_upper_case_globals)]
        impl $name {
            $(pub const $constant: $name = $name($at);)*
            const ALL: &'static [(&'static str, fn(&$name))] = &[$((stringify!($constant), $init)),*];
            pub const CLASS: $crate::ClassRef = {
                static THE: $crate::Class = $crate::Class {
                    name: $java,
                    parent: $crate::ClassRef(None),
                    interfaces: &[],
                    fields: || Box::new(()),
                    methods: &[],
                };
                $crate::ClassRef(Some(&THE))
            };

            pub fn f(&self) -> &'static $fields {
                thread_local! {
                    static TABLE: (&'static [$fields], std::cell::Cell<bool>) =
                        (Box::leak($name::ALL.iter().map(|_| $fields::default()).collect()), std::cell::Cell::new(false));
                }
                let table = TABLE.with(|t| {
                    if !t.1.replace(true) {
                        for (i, constant) in $name::ALL.iter().enumerate() {
                            (constant.1)(&$name(i as u16));
                        }
                    }
                    t.0
                });
                match table.get(self.0 as usize) {
                    Some(f) => f,
                    None => $crate::throw_new("NullPointerException", $java),
                }
            }
            pub fn values() -> $crate::Array<$name> {
                $crate::Array::from_vec((0..$name::ALL.len()).map(|i| $name(i as u16)).collect())
            }
            pub fn value_of(name: &$crate::Str) -> $name {
                match $name::ALL.iter().position(|c| c.0 == name.str()) {
                    Some(i) => $name(i as u16),
                    None => $crate::throw_new("IllegalArgumentException", name.str()),
                }
            }
            pub fn name_of(self) -> $crate::Str {
                $crate::s($name::ALL[self.checked().0 as usize].0)
            }
            pub fn ordinal(self) -> i32 {
                self.checked().0 as i32
            }
            /// The value itself. An error if it is null.
            pub fn checked(self) -> $name {
                *$crate::Java::known(&self)
            }
            pub fn same(self, other: &$name) -> bool {
                self == *other
            }
        }

        impl Default for $name {
            fn default() -> Self {
                $name(u16::MAX)
            }
        }

        impl $crate::Java for $name {
            fn null() -> Self {
                Self::default()
            }
            fn is_null(&self) -> bool {
                self.0 == u16::MAX
            }
            fn equals(&self, other: &Self) -> bool {
                if self.is_null() {
                    $crate::throw_new("NullPointerException", $java);
                }
                self == other
            }
            fn hash_code(&self) -> i32 {
                self.0 as i32
            }
            fn text(&self) -> $crate::Str {
                if self.is_null() { $crate::s("null") } else { self.name_of() }
            }
            fn obj(&self) -> $crate::Object {
                $crate::Object::other(self)
            }
            fn from_object(o: &$crate::Object) -> Option<Self> {
                o.as_other()
            }
            fn order(&self, other: &Self) -> std::cmp::Ordering {
                self.0.cmp(&other.0)
            }
        }
    };
}

/// A static variable, made on first use.
#[macro_export]
macro_rules! static_field {
    ($type:ty = $value:expr) => {{
        thread_local! {
            static IT: &'static $crate::Field<$type> = Box::leak(Box::new($crate::Field::new($value)));
        }
        IT.with(|f| *f)
    }};
}

/// Runs the code the first time only.
#[macro_export]
macro_rules! once {
    ($($code:tt)*) => {{
        thread_local! {
            static DONE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
        }
        if !DONE.with(|d| d.replace(true)) {
            $($code)*
        }
    }};
}

impl Java for Obj {
    fn null() -> Self {
        Obj(None)
    }
    fn is_null(&self) -> bool {
        self.0.is_none()
    }
    fn equals(&self, other: &Self) -> bool {
        match self.find::<fn(&Obj, &Object) -> bool>(EQUALS) {
            Some(f) => f(self, &other.obj()),
            None => self.same(other),
        }
    }
    fn hash_code(&self) -> i32 {
        match self.find::<fn(&Obj) -> i32>(HASH_CODE) {
            Some(f) => f(self),
            None => (self.address() >> 4) as i32,
        }
    }
    fn order(&self, other: &Self) -> std::cmp::Ordering {
        match self.find::<fn(&Obj, &Obj) -> i32>(COMPARE_TO) {
            Some(f) => f(self, other).cmp(&0),
            None => throw_new("ClassCastException", "Comparable"),
        }
    }
    fn text(&self) -> Str {
        if self.is_null() {
            return s("null");
        }
        match self.find::<fn(&Obj) -> Str>(TO_STRING) {
            Some(f) => f(self),
            None => self.class().get_name(),
        }
    }
    fn obj(&self) -> Object {
        Object::from(self.clone())
    }
    fn from_object(o: &Object) -> Option<Self> {
        match o {
            Object::Obj(o) => Some(o.clone()),
            _ => None,
        }
    }
}

impl Java for ClassRef {
    fn null() -> Self {
        ClassRef(None)
    }
    fn is_null(&self) -> bool {
        self.0.is_none()
    }
    fn equals(&self, other: &Self) -> bool {
        self.same(other)
    }
    fn hash_code(&self) -> i32 {
        self.0.map_or(0, |c| (c as *const Class as usize >> 4) as i32)
    }
    fn text(&self) -> Str {
        Str::from(format!("class {}", self.class().name))
    }
    fn obj(&self) -> Object {
        Object::other(self)
    }
    fn from_object(o: &Object) -> Option<Self> {
        o.as_other()
    }
}

/// Stands for java.lang.reflect.Array.
pub struct Reflect;
impl Reflect {
    pub fn get_length<T: Java>(array: &Array<T>) -> i32 {
        array.len()
    }
}
