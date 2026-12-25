//! Where players are kept while they are away. The original uses a database for this.

use crate::prelude::*;
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

/// An item in an inventory or a bank: its number, what it is, how many, and if it is noted or wielded.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Kept {
    pub id: i64,
    pub catalog_id: i32,
    pub amount: i32,
    pub noted: bool,
    pub wielded: bool,
    pub durability: i32,
}

/// All that is known about a player.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Account {
    pub username: String,
    pub former_name: String,
    /// Names that were taken from them, and why.
    pub taken_names: Vec<(String, i32)>,
    pub email: String,
    pub password: String,
    pub previous_password: String,
    pub earlier_password: String,
    pub created: i64,
    pub created_from: String,
    pub last_login: i64,
    pub last_ip: String,
    pub group: i32,
    /// Combat style, combat level, total level, x, y, fatigue, kills, deaths, NPC kills, quest points.
    pub numbers: [i32; 10],
    /// Hair, top, trousers, skin, head, body.
    pub looks: [i32; 6],
    pub male: bool,
    pub blocks: [i8; 4],
    /// Automatic camera, one mouse button, sound off.
    pub switches: [bool; 3],
    pub muted_until: i64,
    pub max_levels: Vec<i32>,
    pub levels: Vec<i32>,
    pub experience: Vec<i32>,
    pub capped: Vec<i64>,
    pub inventory: Vec<Kept>,
    pub bank: Vec<Kept>,
    pub friends: Vec<(i64, String, String)>,
    pub ignored: Vec<(i64, i64)>,
    pub quests: Vec<(i32, i32)>,
    pub cache: Vec<(i32, String, String)>,
    pub kills: Vec<(i32, i32)>,
    pub recovery: Option<Questions>,
    pub new_recovery: Option<Questions>,
    pub contact: Option<Contact>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Questions {
    pub username: String,
    pub questions: [String; 5],
    pub answers: Vec<String>,
    pub set_at: i64,
    pub set_from: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Contact {
    pub username: String,
    pub full_name: String,
    pub zip_code: String,
    pub country: String,
    pub email: String,
    pub changed_at: i64,
    pub changed_from: String,
}

type Accounts = Rc<RefCell<BTreeMap<i32, Account>>>;

class! {
    pub Store(StoreFields): GameDatabase, "com.openrsc.server.database.Store" [] {
        accounts: Accounts,
        /// Accounts that may be different from when they were last written to a file.
        changed: Rc<RefCell<BTreeSet<i32>>>,
    }
    methods {
        GAME_DATABASE_GET_ITEM_ID_LIST: fn(&Obj) -> Set<Option<i64>> = |_| Set::new();
        GAME_DATABASE_START_TRANSACTION: fn(&Obj) = |_| {};
        GAME_DATABASE_COMMIT_TRANSACTION: fn(&Obj) = |_| {};
        GAME_DATABASE_ROLLBACK_TRANSACTION: fn(&Obj) = |_| {};
        GAME_DATABASE_QUERY_PLAYER_EXISTS: fn(&Obj, i32) -> bool = |this, id| Store::of(this).with(id, |_| ()).is_some();
        GAME_DATABASE_QUERY_PLAYER_EXISTS_STRING: fn(&Obj, &Str) -> bool = |this, name| Store::of(this).id(name).is_some();
        GAME_DATABASE_QUERY_GET_PROPER_USERNAME_CAPITALIZATION: fn(&Obj, &Str) -> PlayerFriend = |this, name| Store::of(this).friend(name);
        GAME_DATABASE_QUERY_PLAYER_ID_FROM_USERNAME: fn(&Obj, &Str) -> i32 = |this, name| Store::of(this).id(name).unwrap_or(-1);
        GAME_DATABASE_QUERY_RENAME_PLAYER: fn(&Obj, i32, &Str, &Str, &Str, i32) = |this, id, older, old, new, why| Store::of(this).rename(id, older, old, new, why);
        GAME_DATABASE_QUERY_IN_USE_ITEM_IDS: fn(&Obj) -> Array<Option<i64>> = |this| Store::of(this).item_ids();
        GAME_DATABASE_QUERY_ADD_DROP_LOG: fn(&Obj, &ItemDrop) = |_, _| {};
        GAME_DATABASE_QUERY_PLAYER_LOGIN_DATA: fn(&Obj, &Str) -> PlayerLoginData = |this, name| Store::of(this).login_data(|a| same_name(&a.username, name));
        GAME_DATABASE_QUERY_PLAYER_LOGIN_DATA_BY_FORMER_NAME: fn(&Obj, &Str) -> PlayerLoginData = |this, name| Store::of(this).login_data(|a| same_name(&a.former_name, name));
        GAME_DATABASE_QUERY_FORMER_NAME_INVOLUNTARY_CHANGE: fn(&Obj, &Str) -> InvoluntaryChangeDetails = |this, name| Store::of(this).taken_name(name);
        GAME_DATABASE_QUERY_PLAYER_RECOVERY_CHANGES: fn(&Obj, &Player) -> Array<PlayerRecoveryQuestions> =
            |this, player| Array::from_vec(Store::of(this).with(player.get_database_id(), |a| a.new_recovery.clone()).flatten().iter().map(Questions::out).collect());
        GAME_DATABASE_QUERY_CREATE_PLAYER: fn(&Obj, &Str, &Str, &Str, i64, &Str) = |this, name, email, password, _, ip| Store::of(this).create_account(name, email, password, ip);
        GAME_DATABASE_QUERY_INITIALIZE_MAX_STATS: fn(&Obj, i32) = |_, _| {};
        GAME_DATABASE_QUERY_INITIALIZE_STATS: fn(&Obj, i32) = |_, _| {};
        GAME_DATABASE_QUERY_INITIALIZE_EXP: fn(&Obj, i32) = |_, _| {};
        GAME_DATABASE_QUERY_INITIALIZE_EXP_CAPPED: fn(&Obj, i32) = |_, _| {};
        GAME_DATABASE_QUERY_LOAD_PLAYER_DATA: fn(&Obj, &Player) -> PlayerData = |this, player| Store::of(this).data(&player.get_username());
        GAME_DATABASE_QUERY_INSERT_LOGIN_ATTEMPT: fn(&Obj, &LoginLog) -> bool = |_, _| true;
        GAME_DATABASE_QUERY_LOAD_PLAYER_INV_ITEMS: fn(&Obj, i32) -> Array<PlayerInventory> = |this, id| Store::of(this).inventory(id);
        GAME_DATABASE_QUERY_LOAD_PLAYER_BANK_ITEMS: fn(&Obj, i32) -> Array<PlayerBank> = |this, id| Store::of(this).bank(id);
        GAME_DATABASE_QUERY_LOAD_PLAYER_FRIENDS: fn(&Obj, &Player) -> Array<PlayerFriend> = |this, player| Store::of(this).list(player, |a| &a.friends, |f| {
            let friend = PlayerFriend::new();
            friend.f().player_hash.set(f.0);
            friend.f().player_name.set(text(&f.1));
            friend.f().former_name.set(text(&f.2));
            friend
        });
        GAME_DATABASE_QUERY_LOAD_PLAYER_IGNORED: fn(&Obj, &Player) -> Array<PlayerIgnore> = |this, player| Store::of(this).list(player, |a| &a.ignored, |i| {
            let ignored = PlayerIgnore::new();
            ignored.f().ignored_username_hash.set(i.0);
            ignored.f().ignored_former_username_hash.set(i.1);
            ignored
        });
        GAME_DATABASE_QUERY_LOAD_PLAYER_QUESTS: fn(&Obj, &Player) -> Array<PlayerQuest> = |this, player| Store::of(this).list(player, |a| &a.quests, |q| {
            let quest = PlayerQuest::new();
            quest.f().quest_id.set(q.0);
            quest.f().stage.set(q.1);
            quest
        });
        GAME_DATABASE_QUERY_LOAD_PLAYER_CACHE: fn(&Obj, &Player) -> Array<PlayerCache> = |this, player| Store::of(this).list(player, |a| &a.cache, |c| {
            let cache = PlayerCache::new();
            cache.f().type_.set(c.0);
            cache.f().key.set(text(&c.1));
            cache.f().value.set(text(&c.2));
            cache
        });
        GAME_DATABASE_QUERY_LOAD_PLAYER_NPC_KILLS: fn(&Obj, &Player) -> Array<PlayerNpcKills> = |this, player| Store::of(this).list(player, |a| &a.kills, |k| {
            let kills = PlayerNpcKills::new();
            kills.f().npc_id.set(k.0);
            kills.f().kill_count.set(k.1);
            kills
        });
        GAME_DATABASE_QUERY_LOAD_PLAYER_SKILLS: fn(&Obj, &Player, bool) -> Array<PlayerSkills> = |this, player, max| Store::of(this).skills(player.get_database_id(), max);
        GAME_DATABASE_QUERY_LOAD_PLAYER_EXPERIENCE: fn(&Obj, i32) -> Array<PlayerExperience> = |this, id| Store::of(this).experience(id);
        GAME_DATABASE_QUERY_LOAD_PLAYER_EXPERIENCE_CAPPED: fn(&Obj, i32) -> Array<PlayerExperienceCapped> = |this, id| Store::of(this).capped(id);
        GAME_DATABASE_QUERY_PREVIOUS_PASSWORD: fn(&Obj, i32) -> Str = |this, id| text(&Store::of(this).with(id, |a| a.previous_password.clone()).unwrap_or_default());
        GAME_DATABASE_QUERY_PLAYER_RECOVERY_DATA: fn(&Obj, i32, &Str) -> PlayerRecoveryQuestions = |this, id, table| {
            Store::of(this).with(id, |a| a.questions(table).clone()).flatten().map_or_else(null, |q| q.out())
        };
        GAME_DATABASE_QUERY_INSERT_PLAYER_RECOVERY_DATA: fn(&Obj, i32, &PlayerRecoveryQuestions, &Str) = |this, id, questions, table| {
            Store::of(this).with(id, |a| *a.questions(table) = Some(Questions::of(questions)));
        };
        GAME_DATABASE_QUERY_CANCEL_RECOVERY_CHANGE: fn(&Obj, i32) = |this, id| { Store::of(this).with(id, |a| a.new_recovery = None); };
        GAME_DATABASE_QUERY_CONTACT_DETAILS: fn(&Obj, i32) -> PlayerContactDetails = |this, id| Store::of(this).with(id, |a| a.contact.clone()).flatten().map_or_else(null, |c| c.out());
        GAME_DATABASE_QUERY_INSERT_CONTACT_DETAILS: fn(&Obj, i32, &PlayerContactDetails) = |this, id, c| { Store::of(this).with(id, |a| a.contact = Some(Contact::of(c))); };
        GAME_DATABASE_QUERY_UPDATE_CONTACT_DETAILS: fn(&Obj, i32, &PlayerContactDetails) = |this, id, c| { Store::of(this).with(id, |a| a.contact = Some(Contact::of(c))); };
        GAME_DATABASE_QUERY_SAVE_PLAYER_DATA_2: fn(&Obj, i32, &PlayerData) = |this, id, data| Store::of(this).save_data(id, data);
        GAME_DATABASE_SAVE_PLAYER_INVENTORY_2: fn(&Obj, i32, &Array<PlayerInventory>) = |this, id, all| {
            let all = all.each().map(|i| Kept {
                id: i.f().item_id.get(),
                catalog_id: i.f().catalog_id.get(),
                amount: i.f().amount.get(),
                noted: i.f().noted.get(),
                wielded: i.f().wielded.get(),
                durability: i.f().durability.get(),
            }).collect();
            Store::of(this).with(id, |a| a.inventory = all);
        };
        GAME_DATABASE_SAVE_PLAYER_BANK_2: fn(&Obj, i32, &Array<PlayerBank>) = |this, id, all| {
            let all = all.each().map(|i| {
                let status = i.f().item_status.get();
                Kept { id: i.f().item_id.get(), catalog_id: status.get_catalog_id(), amount: status.get_amount(), noted: status.get_noted(), wielded: false, durability: status.get_durability() }
            }).collect();
            Store::of(this).with(id, |a| a.bank = all);
        };
        GAME_DATABASE_QUERY_SAVE_PLAYER_FRIENDS_2: fn(&Obj, i32, &Array<PlayerFriend>) = |this, id, all| Store::of(this).save_friends(id, all);
        GAME_DATABASE_QUERY_SAVE_PLAYER_IGNORED_2: fn(&Obj, i32, &Array<PlayerIgnore>) = |this, id, all| {
            let all = all.each().map(|i| (i.f().ignored_username_hash.get(), i.f().ignored_former_username_hash.get())).collect();
            Store::of(this).with(id, |a| a.ignored = all);
        };
        GAME_DATABASE_QUERY_SAVE_PLAYER_QUESTS_2: fn(&Obj, i32, &Array<PlayerQuest>) = |this, id, all| {
            let all = all.each().map(|q| (q.f().quest_id.get(), q.f().stage.get())).collect();
            Store::of(this).with(id, |a| a.quests = all);
        };
        GAME_DATABASE_QUERY_SAVE_PLAYER_CACHE_2: fn(&Obj, i32, &Array<PlayerCache>) = |this, id, all| {
            let all = all.each().map(|c| (c.f().type_.get(), string(&c.f().key.get()), string(&c.f().value.get()))).collect();
            Store::of(this).with(id, |a| a.cache = all);
        };
        GAME_DATABASE_QUERY_SAVE_PLAYER_NPC_KILLS_2: fn(&Obj, i32, &Array<PlayerNpcKills>) = |this, id, all| {
            let all: Vec<_> = all.each().map(|k| (k.f().npc_id.get(), k.f().kill_count.get())).collect();
            Store::of(this).with(id, |a| for k in all {
                match a.kills.iter_mut().find(|old| old.0 == k.0) {
                    Some(old) => old.1 = k.1,
                    None => a.kills.push(k),
                }
            });
        };
        GAME_DATABASE_QUERY_SAVE_PLAYER_MAX_SKILLS: fn(&Obj, i32, &Array<PlayerSkills>) = |this, id, all| {
            let all: Vec<_> = all.each().map(|s| (s.f().skill_id.get(), s.f().skill_level.get())).collect();
            Store::of(this).with(id, |a| all.iter().for_each(|s| put(&mut a.max_levels, s.0, s.1)));
        };
        GAME_DATABASE_QUERY_SAVE_PLAYER_SKILLS_2: fn(&Obj, i32, &Array<PlayerSkills>) = |this, id, all| {
            let all: Vec<_> = all.each().map(|s| (s.f().skill_id.get(), s.f().skill_level.get())).collect();
            Store::of(this).with(id, |a| all.iter().for_each(|s| put(&mut a.levels, s.0, s.1)));
        };
        GAME_DATABASE_QUERY_SAVE_PLAYER_EXPERIENCE_2: fn(&Obj, i32, &Array<PlayerExperience>) = |this, id, all| {
            let all: Vec<_> = all.each().map(|s| (s.f().skill_id.get(), s.f().experience.get())).collect();
            Store::of(this).with(id, |a| all.iter().for_each(|s| put(&mut a.experience, s.0, s.1)));
        };
        GAME_DATABASE_QUERY_SAVE_PLAYER_MAX_SKILL: fn(&Obj, i32, i32, i32) = |this, id, skill, level| { Store::of(this).with(id, |a| put(&mut a.max_levels, skill, level)); };
        GAME_DATABASE_QUERY_SAVE_PLAYER_EXP_CAPPED: fn(&Obj, i32, i32, i64) = |this, id, skill, date| { Store::of(this).with(id, |a| put(&mut a.capped, skill, date)); };
        GAME_DATABASE_QUERY_SAVE_PASSWORD: fn(&Obj, i32, &Str) = |this, id, new| { Store::of(this).with(id, |a| a.password = string(new)); };
        GAME_DATABASE_QUERY_SAVE_PREVIOUS_PASSWORDS: fn(&Obj, i32, &Str, &Str) = |this, id, last, earlier| {
            Store::of(this).with(id, |a| (a.previous_password, a.earlier_password) = (string(last), string(earlier)));
        };
        GAME_DATABASE_QUERY_INSERT_FORMER_NAME: fn(&Obj, i32, &Str, &Str, i32, &Str) = |this, id, name, _, why, _| {
            Store::of(this).with(id, |a| a.taken_names.push((string(name), why)));
        };
    }
}

fn string(text: &Str) -> String {
    if text.is_null() { String::new() } else { text.str().to_string() }
}
fn text(from: &str) -> Str {
    Str::from(from)
}
fn same_name(a: &str, b: &Str) -> bool {
    !b.is_null() && a.eq_ignore_ascii_case(b.str())
}
fn put<T: Clone + Default>(all: &mut Vec<T>, at: i32, value: T) {
    let at = at as usize;
    if all.len() <= at {
        all.resize(at + 1, T::default());
    }
    all[at] = value;
}

impl Account {
    fn questions(&mut self, table: &Str) -> &mut Option<Questions> {
        if table.str() == "player_recovery" { &mut self.recovery } else { &mut self.new_recovery }
    }
}

impl Questions {
    fn of(q: &PlayerRecoveryQuestions) -> Self {
        let f = q.f();
        Questions {
            username: string(&f.username.get()),
            questions: [&f.question1, &f.question2, &f.question3, &f.question4, &f.question5].map(|q| string(&q.get())),
            answers: f.answers.get().each().map(|a| string(&a)).collect(),
            set_at: f.date_set.get(),
            set_from: string(&f.ip_set.get()),
        }
    }
    fn out(&self) -> PlayerRecoveryQuestions {
        let it = PlayerRecoveryQuestions::new();
        let f = it.f();
        f.username.set(text(&self.username));
        for (to, from) in [&f.question1, &f.question2, &f.question3, &f.question4, &f.question5].into_iter().zip(&self.questions) {
            to.set(text(from));
        }
        f.answers.set(Array::from_vec(self.answers.iter().map(|a| text(a)).collect()));
        f.date_set.set(self.set_at);
        f.ip_set.set(text(&self.set_from));
        it
    }
}

impl Contact {
    fn of(c: &PlayerContactDetails) -> Self {
        let f = c.f();
        Contact {
            username: string(&f.username.get()),
            full_name: string(&f.full_name.get()),
            zip_code: string(&f.zip_code.get()),
            country: string(&f.country.get()),
            email: string(&f.email.get()),
            changed_at: f.date_modified.get(),
            changed_from: string(&f.ip.get()),
        }
    }
    fn out(&self) -> PlayerContactDetails {
        let it = PlayerContactDetails::new();
        let f = it.f();
        f.username.set(text(&self.username));
        f.full_name.set(text(&self.full_name));
        f.zip_code.set(text(&self.zip_code));
        f.country.set(text(&self.country));
        f.email.set(text(&self.email));
        f.date_modified.set(self.changed_at);
        f.ip.set(text(&self.changed_from));
        it
    }
}

impl Store {
    pub fn new(server: &Server) -> Self {
        let this = Self::create();
        (*this).f().server.set(server.clone());
        this
    }
    /// All accounts by number.
    pub fn accounts(&self) -> Accounts {
        self.f().accounts.get()
    }
    /// Those that may have changed since the last time, to be written to a file.
    pub fn changed(&self) -> Vec<(i32, Account)> {
        let changed = self.f().changed.get().take();
        let accounts = self.accounts();
        let accounts = accounts.borrow();
        changed.into_iter().filter_map(|id| Some((id, accounts.get(&id)?.clone()))).collect()
    }
    fn with<T>(&self, id: i32, run: impl FnOnce(&mut Account) -> T) -> Option<T> {
        self.f().changed.get().borrow_mut().insert(id);
        self.accounts().borrow_mut().get_mut(&id).map(run)
    }
    fn id(&self, name: &Str) -> Option<i32> {
        self.accounts().borrow().iter().find(|a| same_name(&a.1.username, name)).map(|a| *a.0)
    }
    fn create_account(&self, name: &Str, email: &Str, password: &Str, ip: &Str) {
        let accounts = self.accounts();
        let id = accounts.borrow().keys().next_back().map_or(1, |id| id + 1);
        let skills = self.get_server().get_constants().get_skills().get_skills_count() as usize;
        let mut account = Account {
            username: string(name),
            email: string(email),
            password: string(password),
            created: System::current_time_millis() / 1000,
            created_from: string(ip),
            last_ip: "0.0.0.0".into(),
            group: 10,
            numbers: [0, 3, 27, 216, 451, 0, 0, 0, 0, 0],
            looks: [2, 8, 14, 0, 1, 2],
            male: true,
            switches: [true, false, false],
            max_levels: vec![1; skills],
            levels: vec![1; skills],
            experience: vec![0; skills],
            capped: vec![0; skills],
            ..Account::default()
        };
        let hits = Skill::HITS().get().id();
        put(&mut account.max_levels, hits.unwrap_or(0), 10);
        put(&mut account.levels, hits.unwrap_or(0), 10);
        put(&mut account.experience, hits.unwrap_or(0), 4616);
        accounts.borrow_mut().insert(id, account);
        self.f().changed.get().borrow_mut().insert(id);
    }
    /// Notes that a player is here now.
    pub fn set_online(&self, id: i32, ip: &Str) {
        self.with(id, |a| (a.last_login, a.last_ip) = (System::current_time_millis() / 1000, string(ip)));
    }
    fn friend(&self, name: &Str) -> PlayerFriend {
        let Some(id) = self.id(name) else { return null() };
        self.with(id, |a| {
            let friend = PlayerFriend::new();
            friend.f().player_name.set(text(&a.username));
            friend.f().player_hash.set(DataConversions::username_to_hash(&text(&a.username)));
            friend.f().former_name.set(text(&a.former_name));
            friend.f().group_id.set(a.group);
            friend
        })
        .unwrap_or_else(null)
    }
    fn login_data(&self, is: impl Fn(&Account) -> bool) -> PlayerLoginData {
        let accounts = self.accounts();
        let accounts = accounts.borrow();
        let Some((id, a)) = accounts.iter().find(|a| is(a.1)) else { return null() };
        let data = PlayerLoginData::new();
        data.f().username.set(text(&a.username));
        data.f().id.set(*id);
        data.f().group_id.set(a.group);
        data.f().password.set(text(&a.password));
        data.f().salt.set(s(""));
        data
    }
    fn taken_name(&self, name: &Str) -> InvoluntaryChangeDetails {
        let accounts = self.accounts();
        let accounts = accounts.borrow();
        let Some((of, why)) = accounts.values().find_map(|a| Some((a, a.taken_names.iter().find(|t| same_name(&t.0, name))?.1))) else { return null() };
        let details = InvoluntaryChangeDetails::new();
        details.f().username.set(text(&of.username));
        details.f().change_type.set(UsernameChangeType::get_by_id(Some(why)));
        details
    }
    fn rename(&self, id: i32, older: &Str, old: &Str, new: &Str, why: i32) {
        let former = match why {
            _ if why == UsernameChangeType::VOLUNTARY.id() => old.clone(),
            _ if why == UsernameChangeType::RELEASED.id() => cat!("$", old),
            _ if why == UsernameChangeType::REMOVE_FORMER_NAME.id() => s(""),
            _ => older.clone(),
        };
        let old_hash = DataConversions::username_to_hash(old);
        let new_hash = DataConversions::username_to_hash(new);
        let former_hash = match why {
            _ if why == UsernameChangeType::REMOVE_FORMER_NAME.id() => 0,
            _ if why == UsernameChangeType::VOLUNTARY.id() || why == UsernameChangeType::RELEASED.id() => old_hash,
            _ => DataConversions::username_to_hash(older),
        };
        let (accounts, changed) = (self.accounts(), self.f().changed.get());
        for (at, a) in accounts.borrow_mut().iter_mut() {
            changed.borrow_mut().insert(*at);
            if *at == id {
                (a.username, a.former_name) = (string(new), string(&former));
            }
            for f in a.friends.iter_mut().filter(|f| same_name(&f.1, old)) {
                *f = (new_hash, string(new), string(&former));
            }
            for i in a.ignored.iter_mut().filter(|i| i.0 == old_hash) {
                *i = (new_hash, former_hash);
            }
        }
    }
    fn item_ids(&self) -> Array<Option<i64>> {
        Array::from_vec(self.accounts().borrow().values().flat_map(|a| a.inventory.iter().chain(&a.bank).map(|i| Some(i.id))).collect())
    }
    fn data(&self, name: &Str) -> PlayerData {
        let Some(id) = self.id(name) else { return null() };
        self.with(id, |a| {
            let data = PlayerData::new();
            let f = data.f();
            f.player_id.set(id);
            f.group_id.set(a.group);
            f.username.set(text(&a.username));
            f.former_name.set(text(&a.former_name));
            f.login_date.set(a.last_login);
            f.login_ip.set(text(&a.last_ip));
            for (to, from) in Self::numbers(f).into_iter().zip(a.numbers) {
                to.set(from);
            }
            for (to, from) in Self::looks(f).into_iter().zip(a.looks) {
                to.set(from);
            }
            for (to, from) in Self::blocks(f).into_iter().zip(a.blocks) {
                to.set(from);
            }
            for (to, from) in Self::switches(f).into_iter().zip(a.switches) {
                to.set(from);
            }
            f.male.set(a.male);
            f.mute_expires.set(a.muted_until);
            data
        })
        .unwrap_or_else(null)
    }
    fn numbers(f: &PlayerDataFields) -> [&Field<i32>; 10] {
        [&f.combat_style, &f.combat_level, &f.total_level, &f.x_location, &f.y_location, &f.fatigue, &f.kills, &f.deaths, &f.npc_kills, &f.quest_points]
    }
    fn looks(f: &PlayerDataFields) -> [&Field<i32>; 6] {
        [&f.hair_colour, &f.top_colour, &f.trouser_colour, &f.skin_colour, &f.head_sprite, &f.body_sprite]
    }
    fn blocks(f: &PlayerDataFields) -> [&Field<i8>; 4] {
        [&f.block_chat, &f.block_private, &f.block_trade, &f.block_duel]
    }
    fn switches(f: &PlayerDataFields) -> [&Field<bool>; 3] {
        [&f.camera_auto, &f.one_mouse, &f.sound_off]
    }
    fn save_data(&self, id: i32, data: &PlayerData) {
        let f = data.f();
        self.with(id, |a| {
            a.group = f.group_id.get();
            a.numbers = Self::numbers(f).map(|n| n.get());
            a.looks = Self::looks(f).map(|n| n.get());
            a.blocks = Self::blocks(f).map(|n| n.get());
            a.switches = Self::switches(f).map(|n| n.get());
            a.male = f.male.get();
            a.muted_until = f.mute_expires.get();
        });
    }
    fn list<R, T: Clone + 'static>(&self, player: &Player, of: impl FnOnce(&Account) -> &Vec<R>, to: impl Fn(&R) -> T) -> Array<T> {
        Array::from_vec(self.with(player.get_database_id(), |a| of(a).iter().map(to).collect()).unwrap_or_default())
    }
    fn inventory(&self, id: i32) -> Array<PlayerInventory> {
        let all = self.with(id, |a| a.inventory.clone()).unwrap_or_default();
        Array::from_vec(all.iter().enumerate().map(|(slot, kept)| {
            let it = PlayerInventory::new();
            let item = Item::new(kept.catalog_id);
            item.set_item_id(kept.id);
            let status = item.get_item_status();
            status.set_amount(kept.amount);
            status.set_noted(kept.noted);
            status.set_wielded(kept.wielded);
            status.set_durability(kept.durability);
            it.f().item_id.set(kept.id);
            it.f().slot.set(slot as i32);
            it.f().item.set(item);
            it
        }).collect())
    }
    fn bank(&self, id: i32) -> Array<PlayerBank> {
        let all = self.with(id, |a| a.bank.clone()).unwrap_or_default();
        Array::from_vec(all.iter().map(|kept| {
            let it = PlayerBank::new();
            let status = ItemStatus::new();
            status.set_catalog_id(kept.catalog_id);
            status.set_amount(kept.amount);
            status.set_noted(kept.noted);
            status.set_wielded(kept.wielded);
            status.set_durability(kept.durability);
            it.f().item_id.set(kept.id);
            it.f().item_status.set(status);
            it
        }).collect())
    }
    fn skills(&self, id: i32, max: bool) -> Array<PlayerSkills> {
        let all = self.with(id, |a| if max { a.max_levels.clone() } else { a.levels.clone() }).unwrap_or_default();
        Array::from_vec(all.iter().enumerate().map(|(skill, level)| {
            let it = PlayerSkills::new();
            it.f().skill_id.set(skill as i32);
            it.f().skill_level.set(*level);
            it
        }).collect())
    }
    fn experience(&self, id: i32) -> Array<PlayerExperience> {
        let all = self.with(id, |a| a.experience.clone()).unwrap_or_default();
        Array::from_vec(all.iter().enumerate().map(|(skill, experience)| {
            let it = PlayerExperience::new();
            it.f().skill_id.set(skill as i32);
            it.f().experience.set(*experience);
            it
        }).collect())
    }
    fn capped(&self, id: i32) -> Array<PlayerExperienceCapped> {
        let all = self.with(id, |a| a.capped.clone()).unwrap_or_default();
        Array::from_vec(all.iter().enumerate().map(|(skill, date)| {
            let it = PlayerExperienceCapped::new();
            it.f().skill_id.set(skill as i32);
            it.f().date_when_capped.set(*date);
            it
        }).collect())
    }
    /// Old friends keep their places, new ones go to the end.
    fn save_friends(&self, id: i32, all: &Array<PlayerFriend>) {
        let new: Vec<_> = all.each().map(|f| (f.f().player_hash.get(), string(&f.f().player_name.get()), string(&f.f().former_name.get())))
            .filter(|f| !DataConversions::hash_to_username(f.0).equals_ignore_case(&s("invalid_name"))).collect();
        self.with(id, |a| {
            a.friends.retain(|old| new.iter().any(|f| f.0 == old.0));
            for f in new {
                match a.friends.iter_mut().find(|old| old.0 == f.0) {
                    Some(old) => *old = f,
                    None => a.friends.push(f),
                }
            }
        });
    }
}
