//! The odds and ends of Java's own library that the server uses.

use crate::{Array, Java, List, Many, Map, Object, Set, Str, throw_new};
use std::cell::{Cell, RefCell};
use std::rc::Rc;

/// java.util.Random, number for number. All handles made by `new` share one generator, so that a run can be repeated.
#[derive(Clone, Default)]
pub struct Random(Option<Rc<Cell<i64>>>);

const MULTIPLIER: i64 = 0x5DEECE66D;
const MASK: i64 = (1 << 48) - 1;

thread_local! {
    static DICE: Random = Random::seeded(1);
    static NOW: Cell<Option<i64>> = const { Cell::new(None) };
}

impl Random {
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        DICE.with(|d| d.clone())
    }
    pub fn seeded(seed: i64) -> Self {
        let random = Random(Some(Rc::new(Cell::new(0))));
        random.set_seed(seed);
        random
    }
    fn state(&self) -> &Cell<i64> {
        self.0.as_ref().unwrap_or_else(|| throw_new("NullPointerException", "Random"))
    }
    pub fn set_seed(&self, seed: i64) {
        self.state().set((seed ^ MULTIPLIER) & MASK);
    }
    fn next(&self, bits: u32) -> i32 {
        let seed = self.state().get().wrapping_mul(MULTIPLIER).wrapping_add(0xB) & MASK;
        self.state().set(seed);
        (seed >> (48 - bits)) as i32
    }
    pub fn next_int(&self) -> i32 {
        self.next(32)
    }
    /// nextInt(bound)
    pub fn below(&self, bound: i32) -> i32 {
        if bound <= 0 {
            throw_new("IllegalArgumentException", "bound must be positive");
        }
        let mut bits = self.next(31);
        if bound & (bound - 1) == 0 {
            return ((bound as i64 * bits as i64) >> 31) as i32;
        }
        loop {
            let value = bits % bound;
            if bits.wrapping_sub(value).wrapping_add(bound - 1) >= 0 {
                return value;
            }
            bits = self.next(31);
        }
    }
    pub fn next_long(&self) -> i64 {
        ((self.next(32) as i64) << 32).wrapping_add(self.next(32) as i64)
    }
    pub fn next_boolean(&self) -> bool {
        self.next(1) != 0
    }
    pub fn next_double(&self) -> f64 {
        let high = (self.next(26) as i64) << 27;
        (high + self.next(27) as i64) as f64 * (1.0 / (1i64 << 53) as f64)
    }
}

impl Java for Random {
    fn null() -> Self {
        Random(None)
    }
    fn is_null(&self) -> bool {
        self.0.is_none()
    }
    fn equals(&self, _: &Self) -> bool {
        false
    }
    fn hash_code(&self) -> i32 {
        0
    }
    fn text(&self) -> Str {
        crate::s("Random")
    }
    fn obj(&self) -> Object {
        Object::other(self)
    }
    fn from_object(o: &Object) -> Option<Self> {
        o.as_other()
    }
}

pub struct System;
impl System {
    /// The time that a test set, or the real one.
    pub fn current_time_millis() -> i64 {
        NOW.with(|n| n.get()).unwrap_or_else(|| std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as i64))
    }
    pub fn set_time(millis: Option<i64>) {
        NOW.with(|n| n.set(millis));
    }
    /// Only asked for the folder that the original was started in, where Files looks anyway.
    pub fn get_property(_: &Str) -> Str {
        crate::s(".")
    }
    pub fn exit(code: i32) {
        std::process::exit(code);
    }
    pub fn nano_time() -> i64 {
        Self::current_time_millis() * 1_000_000
    }
    pub fn arraycopy<T: Clone>(from: &Array<T>, at: i32, to: &Array<T>, to_at: i32, count: i32) {
        if at < 0 || to_at < 0 || count < 0 || at + count > from.len() || to_at + count > to.len() {
            throw_new("ArrayIndexOutOfBoundsException", "arraycopy");
        }
        for (i, value) in from.to_vec().into_iter().skip(at as usize).take(count as usize).enumerate() {
            to.set(to_at + i as i32, value);
        }
    }
}

