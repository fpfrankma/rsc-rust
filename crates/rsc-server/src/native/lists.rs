//! Lists of who is in the world, and of what is going to happen.

use crate::prelude::*;
use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap};
use std::rc::Rc;

/// Players or NPCs by index. A new one gets the lowest free index.
pub struct EntityList<T>(Rc<RefCell<Vec<Option<T>>>>, usize);

impl EntityList<()> {
    pub const DEFAULT_CAPACITY: i32 = 2000;
}
impl<T> Clone for EntityList<T> {
    fn clone(&self) -> Self {
        EntityList(self.0.clone(), self.1)
    }
}
impl<T> Default for EntityList<T> {
    fn default() -> Self {
        EntityList(Rc::default(), 0)
    }
}

impl<T: Handle> EntityList<T> {
    pub fn new_int(room: i32) -> Self {
        EntityList(Rc::default(), room as usize)
    }
    fn entity(of: &T) -> Entity {
        of.obj().cast()
    }
    pub fn add(&self, entity: &T) -> bool {
        let mut all = self.0.borrow_mut();
        let at = all.iter().position(|e| e.is_none()).unwrap_or(all.len());
        if at >= self.1 {
            drop(all);
            throw_new("IllegalStateException", "no free index");
        }
        if at == all.len() { all.push(Some(entity.clone())) } else { all[at] = Some(entity.clone()) }
        drop(all);
        Self::entity(entity).set_index(at as i32);
        true
    }
    pub fn get(&self, at: i32) -> T {
        if at as usize >= self.1 {
            throw_new("ArrayIndexOutOfBoundsException", &format!("Index {at} out of bounds for length {}", self.1));
        }
        self.0.borrow().get(at as usize).cloned().flatten().unwrap_or_else(null)
    }
    pub fn contains(&self, entity: &T) -> bool {
        !entity.is_null() && self.each().any(|e| e.equals(entity))
    }
    pub fn remove(&self, entity: &T) {
        self.remove_at(Self::entity(entity).get_index());
    }
    pub fn remove_at(&self, at: i32) -> T {
        let old = self.0.borrow_mut().get_mut(at as usize).and_then(|e| e.take());
        match old {
            Some(e) => {
                Self::entity(&e).set_index(-1);
                e
            }
            None => null(),
        }
    }
    pub fn size(&self) -> i32 {
        self.0.borrow().iter().flatten().count() as i32
    }
    pub fn is_empty(&self) -> bool {
        self.size() == 0
    }
    pub fn indices(&self) -> Set<Option<i32>> {
        Set::from_vec(self.0.borrow().iter().enumerate().filter(|e| e.1.is_some()).map(|e| Some(e.0 as i32)).collect())
    }
    pub fn each(&self) -> impl Iterator<Item = T> + use<T> {
        self.0.borrow().iter().flatten().cloned().collect::<Vec<T>>().into_iter()
    }
    pub fn for_each(&self, run: impl FnMut(&T)) {
        self.stream().for_each(run);
    }
    pub fn stream(&self) -> Stream<T> {
        Stream(self.each().collect())
    }
    pub fn iterator(&self) -> Iter<T> {
        let list = self.clone();
        Iter::over(self.each().collect(), move |e| list.remove(e))
    }
}

impl EntityList<Player> {
    pub fn get_player_by_hash(&self, hash: i64) -> Player {
        self.each().find(|p| p.get_username_hash() == hash).unwrap_or_else(null)
    }
    pub fn remove_player_by_hash(&self, hash: i64) -> Player {
        let player = self.get_player_by_hash(hash);
        if !player.is_null() {
            self.remove(&player);
        }
        player
    }
}

/// What makes two events the same. Only one of them can be in the store.
#[derive(Clone, PartialEq, Eq, Hash)]
struct Key {
    name: String,
    of_player: bool,
    whose: i64,
}

#[derive(Default)]
struct Events {
    next: u64,
    keys: HashMap<Key, u64>,
    all: BTreeMap<u64, GameTickEvent>,
    others: BTreeMap<u64, GameTickEvent>,
    players: HashMap<i64, Vec<GameTickEvent>>,
}

class! {
    pub GameTickEventStore(GameTickEventStoreFields): Obj, "com.openrsc.server.event.rsc.handler.GameTickEventStore" [] {
        events: Rc<RefCell<Events>>,
    }
    methods {
    }
}

