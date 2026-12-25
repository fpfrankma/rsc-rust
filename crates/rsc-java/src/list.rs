//! Lists, queues and what goes through them.

use crate::{Array, Java, Map, Object, Set, Str, throw_new};
use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::rc::Rc;

/// ArrayList, LinkedList, queues and "Collection". A CopyOnWriteArrayList may change while something goes through it.
pub struct List<T>(Option<Rc<Items<T>>>);

struct Items<T> {
    items: RefCell<VecDeque<T>>,
    changes: Cell<u32>,
    copy_on_write: bool,
}

impl<T> Clone for List<T> {
    fn clone(&self) -> Self {
        List(self.0.clone())
    }
}
impl<T> Default for List<T> {
    fn default() -> Self {
        List(None)
    }
}

impl<T: Java> List<T> {
    pub fn new() -> Self {
        Self::from_vec(Vec::new())
    }
    pub fn copy_on_write() -> Self {
        List(Some(Rc::new(Items { items: RefCell::default(), changes: Cell::new(0), copy_on_write: true })))
    }
    pub fn from_vec(items: Vec<T>) -> Self {
        List(Some(Rc::new(Items { items: RefCell::new(items.into()), changes: Cell::new(0), copy_on_write: false })))
    }
    /// new ArrayList(other)
    pub fn new_collection(other: &impl Many<T>) -> Self {
        Self::from_vec(other.all())
    }
    #[track_caller]
    fn it(&self) -> &Items<T> {
        match &self.0 {
            Some(l) => l,
            None => throw_new("NullPointerException", &std::panic::Location::caller().to_string()),
        }
    }
    fn change<R>(&self, how: impl FnOnce(&mut VecDeque<T>) -> R) -> R {
        let it = self.it();
        it.changes.set(it.changes.get() + 1);
        how(&mut it.items.borrow_mut())
    }
    fn outside(&self, at: i32) -> ! {
        throw_new("IndexOutOfBoundsException", &format!("Index {at} out of bounds for length {}", self.size()))
    }