pub struct Math;
impl Math {
    pub fn random() -> f64 {
        Random::new().next_double()
    }
    pub fn round(value: f64) -> i64 {
        (value + 0.5).floor() as i64
    }
    pub fn round_f32(value: f32) -> i32 {
        (value as f64 + 0.5).floor() as i32
    }
    pub fn to_int_exact(value: i64) -> i32 {
        i32::try_from(value).unwrap_or_else(|_| throw_new("ArithmeticException", "integer overflow"))
    }
}

pub struct Integer;
impl Integer {
    pub fn to_string(value: i32) -> Str {
        Str::from(value.to_string())
    }
    pub fn parse_int(text: &Str) -> i32 {
        if text.is_null() {
            throw_new("NumberFormatException", "null");
        }
        // Java takes "+5" as well, as Rust does.
        text.str().parse().unwrap_or_else(|_| throw_new("NumberFormatException", &format!("For input string: \"{}\"", text.str())))
    }
    pub fn parse_int_radix(text: &Str, radix: i32) -> i32 {
        i32::from_str_radix(text.str(), radix as u32).unwrap_or_else(|_| throw_new("NumberFormatException", text.str()))
    }
    pub fn value_of(text: &Str) -> Option<i32> {
        Some(Self::parse_int(text))
    }
    pub fn compare_unsigned(a: i32, b: i32) -> i32 {
        (a as u32).cmp(&(b as u32)) as i32
    }
}

pub struct Long;
impl Long {
    pub fn parse_long(text: &Str) -> i64 {
        text.str().parse().unwrap_or_else(|_| throw_new("NumberFormatException", text.str()))
    }
}

pub struct Character;
impl Character {
    fn of(c: u16) -> char {
        char::from_u32(c as u32).unwrap_or('\u{fffd}')
    }
    pub fn to_lower_case(c: u16) -> u16 {
        Self::of(c).to_lowercase().next().map_or(c, |x| x as u16)
    }
    pub fn to_upper_case(c: u16) -> u16 {
        Self::of(c).to_uppercase().next().map_or(c, |x| x as u16)
    }
    pub fn to_title_case(c: u16) -> u16 {
        Self::to_upper_case(c)
    }
    pub fn is_letter(c: u16) -> bool {
        Self::of(c).is_alphabetic()
    }
    pub fn is_upper_case(c: u16) -> bool {
        Self::of(c).is_uppercase()
    }
    pub fn is_whitespace(c: u16) -> bool {
        c != 0xa0 && Self::of(c).is_whitespace()
    }
    pub fn is_space_char(c: u16) -> bool {
        c == 0x20 || c == 0xa0 || c > 0xff && Self::of(c).is_whitespace()
    }
}

pub struct Arrays;
impl Arrays {
    pub fn as_list<T: Java>(all: &Array<T>) -> List<T> {
        List::from_vec(all.to_vec())
    }
    pub fn stream<T: Java>(all: &Array<T>) -> crate::Stream<T> {
        crate::Stream(all.to_vec())
    }
    pub fn copy_of<T: Clone + Default>(of: &Array<T>, length: i32) -> Array<T> {
        Self::copy_of_range(of, 0, length)
    }
    pub fn copy_of_range<T: Clone + Default>(of: &Array<T>, from: i32, to: i32) -> Array<T> {
        if from < 0 || from > of.len() {
            throw_new("ArrayIndexOutOfBoundsException", &from.to_string());
        }
        let mut all: Vec<T> = of.to_vec().into_iter().skip(from as usize).take((to - from).max(0) as usize).collect();
        all.resize((to - from).max(0) as usize, T::default());
        Array::from_vec(all)
    }
    pub fn rotate<T: Clone + Default>(all: &Array<T>, by: i32) {
        let mut turned = all.to_vec();
        if !turned.is_empty() {
            turned.rotate_right(by.rem_euclid(all.len()) as usize);
            turned.into_iter().enumerate().for_each(|(i, x)| all.set(i as i32, x));
        }
    }
    pub fn sort(all: &Array<i32>) {
        all.cells().borrow_mut().sort_unstable();
    }
    pub fn binary_search(all: &Array<i32>, value: i32) -> i32 {
        match all.cells().borrow().binary_search(&value) {
            Ok(at) => at as i32,
            Err(at) => -(at as i32) - 1,
        }
    }
}