impl GameTickEventStore {
    pub fn new() -> Self {
        Self::create()
    }
    fn hash(event: &GameTickEvent) -> Option<i64> {
        let owner = event.get_owner();
        owner.is::<Player>().then(|| owner.cast::<Player>().get_username_hash())
    }
    fn key(event: &GameTickEvent) -> Key {
        let name = if event.is::<PluginTickEvent>() { event.cast::<PluginTickEvent>().get_plugin_name() } else { event.class().get_name() };
        let owner = event.get_owner();
        let whose = match event.f().duplication_strategy.get() {
            DuplicationStrategy::ALLOW_MULTIPLE => event.f().uuid.get().0,
            DuplicationStrategy::ONE_PER_SERVER => -1,
            DuplicationStrategy::ONE_PER_MOB if owner.is_null() => event.f().uuid.get().0,
            DuplicationStrategy::ONE_PER_MOB => owner.get_uuid().0,
            _ => throw_new("IllegalArgumentException", "Unknown duplication strategy"),
        };
        Key { name: name.str().to_string(), of_player: owner.is::<Player>(), whose }
    }
    pub fn add(&self, event: &GameTickEvent) -> bool {
        let (key, hash) = (Self::key(event), Self::hash(event));
        let events = self.f().events.get();
        let mut events = events.borrow_mut();
        if events.keys.contains_key(&key) {
            return false;
        }
        let at = events.next;
        events.next += 1;
        events.keys.insert(key, at);
        events.all.insert(at, event.clone());
        match hash {
            Some(hash) => events.players.entry(hash).or_default().push(event.clone()),
            None => {
                events.others.insert(at, event.clone());
            }
        }
        true
    }
    fn find_same(&self, event: &GameTickEvent) -> Option<GameTickEvent> {
        let events = self.f().events.get();
        let events = events.borrow();
        events.keys.get(&Self::key(event)).and_then(|at| events.all.get(at).cloned())
    }
    pub fn add_or_update(&self, event: &GameTickEvent) -> bool {
        if let Some(old) = self.find_same(event) {
            if old.is_running() {
                return false;
            }
            self.remove(&old);
        }
        self.add(event)
    }
    pub fn event_is_contained(&self, event: &GameTickEvent) -> bool {
        self.find_same(event).is_some()
    }
    /// Removes the event in the store that is the same as this one, which need not be this one.
    pub fn remove(&self, event: &GameTickEvent) {
        let (key, hash) = (Self::key(event), Self::hash(event));
        let events = self.f().events.get();
        let mut events = events.borrow_mut();
        let Some(at) = events.keys.remove(&key) else { return };
        let old = events.all.remove(&at);
        match hash {
            Some(hash) => {
                if let Some(list) = events.players.get_mut(&hash) {
                    if let Some(i) = list.iter().position(|e| e.same(event)) {
                        list.remove(i);
                    }
                    if list.is_empty() {
                        events.players.remove(&hash);
                    }
                }
            }
            None => {
                events.others.remove(&at);
            }
        }
        drop(events);
        drop(old);
    }
    fn list<'a>(all: impl Iterator<Item = &'a GameTickEvent>) -> List<GameTickEvent> {
        List::from_vec(all.cloned().collect())
    }
    pub fn get_player_events(&self, hash: Option<i64>) -> List<GameTickEvent> {
        let events = self.f().events.get();
        let events = events.borrow();
        Self::list(hash.and_then(|h| events.players.get(&h)).into_iter().flatten())
    }
    pub fn get_player_events_player(&self, player: &Player) -> List<GameTickEvent> {
        self.get_player_events(Some(player.get_username_hash()))
    }
    pub fn get_non_player_events(&self) -> List<GameTickEvent> {
        Self::list(self.f().events.get().borrow().others.values())
    }
    pub fn get_tracked_events(&self) -> List<GameTickEvent> {
        Self::list(self.f().events.get().borrow().all.values())
    }
}

/// Runs events one after the other. The original has threads for this, but pinned to one.
#[derive(Clone, Default)]
pub struct ThreadPoolExecutor;
impl ThreadPoolExecutor {
    pub fn invoke_all(&self, events: &List<GameTickEvent>) {
        for event in events.each() {
            event.call();
        }
    }
}