    #[track_caller]
    pub fn size(&self) -> i32 {
        self.it().items.borrow().len() as i32
    }
    pub fn is_empty(&self) -> bool {
        self.size() == 0
    }
    #[track_caller]
    pub fn get(&self, at: i32) -> T {
        let found = self.it().items.borrow().get(at as usize).cloned();
        found.unwrap_or_else(|| self.outside(at))
    }
    pub fn set(&self, at: i32, value: &T) -> T {
        if at < 0 || at >= self.size() {
            self.outside(at);
        }
        std::mem::replace(&mut self.it().items.borrow_mut()[at as usize], value.clone())
    }
    pub fn add(&self, value: &T) -> bool {
        self.change(|l| l.push_back(value.clone()));
        true
    }
    pub fn insert(&self, at: i32, value: &T) {
        if at < 0 || at > self.size() {
            self.outside(at);
        }
        self.change(|l| l.insert(at as usize, value.clone()));
    }
    pub fn add_all(&self, other: &impl Many<T>) -> bool {
        let all = other.all();
        let any = !all.is_empty();
        self.change(|l| l.extend(all));
        any
    }
    pub fn add_first(&self, value: &T) {
        self.change(|l| l.push_front(value.clone()));
    }
    pub fn offer_first(&self, value: &T) -> bool {
        self.add_first(value);
        true
    }
    pub fn add_last(&self, value: &T) {
        self.add(value);
    }
    pub fn remove_at(&self, at: i32) -> T {
        if at < 0 || at >= self.size() {
            self.outside(at);
        }
        self.change(|l| l.remove(at as usize)).unwrap_or_else(T::null)
    }
    pub fn remove(&self, value: &T) -> bool {
        let at = self.index_of(value);
        if at >= 0 {
            self.change(|l| l.remove(at as usize));
        }
        at >= 0
    }
    /// The first thing, which goes from the list. An error if there is none.
    pub fn remove_if(&self, is: impl Fn(&T) -> bool) -> bool {
        let before = self.size();
        for item in self.each().filter(|x| is(x)).collect::<Vec<T>>() {
            self.remove(&item);
        }
        self.size() != before
    }
    pub fn remove_all(&self, others: &impl Many<T>) -> bool {
        let others = List::new_collection(others);
        self.remove_if(|x| others.contains(x))
    }
    pub fn remove_first(&self) -> T {
        self.change(|l| l.pop_front()).unwrap_or_else(|| throw_new("NoSuchElementException", ""))
    }
    pub fn remove_last(&self) -> T {
        self.remove_first()
    }
    pub fn poll(&self) -> T {
        self.change(|l| l.pop_front()).unwrap_or_else(T::null)
    }
    pub fn peek(&self) -> T {
        self.it().items.borrow().front().cloned().unwrap_or_else(T::null)
    }
    pub fn peek_last(&self) -> T {
        self.it().items.borrow().back().cloned().unwrap_or_else(T::null)
    }
    pub fn get_first(&self) -> T {
        if self.is_empty() { throw_new("NoSuchElementException", "") } else { self.peek() }
    }
    pub fn get_last(&self) -> T {
        if self.is_empty() { throw_new("NoSuchElementException", "") } else { self.peek_last() }
    }
    pub fn clear(&self) {
        let old = self.change(std::mem::take);
        drop(old);
    }
    pub fn index_of(&self, value: &T) -> i32 {
        let null = value.is_null();
        self.all().iter().position(|x| if null || x.is_null() { null && x.is_null() } else { value.equals(x) }).map_or(-1, |i| i as i32)
    }
    pub fn contains(&self, value: &T) -> bool {
        self.index_of(value) >= 0
    }
    pub fn contains_all(&self, other: &impl Many<T>) -> bool {
        other.all().iter().all(|x| self.contains(x))
    }
    pub fn sub_list(&self, from: i32, to: i32) -> List<T> {
        if from < 0 || to > self.size() || from > to {
            self.outside(to);
        }
        List::from_vec(self.it().items.borrow().range(from as usize..to as usize).cloned().collect())
    }
    pub fn to_array(&self) -> Array<T> {
        Array::from_vec(self.all())
    }
    /// Fills this array if everything fits into it, with a null after the last. Otherwise it is left alone and the answer
    /// is a new one.
    pub fn to_array_in(&self, to: &Array<T>) -> Array<T> {
        to.filled_with(self.all())
    }
    /// Another list type of the same things.
    pub fn list_of<U: Java>(&self) -> List<U> {
        List::from_vec(self.all().iter().map(|x| x.obj().cast()).collect())
    }
    pub fn sort(&self, by: impl Compare<T>) {
        let mut all = self.all();
        if all.len() < 32 {
            sort_short(&mut all, |a, b| by.compare(a, b));
        } else {
            all.sort_by(|a, b| by.compare(a, b).cmp(&0));
        }
        self.change(|l| *l = all.into());
    }
    pub fn for_each(&self, mut run: impl FnMut(&T)) {
        self.each().for_each(|x| run(&x));
    }
    pub fn stream(&self) -> Stream<T> {
        Stream(self.all())
    }
    pub fn parallel_stream(&self) -> Stream<T> {
        self.stream()
    }
    pub fn iterator(&self) -> Iter<T> {
        self.list_iterator(0)
    }
    pub fn list_iterator(&self, at: i32) -> Iter<T> {
        let of = if self.it().copy_on_write { List::from_vec(self.all()) } else { self.clone() };
        let changes = of.it().changes.get();
        Iter(Rc::new(Way { of, at: Cell::new(at), last: Cell::new(-1), changes: Cell::new(changes), removed: None }))
    }
    /// Goes through the list as "for" does. Changing the list on the way is an error, as in Java.
    pub fn each(&self) -> impl Iterator<Item = T> + use<T> {
        let way = self.iterator();
        std::iter::from_fn(move || way.has_next().then(|| way.next()))
    }
    pub fn same(&self, other: &List<T>) -> bool {
        match (&self.0, &other.0) {
            (Some(a), Some(b)) => Rc::ptr_eq(a, b),
            (None, None) => true,
            _ => false,
        }
    }
}

/// Anything that has things to give: lists, sets.
pub trait Many<T> {
    fn all(&self) -> Vec<T>;
}
impl<T: Java> Many<T> for List<T> {
    #[track_caller]
    fn all(&self) -> Vec<T> {
        self.it().items.borrow().iter().cloned().collect()
    }
}
impl<T: Java> Many<T> for Set<T> {
    fn all(&self) -> Vec<T> {
        self.to_vec()
    }
}