pub struct Collections;
impl Collections {
    pub fn empty_list<T: Java>() -> List<T> {
        List::new()
    }
    pub fn add_all<T: Java>(to: &List<T>, all: &Array<T>) -> bool {
        all.each().filter(|x| to.add(x)).count() > 0
    }
    pub fn synchronized_list<T: Java>(list: &List<T>) -> List<T> {
        list.clone()
    }
    pub fn sort<T: Java>(list: &List<T>) {
        list.sort(|a: &T, b: &T| a.order(b) as i32);
    }
    pub fn rotate<T: Java>(list: &List<T>, by: i32) {
        let mut all = list.all();
        if !all.is_empty() {
            let by = by.rem_euclid(all.len() as i32) as usize;
            all.rotate_right(by);
            for (i, x) in all.iter().enumerate() {
                list.set(i as i32, x);
            }
        }
    }
}

pub struct Multimaps;
impl Multimaps {
    pub fn synchronized_multimap<K: Java, V: Java>(of: &crate::Multimap<K, V>) -> crate::Multimap<K, V> {
        of.clone()
    }
}

/// com.google.common.collect.ImmutableSet
pub struct ImmutableSet;
impl ImmutableSet {
    pub fn of<T: Java>(all: &[T]) -> Set<T> {
        Set::from_vec(all.to_vec())
    }
}

/// com.google.common.collect.ImmutableMap.Builder
pub struct Builder<K, V>(Map<K, V>);
impl<K: Java, V: Java> Builder<K, V> {
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        Builder(Map::new())
    }
    pub fn put(self, key: &K, value: &V) -> Self {
        self.0.put(key, value);
        self
    }
    pub fn build(self) -> Map<K, V> {
        self.0
    }
}

pub struct StringUtils;
impl StringUtils {
    pub fn capitalize(text: &Str) -> Str {
        if text.is_null() || text.is_empty() {
            return text.clone();
        }
        crate::cat!(Character::to_upper_case(text.char_at(0)), text.substring_from(1))
    }
    pub fn join<T: Java>(all: &impl Many<T>, between: &Str) -> Str {
        Str::from(all.all().iter().map(|x| x.text().str().to_string()).collect::<Vec<_>>().join(between.str()))
    }
}

/// AtomicReference, AtomicBoolean and AtomicInteger.
pub struct Shared<T>(Rc<RefCell<T>>);

impl<T> Clone for Shared<T> {
    fn clone(&self) -> Self {
        Shared(self.0.clone())
    }
}
impl<T: Default> Default for Shared<T> {
    fn default() -> Self {
        Shared(Rc::default())
    }
}
impl<T: Clone + Default> Shared<T> {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn get(&self) -> T {
        self.0.borrow().clone()
    }
}
impl<T: Java> Shared<T> {
    pub fn new_object(value: &T) -> Self {
        Shared(Rc::new(RefCell::new(value.clone())))
    }
    pub fn set(&self, value: &T) {
        let old = self.0.replace(value.clone());
        drop(old);
    }
    pub fn get_and_set(&self, value: &T) -> T {
        self.0.replace(value.clone())
    }
}
impl Shared<bool> {
    pub fn new_boolean(value: bool) -> Self {
        Shared(Rc::new(RefCell::new(value)))
    }
    pub fn set(&self, value: bool) {
        self.0.replace(value);
    }
}
impl<T: crate::Text + Clone + Default + 'static> Java for Shared<T> {
    fn null() -> Self {
        Self::default()
    }
    fn is_null(&self) -> bool {
        false
    }
    fn equals(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
    fn hash_code(&self) -> i32 {
        0
    }
    fn text(&self) -> Str {
        Str::of(&self.get())
    }
    fn obj(&self) -> Object {
        Object::other(self)
    }
    fn from_object(o: &Object) -> Option<Self> {
        o.as_other()
    }
}

