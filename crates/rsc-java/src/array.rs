//! Arrays: of a fixed length, shared, and possibly null.

use crate::{Java, List, Object, Str, s, throw_new};
use std::cell::RefCell;
use std::rc::Rc;

pub struct Array<T>(Option<Rc<RefCell<Vec<T>>>>);

impl<T> Clone for Array<T> {
    fn clone(&self) -> Self {
        Array(self.0.clone())
    }
}
impl<T> Default for Array<T> {
    fn default() -> Self {
        Array(None)
    }
}

/// An array with these things in it.
#[macro_export]
macro_rules! arr {
    ([$($item:expr),* $(,)?]) => {
        $crate::Array::from_vec(vec![$($item),*])
    };
}

impl<T: Clone> Array<T> {
    pub const CLASS: crate::ClassRef = crate::ClassRef(None);

    pub fn from_vec(items: Vec<T>) -> Self {
        Array(Some(Rc::new(RefCell::new(items))))
    }
    pub fn of<const N: usize>(items: [T; N]) -> Self {
        Self::from_vec(items.into())
    }
    pub fn new(length: i32) -> Self
    where
        T: Default,
    {
        Self::filled(length, T::default)
    }
    pub fn filled(length: i32, make: impl Fn() -> T) -> Self {
        if length < 0 {
            throw_new("NegativeArraySizeException", &length.to_string());
        }
        Self::from_vec((0..length).map(|_| make()).collect())
    }
    #[track_caller]
    pub fn cells(&self) -> &RefCell<Vec<T>> {
        match &self.0 {
            Some(a) => a,
            None => throw_new("NullPointerException", &std::panic::Location::caller().to_string()),
        }
    }
    #[track_caller]
    pub fn len(&self) -> i32 {
        self.cells().borrow().len() as i32
    }
    #[track_caller]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
    fn outside(&self, at: i32) -> ! {
        throw_new("ArrayIndexOutOfBoundsException", &format!("Index {at} out of bounds for length {}", self.len()))
    }
    #[track_caller]
    pub fn at(&self, at: i32) -> T {
        let found = self.cells().borrow().get(at as usize).cloned();
        found.unwrap_or_else(|| self.outside(at))
    }
    #[track_caller]
    pub fn set(&self, at: i32, value: T) {
        let old = self.cells().borrow_mut().get_mut(at as usize).map(|place| std::mem::replace(place, value));
        if old.is_none() {
            self.outside(at);
        }
    }
    pub fn add(&self, at: i32, by: T)
    where
        T: std::ops::Add<Output = T>,
    {
        self.set(at, self.at(at) + by);
    }
    pub fn sub(&self, at: i32, by: T)
    where
        T: std::ops::Sub<Output = T>,
    {
        self.set(at, self.at(at) - by);
    }
    /// Goes through the array as "for" does: what changes on the way is seen.
    pub fn each(&self) -> impl Iterator<Item = T> + use<T> {
        let of = self.clone();
        let length = self.len();
        (0..length).map(move |i| of.at(i))
    }
    pub fn to_vec(&self) -> Vec<T> {
        self.cells().borrow().clone()
    }
    pub fn copy(&self) -> Array<T> {
        Self::from_vec(self.to_vec())
    }
    pub fn same(&self, other: &Array<T>) -> bool {
        match (&self.0, &other.0) {
            (Some(a), Some(b)) => Rc::ptr_eq(a, b),
            (None, None) => true,
            _ => false,
        }
    }
}

impl<T: Java> Array<T> {
    /// The same things as an array of "Object".
    pub fn array_of(&self) -> Array<Object> {
        Array::from_vec(self.each().map(|i| i.obj()).collect())
    }
    pub fn list(&self) -> List<T> {
        List::from_vec(self.to_vec())
    }
    /// What a collection's `toArray` does with the array it is given.
    pub(crate) fn filled_with(&self, items: Vec<T>) -> Array<T> {
        let length = self.len() as usize;
        if items.len() > length {
            return Array::from_vec(items);
        }
        if items.len() < length {
            self.set(items.len() as i32, T::null());
        }
        for (i, item) in items.into_iter().enumerate() {
            self.set(i as i32, item);
        }
        self.clone()
    }
}

impl<T: Clone + 'static> Java for Array<T> {
    fn null() -> Self {
        Array(None)
    }
    fn is_null(&self) -> bool {
        self.0.is_none()
    }
    fn equals(&self, other: &Self) -> bool {
        self.same(other)
    }
    fn hash_code(&self) -> i32 {
        self.0.as_ref().map_or(0, |a| Rc::as_ptr(a) as *const () as usize as i32)
    }
    fn text(&self) -> Str {
        s("[array]")
    }
    fn obj(&self) -> Object {
        Object::other(self)
    }
    fn from_object(o: &Object) -> Option<Self> {
        o.as_other()
    }
}