impl<T: Java> Java for List<T> {
    fn null() -> Self {
        List(None)
    }
    fn is_null(&self) -> bool {
        self.0.is_none()
    }
    fn equals(&self, other: &Self) -> bool {
        let (a, b) = (self.all(), other.all());
        a.len() == b.len() && a.iter().zip(&b).all(|(a, b)| if a.is_null() { b.is_null() } else { a.equals(b) })
    }
    fn hash_code(&self) -> i32 {
        self.all().iter().fold(1, |h: i32, x| h.wrapping_mul(31).wrapping_add(x.hash_code()))
    }
    fn text(&self) -> Str {
        let all: Vec<String> = self.all().iter().map(|x| x.text().str().to_string()).collect();
        Str::from(format!("[{}]", all.join(", ")))
    }
    fn obj(&self) -> Object {
        Object::other(self)
    }
    fn from_object(o: &Object) -> Option<Self> {
        o.as_other()
    }
}

/// Iterator and ListIterator.
pub struct Iter<T: 'static>(Rc<Way<T>>);

/// What else a removal does, for a set or a map.
type Removed<T> = Box<dyn Fn(&T)>;

struct Way<T: 'static> {
    of: List<T>,
    at: Cell<i32>,
    last: Cell<i32>,
    changes: Cell<u32>,
    removed: Option<Removed<T>>,
}

impl<T> Clone for Iter<T> {
    fn clone(&self) -> Self {
        Iter(self.0.clone())
    }
}

impl<T: Java> Iter<T> {
    pub fn over(all: Vec<T>, removed: impl Fn(&T) + 'static) -> Self {
        Iter(Rc::new(Way { of: List::from_vec(all), at: Cell::new(0), last: Cell::new(-1), changes: Cell::new(0), removed: Some(Box::new(removed)) }))
    }
    fn unchanged(&self) {
        if self.0.of.it().changes.get() != self.0.changes.get() {
            throw_new("ConcurrentModificationException", "");
        }
    }
    pub fn has_next(&self) -> bool {
        self.0.at.get() != self.0.of.size()
    }
    pub fn has_previous(&self) -> bool {
        self.0.at.get() > 0
    }
    #[allow(clippy::should_implement_trait)]
    pub fn next(&self) -> T {
        self.unchanged();
        let at = self.0.at.get();
        if at >= self.0.of.size() {
            throw_new("NoSuchElementException", "");
        }
        self.0.at.set(at + 1);
        self.0.last.set(at);
        self.0.of.get(at)
    }
    pub fn previous(&self) -> T {
        self.unchanged();
        let at = self.0.at.get() - 1;
        if at < 0 {
            throw_new("NoSuchElementException", "");
        }
        self.0.at.set(at);
        self.0.last.set(at);
        self.0.of.get(at)
    }
    /// Takes out what was given last.
    pub fn remove(&self) {
        let last = self.0.last.replace(-1);
        if last < 0 {
            throw_new("IllegalStateException", "remove");
        }
        self.unchanged();
        let gone = self.0.of.remove_at(last);
        self.0.changes.set(self.0.of.it().changes.get());
        if last < self.0.at.get() {
            self.0.at.set(self.0.at.get() - 1);
        }
        if let Some(removed) = &self.0.removed {
            removed(&gone);
        }
    }
    pub fn remove_last(&self) {
        self.remove();
    }
}

/// The things of a list on their way through filters.
pub struct Stream<T>(pub Vec<T>);

impl<T: Java> Stream<T> {
    pub fn filter(self, keep: impl Fn(&T) -> bool) -> Self {
        Stream(self.0.into_iter().filter(|x| keep(x)).collect())
    }
    pub fn map<U>(self, to: impl Fn(&T) -> U) -> Stream<U> {
        Stream(self.0.iter().map(to).collect())
    }
    pub fn for_each(self, run: impl FnMut(&T)) {
        self.0.iter().for_each(run);
    }
    pub fn any_match(self, is: impl Fn(&T) -> bool) -> bool {
        self.0.iter().any(is)
    }
    pub fn count(self) -> i64 {
        self.0.len() as i64
    }
    pub fn find_first(self) -> Optional<T> {
        self.0.into_iter().next().map_or(Optional::empty(), |x| Optional::of(&x))
    }
    pub fn to_array(self) -> Array<T> {
        Array::from_vec(self.0)
    }
    pub fn list(self) -> List<T> {
        List::from_vec(self.0)
    }
    pub fn of(all: &Array<T>) -> Self {
        Stream(all.to_vec())
    }
    pub fn flat_map<U: Java>(self, to: impl Fn(&T) -> Stream<U>) -> Stream<U> {
        Stream(self.0.iter().flat_map(|x| to(x).0).collect())
    }
    pub fn collect<C>(self, how: &Collector<T, C>) -> C {
        (how.0)(self.0)
    }
}