/// Something to do.
#[derive(Clone, Default)]
pub struct Runnable(Option<Rc<dyn Fn()>>);
impl Runnable {
    pub fn new(run: impl Fn() + 'static) -> Self {
        Runnable(Some(Rc::new(run)))
    }
    pub fn run(&self) {
        match &self.0 {
            Some(run) => run(),
            None => throw_new("NullPointerException", "Runnable"),
        }
    }
}

/// Something that gives something.
#[derive(Clone)]
pub struct Callable<T>(Option<Rc<dyn Fn() -> T>>);
impl<T> Default for Callable<T> {
    fn default() -> Self {
        Callable(None)
    }
}
impl<T> Callable<T> {
    pub fn new(run: impl Fn() -> T + 'static) -> Self {
        Callable(Some(Rc::new(run)))
    }
    pub fn call(&self) -> T {
        match &self.0 {
            Some(run) => run(),
            None => throw_new("NullPointerException", "Callable"),
        }
    }
}

/// A number that no other object has.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub struct Uuid(pub i64);
impl Uuid {
    /// Only the original's bots have numbers of their own, below all others.
    pub fn new_long_long(high: i64, low: i64) -> Uuid {
        Uuid(high.wrapping_mul(31).wrapping_add(low))
    }
    pub fn same(&self, other: &Uuid) -> bool {
        self == other
    }
    pub fn compare_to(&self, other: Uuid) -> i32 {
        self.0.cmp(&other.0) as i32
    }
    pub fn random_uuid() -> Uuid {
        thread_local! {
            static LAST: Cell<i64> = const { Cell::new(0) };
        }
        Uuid(LAST.with(|l| {
            l.set(l.get() + 1);
            l.get()
        }))
    }
}
impl Java for Uuid {
    fn null() -> Self {
        Uuid(0)
    }
    fn is_null(&self) -> bool {
        self.0 == 0
    }
    fn equals(&self, other: &Self) -> bool {
        self == other
    }
    fn hash_code(&self) -> i32 {
        self.0 as i32
    }
    fn text(&self) -> Str {
        Str::of(&self.0)
    }
    fn obj(&self) -> Object {
        Object::other(self)
    }
    fn from_object(o: &Object) -> Option<Self> {
        o.as_other()
    }
}

/// The time, in days and years.
pub struct Instant(i64);
impl Instant {
    pub fn now() -> Instant {
        Instant(System::current_time_millis())
    }
    pub fn get_epoch_second(&self) -> i64 {
        self.0.div_euclid(1000)
    }
}

/// Days since 1970 as year, month, day.
fn civil(days: i64) -> (i32, i32, i32) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    ((yoe + era * 400 + i64::from(month <= 2)) as i32, month as i32, (doy - (153 * mp + 2) / 5 + 1) as i32)
}

pub struct LocalDate(i64);
impl LocalDate {
    pub fn now() -> LocalDate {
        LocalDate(System::current_time_millis().div_euclid(86_400_000))
    }
    pub fn get_year(&self) -> i32 {
        civil(self.0).0
    }
}

pub struct Calendar(i64);
impl Calendar {
    pub fn get_instance() -> Calendar {
        Calendar(System::current_time_millis())
    }
    pub fn get_time_in_millis(&self) -> i64 {
        self.0
    }
}

