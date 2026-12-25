//! Maps and sets that keep the order in which things were added, or a sorted one.

use crate::{Array, Iter, Java, List, Many, Object, Pair, Str, throw_new};
use std::cell::RefCell;
use std::cmp::Ordering;
use std::collections::HashMap;
use std::rc::Rc;

/// The original's hash maps have no order to rely on, and the pinned original keeps the order of adding, as this does.
pub struct Map<K, V>(Option<Rc<RefCell<Table<K, V>>>>);

/// The keys are hashes already, so they only need their bits spread.
#[derive(Clone, Copy, Default)]
struct Spread(u64);
impl std::hash::BuildHasher for Spread {
    type Hasher = Spread;
    fn build_hasher(&self) -> Spread {
        Spread(0)
    }
}
impl std::hash::Hasher for Spread {
    fn finish(&self) -> u64 {
        self.0
    }
    fn write(&mut self, bytes: &[u8]) {
        bytes.iter().for_each(|b| self.write_i32(i32::from(*b)));
    }
    fn write_i32(&mut self, n: i32) {
        self.0 = (self.0 ^ n as u32 as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15).rotate_left(26);
    }
}

struct Table<K, V> {
    /// In order. A removed entry leaves a gap until there are too many.
    entries: Vec<Option<(K, V)>>,
    count: usize,
    /// The latest entry of each hash, and for each entry an earlier one of the same hash. Not used when sorted.
    places: HashMap<i32, usize, Spread>,
    earlier: Vec<usize>,
    sorted: Option<bool>,
}

impl<K, V> Clone for Map<K, V> {
    fn clone(&self) -> Self {
        Map(self.0.clone())
    }
}
impl<K, V> Default for Map<K, V> {
    fn default() -> Self {
        Map(None)
    }
}

/// Where a hash has no more entries.
const NONE: usize = usize::MAX;

fn hash<K: Java>(key: &K) -> i32 {
    if key.is_null() { 0 } else { key.hash_code() }
}

impl<K: Java, V: Clone> Table<K, V> {
    fn order(&self, a: &K, b: &K) -> Ordering {
        if self.sorted == Some(true) { b.order(a) } else { a.order(b) }
    }
    fn sorted_place(&self, key: &K) -> Result<usize, usize> {
        self.entries.binary_search_by(|e| e.as_ref().map_or(Ordering::Less, |e| self.order(&e.0, key)))
    }
    fn place(&self, key: &K) -> Option<usize> {
        if self.sorted.is_some() {
            return self.sorted_place(key).ok();
        }
        if self.count == 0 {
            return None;
        }
        let mut at = *self.places.get(&hash(key))?;
        while at != NONE {
            if self.entries[at].as_ref().is_some_and(|e| if key.is_null() || e.0.is_null() { key.is_null() && e.0.is_null() } else { key.equals(&e.0) }) {
                return Some(at);
            }
            at = self.earlier[at];
        }
        None
    }
    /// Notes where the next entry is about to go.
    fn note(&mut self, key: &K) {
        let at = self.earlier.len();
        self.earlier.push(self.places.insert(hash(key), at).unwrap_or(NONE));
    }
    fn put(&mut self, key: &K, value: V) -> Option<V> {
        if let Some(i) = self.place(key) {
            return self.entries[i].as_mut().map(|e| std::mem::replace(&mut e.1, value));
        }
        self.count += 1;
        if self.sorted.is_some() {
            let at = self.sorted_place(key).unwrap_or_else(|at| at);
            self.entries.insert(at, Some((key.clone(), value)));
        } else {
            self.note(key);
            self.entries.push(Some((key.clone(), value)));
        }
        None
    }
    fn remove(&mut self, key: &K) -> Option<(K, V)> {
        let i = self.place(key)?;
        self.count -= 1;
        if self.sorted.is_some() {
            return self.entries.remove(i);
        }
        let old = self.entries[i].take();
        let (hash, next) = (hash(key), self.earlier[i]);
        match self.places.get(&hash).copied() {
            Some(last) if last == i && next == NONE => {
                self.places.remove(&hash);
            }
            Some(last) if last == i => {
                self.places.insert(hash, next);
            }
            Some(mut at) => {
                while self.earlier[at] != i {
                    at = self.earlier[at];
                }
                self.earlier[at] = next;
            }
            None => unreachable!("an entry that is nowhere"),
        }
        if self.entries.len() > 16 && self.entries.len() > self.count * 2 {
            self.places.clear();
            self.earlier.clear();
            for e in std::mem::take(&mut self.entries).into_iter().flatten() {
                self.note(&e.0);
                self.entries.push(Some(e));
            }
        }
        old
    }
}