/// What to make of the things in a stream.
pub struct Collector<T, C>(fn(Vec<T>) -> C);
pub struct Collectors;
impl Collectors {
    pub fn to_set<T: Java>() -> Collector<T, Set<T>> {
        Collector(Set::from_vec)
    }
    pub fn to_list<T: Java>() -> Collector<T, List<T>> {
        Collector(List::from_vec)
    }
}

/// A row of plain numbers on its way through functions.
pub struct IntStream(pub Vec<i32>);

impl IntStream {
    pub fn of(all: &Array<i32>) -> Self {
        IntStream(all.to_vec())
    }
    pub fn map(self, to: impl Fn(i32) -> i32) -> Self {
        IntStream(self.0.into_iter().map(to).collect())
    }
    pub fn map_to_obj<U>(self, to: impl Fn(i32) -> U) -> Stream<U> {
        Stream(self.0.into_iter().map(to).collect())
    }
    pub fn to_array(self) -> Array<i32> {
        Array::from_vec(self.0)
    }
}

/// Something, or nothing. Never null inside.
#[derive(Clone)]
pub struct Optional<T>(Option<T>);

impl<T> Default for Optional<T> {
    fn default() -> Self {
        Optional(None)
    }
}

impl<T: Java> Optional<T> {
    pub fn empty() -> Self {
        Optional(None)
    }
    pub fn of(value: &T) -> Self {
        if value.is_null() {
            throw_new("NullPointerException", "Optional.of");
        }
        Optional(Some(value.clone()))
    }
    pub fn of_nullable(value: &T) -> Self {
        Optional(if value.is_null() { None } else { Some(value.clone()) })
    }
    pub fn is_present(&self) -> bool {
        self.0.is_some()
    }
    pub fn get(&self) -> T {
        self.0.clone().unwrap_or_else(|| throw_new("NoSuchElementException", "No value present"))
    }
    pub fn or_else(&self, other: &T) -> T {
        self.0.clone().unwrap_or_else(|| other.clone())
    }
    pub fn if_present(&self, run: impl FnOnce(&T)) {
        if let Some(value) = &self.0 {
            run(value);
        }
    }
    pub fn map<U: Java>(&self, to: impl FnOnce(&T) -> U) -> Optional<U> {
        self.0.as_ref().map_or(Optional(None), |v| Optional::of_nullable(&to(v)))
    }
    pub fn filter(&self, keep: impl FnOnce(&T) -> bool) -> Optional<T> {
        Optional(self.0.clone().filter(keep))
    }
}

impl<T: Java> Java for Optional<T> {
    fn null() -> Self {
        Optional(None)
    }
    fn is_null(&self) -> bool {
        false
    }
    fn equals(&self, other: &Self) -> bool {
        match (&self.0, &other.0) {
            (Some(a), Some(b)) => a.equals(b),
            (None, None) => true,
            _ => false,
        }
    }
    fn hash_code(&self) -> i32 {
        self.0.as_ref().map_or(0, |v| v.hash_code())
    }
    fn text(&self) -> Str {
        self.0.as_ref().map_or(crate::s("Optional.empty"), |v| crate::cat!("Optional[", v.text(), "]"))
    }
    fn obj(&self) -> Object {
        Object::other(self)
    }
    fn from_object(o: &Object) -> Option<Self> {
        o.as_other()
    }
}

/// How to order two things.
type Order<T> = dyn Fn(&T, &T) -> i32;
pub struct Comparator<T>(Rc<Order<T>>);

impl<T> Clone for Comparator<T> {
    fn clone(&self) -> Self {
        Comparator(self.0.clone())
    }
}