pub struct Date(i64);
impl Date {
    #[allow(clippy::new_without_default)]
    pub fn new() -> Date {
        Date(System::current_time_millis())
    }
    pub fn get_time(&self) -> i64 {
        self.0
    }
}

pub struct Locale;
impl Locale {
    pub const US: Locale = Locale;
}

/// Whole numbers with a comma after every three digits.
pub struct NumberFormat;
impl NumberFormat {
    pub fn get_number_instance(_: &Locale) -> NumberFormat {
        NumberFormat
    }
    pub fn format(&self, value: i64) -> Str {
        Str::from(crate::grouped(&value.to_string()))
    }
}

/// com.google.common.collect.ImmutableMap
pub struct ImmutableMap;
impl ImmutableMap {
    pub fn copy_of<K: Java, V: Java>(of: &Map<K, V>) -> Map<K, V> {
        of.copy_of()
    }
}

/// Reads numbers from bytes, the highest byte first.
pub struct ByteBuffer(Vec<i8>);
impl ByteBuffer {
    pub fn wrap(bytes: &Array<i8>) -> ByteBuffer {
        ByteBuffer(bytes.to_vec())
    }
    pub fn get_int(&self) -> i32 {
        if self.0.len() < 4 {
            throw_new("BufferUnderflowException", "");
        }
        self.0[..4].iter().fold(0, |n, b| n << 8 | *b as u8 as i32)
    }
}

/// The original turns old passwords into sums before it hashes them. There are no such passwords here.
#[derive(Clone, Default)]
pub struct MessageDigest;
impl Java for MessageDigest {
    fn null() -> Self {
        MessageDigest
    }
    fn is_null(&self) -> bool {
        false
    }
    fn equals(&self, _: &Self) -> bool {
        false
    }
    fn hash_code(&self) -> i32 {
        0
    }
    fn text(&self) -> Str {
        crate::s("MessageDigest")
    }
    fn obj(&self) -> Object {
        Object::other(self)
    }
    fn from_object(o: &Object) -> Option<Self> {
        o.as_other()
    }
}
impl MessageDigest {
    pub fn get_instance(_: &Str) -> MessageDigest {
        MessageDigest
    }
    pub fn reset(&self) {}
    pub fn update(&self, _: &Array<i8>) {}
    pub fn digest(&self) -> Array<i8> {
        throw_new("UnsupportedOperationException", "sums of old passwords")
    }
}

/// Numbers that nobody can guess, for salts. Each new hasher of the standard library gets a key from the system.
#[derive(Clone, Default)]
pub struct SecureRandom;
impl Java for SecureRandom {
    fn null() -> Self {
        SecureRandom
    }
    fn is_null(&self) -> bool {
        false
    }
    fn equals(&self, _: &Self) -> bool {
        false
    }
    fn hash_code(&self) -> i32 {
        0
    }
    fn text(&self) -> Str {
        crate::s("SecureRandom")
    }
    fn obj(&self) -> Object {
        Object::other(self)
    }
    fn from_object(o: &Object) -> Option<Self> {
        o.as_other()
    }
}
impl SecureRandom {
    pub fn new() -> Self {
        SecureRandom
    }
    pub fn next_bytes(&self, to: &Array<i8>) {
        use std::hash::{BuildHasher, Hasher, RandomState};
        for at in 0..to.len() {
            let mut hasher = RandomState::new().build_hasher();
            hasher.write_i32(at);
            to.set(at, hasher.finish() as i8);
        }
    }
}