impl<K: Java, V: Clone + 'static> Map<K, V> {
    fn with(sorted: Option<bool>) -> Self {
        Map(Some(Rc::new(RefCell::new(Table { entries: Vec::new(), count: 0, places: HashMap::default(), earlier: Vec::new(), sorted }))))
    }
    pub fn new() -> Self {
        Self::with(None)
    }
    /// A TreeMap.
    pub fn sorted() -> Self {
        Self::with(Some(false))
    }
    pub fn sorted_down() -> Self {
        Self::with(Some(true))
    }
    #[track_caller]
    fn it(&self) -> &RefCell<Table<K, V>> {
        match &self.0 {
            Some(m) => m,
            None => throw_new("NullPointerException", &std::panic::Location::caller().to_string()),
        }
    }
    #[track_caller]
    pub fn size(&self) -> i32 {
        self.it().borrow().count as i32
    }
    pub fn is_empty(&self) -> bool {
        self.size() == 0
    }
    pub fn contains_key(&self, key: &K) -> bool {
        self.it().borrow().place(key).is_some()
    }
    pub fn find(&self, key: &K) -> Option<V> {
        let it = self.it().borrow();
        it.place(key).and_then(|i| it.entries[i].as_ref().map(|e| e.1.clone()))
    }
    pub fn clear(&self) {
        let mut it = self.it().borrow_mut();
        let old = std::mem::take(&mut it.entries);
        it.places.clear();
        it.earlier.clear();
        it.count = 0;
        drop(it);
        drop(old);
    }
    fn all(&self) -> Vec<(K, V)> {
        self.it().borrow().entries.iter().flatten().cloned().collect()
    }
}

impl<K: Java, V: Java> Map<K, V> {
    #[track_caller]
    pub fn get(&self, key: &K) -> V {
        self.find(key).unwrap_or_else(V::null)
    }
    pub fn get_or_default(&self, key: &K, other: &V) -> V {
        self.find(key).unwrap_or_else(|| other.clone())
    }
    pub fn put(&self, key: &K, value: &V) -> V {
        let old = self.it().borrow_mut().put(key, value.clone());
        old.unwrap_or_else(V::null)
    }
    pub fn put_all(&self, other: &Map<K, V>) {
        for (k, v) in other.all() {
            self.put(&k, &v);
        }
    }
    pub fn remove(&self, key: &K) -> V {
        let old = self.it().borrow_mut().remove(key);
        old.map_or_else(V::null, |e| e.1)
    }
    pub fn values(&self) -> List<V> {
        List::from_vec(self.all().into_iter().map(|e| e.1).collect())
    }
    pub fn key_set(&self) -> Set<K> {
        Set::from_vec(self.all().into_iter().map(|e| e.0).collect())
    }
    /// The entries. Taking one out takes it out of the map.
    pub fn entry_set(&self) -> Set<Pair<K, V>> {
        let of = self.clone();
        let mut set = Set::from_vec(self.all().iter().map(|(k, v)| Pair::of(k, v)).collect());
        set.1 = Some(Rc::new(move |e: &Pair<K, V>| {
            of.remove(&e.get_key());
        }));
        set
    }
    pub fn copy_of(&self) -> Map<K, V> {
        let new = Map::new();
        new.put_all(self);
        new
    }
}

impl<K: Java, V: Java> Java for Map<K, V> {
    fn null() -> Self {
        Map(None)
    }
    fn is_null(&self) -> bool {
        self.0.is_none()
    }
    fn equals(&self, other: &Self) -> bool {
        self.size() == other.size() && self.all().iter().all(|(k, v)| other.find(k).is_some_and(|o| v.equals(&o)))
    }
    fn hash_code(&self) -> i32 {
        self.all().iter().fold(0, |h: i32, (k, v)| h.wrapping_add(k.hash_code() ^ v.hash_code()))
    }
    fn text(&self) -> Str {
        let all: Vec<String> = self.all().iter().map(|(k, v)| format!("{}={}", k.text().str(), v.text().str())).collect();
        Str::from(format!("{{{}}}", all.join(", ")))
    }
    fn obj(&self) -> Object {
        Object::other(self)
    }
    fn from_object(o: &Object) -> Option<Self> {
        o.as_other()
    }
}

/// HashSet and LinkedHashSet.
pub struct Set<T>(Map<T, ()>, Option<Rc<Removal<T>>>);

/// What else happens when something goes from a set that belongs to a map.
type Removal<T> = dyn Fn(&T);

impl<T> Clone for Set<T> {
    fn clone(&self) -> Self {
        Set(self.0.clone(), self.1.clone())
    }
}
impl<T> Default for Set<T> {
    fn default() -> Self {
        Set(Map(None), None)
    }
}