impl<T: Java> Comparator<T> {
    pub fn new(order: impl Fn(&T, &T) -> i32 + 'static) -> Self {
        Comparator(Rc::new(order))
    }
    /// The same order for things of a class above or below.
    pub fn for_others<U: Java>(&self) -> Comparator<U> {
        let order = self.0.clone();
        Comparator::new(move |a: &U, b: &U| order(&a.obj().cast(), &b.obj().cast()))
    }
}

/// A comparator, or a function that works as one.
/// Sorts as Java does up to 31 things. The steps matter, as some of the original's classes never call two things equal.
fn sort_short<T>(all: &mut [T], compare: impl Fn(&T, &T) -> i32) {
    if all.len() < 2 {
        return;
    }
    let down = compare(&all[1], &all[0]) < 0;
    let mut sorted = 2;
    while sorted < all.len() && (compare(&all[sorted], &all[sorted - 1]) < 0) == down {
        sorted += 1;
    }
    if down {
        all[..sorted].reverse();
    }
    for next in sorted..all.len() {
        let (mut from, mut to) = (0, next);
        while from < to {
            let middle = (from + to) / 2;
            if compare(&all[next], &all[middle]) < 0 { to = middle } else { from = middle + 1 }
        }
        all[from..=next].rotate_right(1);
    }
}

pub trait Compare<T> {
    fn compare(&self, a: &T, b: &T) -> i32;
}
impl<T, F: Fn(&T, &T) -> i32> Compare<T> for F {
    fn compare(&self, a: &T, b: &T) -> i32 {
        self(a, b)
    }
}
impl<T> Compare<T> for &Comparator<T> {
    fn compare(&self, a: &T, b: &T) -> i32 {
        (self.0)(a, b)
    }
}
impl<T> Default for Comparator<T> {
    fn default() -> Self {
        Comparator(Rc::new(|_, _| throw_new("NullPointerException", "Comparator")))
    }
}

/// Two things together.
#[derive(Clone)]
pub struct Pair<L, R>(Option<Rc<(L, R)>>);

impl<L, R> Default for Pair<L, R> {
    fn default() -> Self {
        Pair(None)
    }
}

impl<L: Java, R: Java> Pair<L, R> {
    pub fn of(left: &L, right: &R) -> Self {
        Pair(Some(Rc::new((left.clone(), right.clone()))))
    }
    #[track_caller]
    fn both(&self) -> &(L, R) {
        match &self.0 {
            Some(p) => p,
            None => throw_new("NullPointerException", &std::panic::Location::caller().to_string()),
        }
    }
    pub fn get_left(&self) -> L {
        self.both().0.clone()
    }
    pub fn get_right(&self) -> R {
        self.both().1.clone()
    }
    pub fn get_key(&self) -> L {
        self.get_left()
    }
    pub fn get_value(&self) -> R {
        self.get_right()
    }
}

impl<L: Java, R: Java> Java for Pair<L, R> {
    fn null() -> Self {
        Pair(None)
    }
    fn is_null(&self) -> bool {
        self.0.is_none()
    }
    fn equals(&self, other: &Self) -> bool {
        let (a, b) = (self.both(), &other.0);
        b.as_ref().is_some_and(|b| a.0.equals(&b.0) && a.1.equals(&b.1))
    }
    fn hash_code(&self) -> i32 {
        // Java mixes in the value. Nothing depends on that, and the key alone can always be had.
        if self.both().0.is_null() { 0 } else { self.both().0.hash_code() }
    }
    fn text(&self) -> Str {
        crate::cat!("(", self.both().0.text(), ",", self.both().1.text(), ")")
    }
    fn obj(&self) -> Object {
        Object::other(self)
    }
    fn from_object(o: &Object) -> Option<Self> {
        o.as_other()
    }
}

/// An entry of a map, or one made on its own.
pub type Entry<K, V> = Pair<K, V>;
pub type SimpleEntry<K, V> = Pair<K, V>;

impl<K: Java, V: Java> Pair<K, V> {
    pub fn new_object_object(key: &K, value: &V) -> Self {
        Pair::of(key, value)
    }
}

/// The key first, the values in the order they came.
pub fn keys<K: Java, V: Java>(of: &Map<K, V>) -> Vec<K> {
    of.key_set().to_vec()
}