/// java.awt.Point, whose coordinates come back as doubles.
#[derive(Clone, Default)]
pub struct AwtPoint(Option<(i32, i32)>);
impl AwtPoint {
    pub fn new_int_int(x: i32, y: i32) -> Self {
        AwtPoint(Some((x, y)))
    }
    pub fn get_x(&self) -> f64 {
        self.0.unwrap_or_default().0 as f64
    }
    pub fn get_y(&self) -> f64 {
        self.0.unwrap_or_default().1 as f64
    }
}
impl Java for AwtPoint {
    fn null() -> Self {
        AwtPoint(None)
    }
    fn is_null(&self) -> bool {
        self.0.is_none()
    }
    fn equals(&self, other: &Self) -> bool {
        self.0 == other.0
    }
    fn hash_code(&self) -> i32 {
        0
    }
    fn text(&self) -> Str {
        crate::s("AwtPoint")
    }
    fn obj(&self) -> Object {
        Object::other(self)
    }
    fn from_object(o: &Object) -> Option<Self> {
        o.as_other()
    }
}

pub struct Boolean;
impl Boolean {
    pub fn parse_boolean(text: &Str) -> bool {
        !text.is_null() && text.str().eq_ignore_ascii_case("true")
    }
}

pub struct Objects;
impl Objects {
    pub fn equals(a: &Object, b: &Object) -> bool {
        a.same(b) || !a.is_null() && a.equals(b)
    }
    pub fn hash(all: &Array<Object>) -> i32 {
        all.each().fold(1i32, |sum, o| sum.wrapping_mul(31).wrapping_add(if o.is_null() { 0 } else { o.hash_code() }))
    }
}

pub struct Triple<A, B, C>(pub A, pub B, pub C);
impl<A: Clone, B: Clone, C: Clone> Triple<A, B, C> {
    pub fn of(a: &A, b: &B, c: &C) -> Self {
        Triple(a.clone(), b.clone(), c.clone())
    }
}

/// Where the text of an error would go.
#[derive(Clone, Default)]
pub struct StringWriter;
impl StringWriter {
    pub fn new() -> Self {
        StringWriter
    }
    pub fn text(&self) -> Str {
        crate::s("")
    }
}

/// Two arrays as one.
pub fn concat_arrays<T: Java>(a: &T, b: &T) -> T {
    let numbers = |x: &T| x.obj().as_other::<Array<i32>>().unwrap_or_else(|| throw_new("IllegalArgumentException", "Only arrays are accepted.")).to_vec();
    Array::from_vec([numbers(a), numbers(b)].concat()).obj().cast()
}

pub struct TimeUnit(i64);
impl TimeUnit {
    pub const MILLISECONDS: TimeUnit = TimeUnit(1);
    pub const SECONDS: TimeUnit = TimeUnit(1000);
    pub const MINUTES: TimeUnit = TimeUnit(60_000);
    pub const HOURS: TimeUnit = TimeUnit(3_600_000);
    pub const DAYS: TimeUnit = TimeUnit(86_400_000);
    pub fn to_millis(&self, count: i64) -> i64 {
        self.0 * count
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arrays_are_filled() {
        let list = List::from_vec(vec![Some(1), Some(2)]);
        // toArray(new Integer[3]), of which the last two were 8 and 9
        let roomy = Array::of([Some(7), Some(8), Some(9)]);
        assert_eq!(list.to_array_in(&roomy).to_vec(), [Some(1), Some(2), None]);
        assert_eq!(roomy.to_vec(), [Some(1), Some(2), None]);
        let small = Array::of([Some(7)]);
        assert_eq!(list.to_array_in(&small).to_vec(), [Some(1), Some(2)]);
        assert_eq!(small.to_vec(), [Some(7)]);
    }

    #[test]
    fn dice_are_javas() {
        // new java.util.Random(42): nextInt(), nextInt(100), nextInt(64), nextDouble(), nextBoolean()
        let r = Random::seeded(42);
        assert_eq!(r.next_int(), -1170105035);
        assert_eq!(r.below(100), 63);
        assert_eq!((civil(0), civil(20458)), ((1970, 1, 1), (2026, 1, 5)));
    }
}