impl<T: Java> Set<T> {
    pub fn new() -> Self {
        Set(Map::new(), None)
    }
    pub fn from_vec(all: Vec<T>) -> Self {
        let set = Self::new();
        for x in &all {
            set.add(x);
        }
        set
    }
    pub fn new_collection(other: &impl Many<T>) -> Self {
        Self::from_vec(other.all())
    }
    pub fn add(&self, value: &T) -> bool {
        self.0.it().borrow_mut().put(value, ()).is_none()
    }
    pub fn add_all(&self, other: &impl Many<T>) -> bool {
        other.all().iter().filter(|x| self.add(x)).count() > 0
    }
    pub fn remove(&self, value: &T) -> bool {
        let old = self.0.it().borrow_mut().remove(value);
        if let (Some(_), Some(also)) = (&old, &self.1) {
            also(value);
        }
        old.is_some()
    }
    pub fn contains(&self, value: &T) -> bool {
        self.0.contains_key(value)
    }
    pub fn contains_all(&self, other: &impl Many<T>) -> bool {
        other.all().iter().all(|x| self.contains(x))
    }
    pub fn size(&self) -> i32 {
        self.0.size()
    }
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
    pub fn clear(&self) {
        self.0.clear();
    }
    pub fn to_vec(&self) -> Vec<T> {
        self.0.all().into_iter().map(|e| e.0).collect()
    }
    pub fn to_array(&self) -> Array<T> {
        Array::from_vec(self.to_vec())
    }
    /// Fills this array if everything fits into it, with a null after the last. Otherwise it is left alone and the answer
    /// is a new one.
    pub fn to_array_in(&self, to: &Array<T>) -> Array<T> {
        to.filled_with(self.to_vec())
    }
    pub fn list(&self) -> List<T> {
        List::from_vec(self.to_vec())
    }
    pub fn each(&self) -> impl Iterator<Item = T> + use<T> {
        self.to_vec().into_iter()
    }
    pub fn iterator(&self) -> Iter<T> {
        let of = self.clone();
        Iter::over(self.to_vec(), move |x| {
            of.remove(x);
        })
    }
    pub fn stream(&self) -> crate::Stream<T> {
        crate::Stream(self.to_vec())
    }
}

impl<T: Java> Java for Set<T> {
    fn null() -> Self {
        Self::default()
    }
    fn is_null(&self) -> bool {
        self.0.0.is_none()
    }
    fn equals(&self, other: &Self) -> bool {
        self.size() == other.size() && self.to_vec().iter().all(|x| other.contains(x))
    }
    fn hash_code(&self) -> i32 {
        self.to_vec().iter().fold(0, |h: i32, x| h.wrapping_add(x.hash_code()))
    }
    fn text(&self) -> Str {
        self.list().text()
    }
    fn obj(&self) -> Object {
        Object::other(self)
    }
    fn from_object(o: &Object) -> Option<Self> {
        o.as_other()
    }
}

/// Several values for each key, in the order they came. The same pair is in only once.
pub struct Multimap<K, V>(Map<K, Map<V, u64>>, Rc<std::cell::Cell<u64>>);

impl<K, V> Clone for Multimap<K, V> {
    fn clone(&self) -> Self {
        Multimap(self.0.clone(), self.1.clone())
    }
}
impl<K, V> Default for Multimap<K, V> {
    fn default() -> Self {
        Multimap(Map(None), Rc::default())
    }
}

impl<K: Java, V: Java> Multimap<K, V> {
    pub fn create() -> Self {
        Multimap(Map::new(), Rc::default())
    }
    pub fn put(&self, key: &K, value: &V) -> bool {
        let of = self.0.find(key).unwrap_or_else(|| {
            let new = Map::new();
            self.0.it().borrow_mut().put(key, new.clone());
            new
        });
        if of.contains_key(value) {
            return false;
        }
        self.1.set(self.1.get() + 1);
        of.it().borrow_mut().put(value, self.1.get());
        true
    }
    pub fn remove_pair(&self, key: &K, value: &V) -> bool {
        let Some(of) = self.0.find(key) else { return false };
        let gone = of.it().borrow_mut().remove(value).is_some();
        if of.is_empty() {
            self.0.it().borrow_mut().remove(key);
        }
        gone
    }
    pub fn get(&self, key: &K) -> List<V> {
        List::from_vec(self.0.find(key).map_or(Vec::new(), |of| of.all().into_iter().map(|e| e.0).collect()))
    }
    pub fn values(&self) -> List<V> {
        let mut all: Vec<(V, u64)> = self.0.all().into_iter().flat_map(|e| e.1.all()).collect();
        all.sort_by_key(|e| e.1);
        List::from_vec(all.into_iter().map(|e| e.0).collect())
    }
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
    /// The same with values of another class.
    pub fn multimap_of<U: Java>(&self) -> Multimap<K, U> {
        let new = Multimap::create();
        for (key, of) in self.0.all() {
            for (value, _) in of.all() {
                new.put(&key, &value.obj().cast());
            }
        }
        new
    }
}
pub type LinkedHashMultimap<K, V> = Multimap<K, V>;
