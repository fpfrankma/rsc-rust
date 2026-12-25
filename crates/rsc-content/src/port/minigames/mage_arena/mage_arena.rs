// Translated from com.openrsc.server.plugins.authentic.minigames.mage_arena.MageArena by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub MageArena(MageArenaFields): Obj, "com.openrsc.server.plugins.authentic.minigames.mage_arena.MageArena" [MiniGameInterface, TalkNpcTrigger, KillNpcTrigger, OpLocTrigger, TakeObjTrigger, SpellNpcTrigger, AttackNpcTrigger, PlayerDeathTrigger] {
        staves: Array<i32>,
    }
    methods {
        MINI_GAME_INTERFACE_GET_MINI_GAME_ID: fn(&Obj) -> i32 = |this| MageArena::of(this).get_mini_game_id();
        MINI_GAME_INTERFACE_GET_MINI_GAME_NAME: fn(&Obj) -> Str = |this| MageArena::of(this).get_mini_game_name();
        MINI_GAME_INTERFACE_IS_MEMBERS: fn(&Obj) -> bool = |this| MageArena::of(this).is_members();
        MINI_GAME_INTERFACE_HANDLE_REWARD: fn(&Obj, &Player) = |this, player| MageArena::of(this).handle_reward(player);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| MageArena::of(this).on_talk_npc(player, n);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| MageArena::of(this).block_talk_npc(player, n);
        KILL_NPC_TRIGGER_BLOCK_KILL_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| MageArena::of(this).block_kill_npc(player, n);
        KILL_NPC_TRIGGER_ON_KILL_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| MageArena::of(this).on_kill_npc(player, n);
        SPELL_NPC_TRIGGER_ON_SPELL_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| MageArena::of(this).on_spell_npc(player, n);
        SPELL_NPC_TRIGGER_BLOCK_SPELL_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| MageArena::of(this).block_spell_npc(player, n);
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, player, obj, command| MageArena::of(this).block_op_loc(player, obj, command);
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, player, obj, command| MageArena::of(this).on_op_loc(player, obj, command);
        ATTACK_NPC_TRIGGER_ON_ATTACK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, affectedmob| MageArena::of(this).on_attack_npc(player, affectedmob);
        ATTACK_NPC_TRIGGER_BLOCK_ATTACK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| MageArena::of(this).block_attack_npc(player, n);
        PLAYER_DEATH_TRIGGER_ON_PLAYER_DEATH: for<'b> fn(&'b Obj, &'b Player) -> Later<'b, ()> = |this, player| MageArena::of(this).on_player_death(player);
        PLAYER_DEATH_TRIGGER_BLOCK_PLAYER_DEATH: fn(&Obj, &Player) -> bool = |this, player| MageArena::of(this).block_player_death(player);
        TAKE_OBJ_TRIGGER_BLOCK_TAKE_OBJ: fn(&Obj, &Player, &GroundItem) -> bool = |this, player, i| MageArena::of(this).block_take_obj(player, i);
        TAKE_OBJ_TRIGGER_ON_TAKE_OBJ: for<'b> fn(&'b Obj, &'b Player, &'b GroundItem) -> Later<'b, ()> = |this, player, i| MageArena::of(this).on_take_obj(player, i);
    }
}

impl MageArena {
    pub const SARADOMIN_STONE: i32 = 1152;
    pub const GUTHIX_STONE: i32 = 1153;
    pub const ZAMORAK_STONE: i32 = 1154;
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        self.f().staves.set(arr!([ItemId::STAFF.id(), ItemId::MAGIC_STAFF.id(), ItemId::STAFF_OF_AIR.id(), ItemId::STAFF_OF_WATER.id(), ItemId::STAFF_OF_EARTH.id(), ItemId::STAFF_OF_FIRE.id(), ItemId::STAFF_OF_SARADOMIN.id(), ItemId::STAFF_OF_ZAMORAK.id(), ItemId::STAFF_OF_GUTHIX.id()]));
    }
    pub fn get_mini_game_id(&self) -> i32 {
        return Minigames::MAGE_ARENA;
    }
    pub fn get_mini_game_name(&self) -> Str {
        return s("Mage Arena (members)");
    }
    pub fn is_members(&self) -> bool {
        return true;
    }
    pub fn handle_reward(&self, player: &Player) {
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if Functions::get_max_level(player, Skill::MAGIC().get().id().unwrap()) < 60 {
                Functions::say_3(player, n, &arr!([s("hello there"), s("what is this place?")])).await;
                Functions::npcsay(player, n, &arr!([s("do not waste my time with trivial questions!"), s("i am the great kolodion, master of battle magic"), s("i have an arena to run")])).await;
                Functions::say_3(player, n, &arr!([s("can i enter?")])).await;
                Functions::npcsay(player, n, &arr!([s("hah, a wizard of your level..don't be absurd")])).await;
            } else if player.get_cache().has_key(&s("mage_arena")) {
                let stage: i32 = player.get_cache().get_int(&s("mage_arena"));
                if stage == 1 {
                    Functions::say_3(player, n, &arr!([s("hi")])).await;
                    Functions::npcsay(player, n, &arr!([s("you return young conjurer.."), s("..you obviously have a taste for the darkside of magic"), s("let us continue with the battle...now")])).await;
                    if self.cant_go(player) {
                        self.cant_go_message(player).await;
                        return;
                    }
                    Functions::teleport(player, 229, 130);
                    Functions::delay().await;
                    Functions::set_current_level(player, Skill::ATTACK().get().id().unwrap(), 0);
                    Functions::set_current_level(player, Skill::STRENGTH().get().id().unwrap(), 0);
                    self.spawn_kolodion_3(player, player.get_cache().get_int(&s("kolodion_stage")), true);
                } else if stage == 2 {
                    Functions::say_3(player, n, &arr!([s("hello kolodion")])).await;
                    Functions::npcsay(player, n, &arr!([s("hello  young mage.. you're a tough one you")])).await;
                    Functions::say_3(player, n, &arr!([s("what now?")])).await;
                    Functions::npcsay(player, n, &arr!([s("step into the magic pool, it will take you to the chamber"), s("there you must decide which god you'll represent in the arena")])).await;
                    Functions::say_3(player, n, &arr!([s("ok .. thanks kolodion")])).await;
                    Functions::npcsay(player, n, &arr!([s("that's what i'm here for")])).await;
                } else if stage >= 3 {
                    Functions::say_3(player, n, &arr!([s("hello kolodion")])).await;
                    Functions::npcsay(player, n, &arr!([s("hey there, how are you?, enjoying the bloodshed?")])).await;
                    Functions::say_3(player, n, &arr!([s("it's not bad, i've seen worse")])).await;
                    let menu: i32 = Functions::multi_3(player, n, &arr!([s("i think i've had enough for now"), s("how can i use my new spells outside of the arena?")])).await;
                    if menu == 0 {
                        Functions::npcsay(player, n, &arr!([s("shame , you're a good battle mage"), s("hope to see you soon")])).await;
                    } else if menu == 1 {
                        Functions::npcsay(player, n, &arr!([s("experience my friend, experience"), s("once you've used the spell enough times in the arena..."), s("...you'll be able to use them in the rest of runescape")])).await;
                        Functions::say_3(player, n, &arr!([s("good stuff")])).await;
                        Functions::npcsay(player, n, &arr!([s("not so good for the citizens, they won't stand a chance")])).await;
                        Functions::say_3(player, n, &arr!([s("how am i doing so far?")])).await;
                        if player.get_cache().has_key(&s("Saradomin strike_casts")) && player.get_cache().get_int(&s("Saradomin strike_casts")) >= 100 {
                            Functions::npcsay(player, n, &arr!([s("you're fully trained to use the strike spell anywhere")])).await;
                        } else {
                            Functions::npcsay(player, n, &arr!([s("you still need to train with the strike spell..."), s("...inside the arena before you can use it outside")])).await;
                        }
                        if player.get_cache().has_key(&s("Claws of Guthix_casts")) && player.get_cache().get_int(&s("Claws of Guthix_casts")) >= 100 {
                            Functions::npcsay(player, n, &arr!([s("you're fully trained to use the claw spell anywhere")])).await;
                        } else {
                            Functions::npcsay(player, n, &arr!([s("you still need to train with the claw spell..."), s("...inside the arena before you can use it outside")])).await;
                        }
                        if player.get_cache().has_key(&s("Flames of Zamorak_casts")) && player.get_cache().get_int(&s("Flames of Zamorak_casts")) >= 100 {
                            Functions::npcsay(player, n, &arr!([s("you're fully trained to use the flame spell anywhere")])).await;
                        } else {
                            Functions::npcsay(player, n, &arr!([s("you still need to train with the flame spell..."), s("...inside the arena before you can use it outside")])).await;
                        }
                    }
                }
            } else {
                Functions::say_3(player, n, &arr!([s("hello there"), s("what is this place?")])).await;
                Functions::npcsay(player, n, &arr!([s("i am the great kolodion, master of battle magic ..."), s("... and this is my battle arena"), s("top wizards travel from all over to fight here")])).await;
                let choice: i32 = Functions::multi_3(player, n, &arr!([s("can i fight here?"), s("what's the point of that?"), s("that's barbaric")])).await;
                if choice == 0 {
                    self.canifight(player, n).await;
                } else if choice == 1 {
                    self.whatsthepoint(player, n).await;
                } else if choice == 2 {
                    self.barbaric(player, n).await;
                }
            }
        })
    }
    pub fn canifight<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::npcsay(player, n, &arr!([s("my arena is open to any high level wizard"), s("but this is no game traveller, wizards fall in this arena.."), s("..never to rise again, the strongest of mage's have been destroyed"), s("but if you're sure you want in?")])).await;
            let choice: i32 = Functions::multi_3(player, n, &arr!([s("yes indeedy"), s("no, i don't")])).await;
            if choice == 0 {
                self.joinfight(player, n).await;
            } else if choice == 1 {
                Functions::npcsay(player, n, &arr!([s("your loss")])).await;
            }
        })
    }
    pub fn whatsthepoint<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::npcsay(player, n, &arr!([s("we learn how to use our magic to it fullest..."), s("..,how to channel forces of the cosmos into our world.."), s("..,but mainly I just like blasting people into dust")])).await;
            let choice: i32 = Functions::multi_3(player, n, &arr!([s("can i fight here?"), s("that's barbaric")])).await;
            if choice == 0 {
                self.canifight(player, n).await;
            } else if choice == 1 {
                self.barbaric(player, n).await;
            }
        })
    }
    pub fn barbaric<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::npcsay(player, n, &arr!([s("nope, it's magic, but I know what you mean"), s("so do you want to join us?")])).await;
            let choice: i32 = Functions::multi_3(player, n, &arr!([s("yes indeedy"), s("no, i don't")])).await;
            if choice == 0 {
                self.joinfight(player, n).await;
            } else if choice == 1 {
                Functions::npcsay(player, n, &arr!([s("your loss")])).await;
            }
        })
    }
    pub fn joinfight<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::npcsay(player, n, &arr!([s("good..good, you have a healthy sense of competition"), s("remember traveller in my arena hand to hand combat is useless"), s("your strength will diminish as you enter the arena"), s("but the spells you can learn are amongst the most powerful in runescape"), s("before i can accept you in, we must duel"), s("you may not take armour or weapons into the arena")])).await;
            if self.cant_go(player) {
                self.cant_go_message(player).await;
            } else {
                let choice: i32 = Functions::multi_3(player, n, &arr!([s("ok let's fight"), s("no thanks")])).await;
                if choice == 0 {
                    Functions::npcsay(player, n, &arr!([s("I must check that you're up to scratch")])).await;
                    Functions::say_3(player, n, &arr!([s("you don't need to worry about that")])).await;
                    Functions::npcsay(player, n, &arr!([s("not just any magician can enter traveller"), s("only the most powerful, the most feared"), s("before you use the power of this arena"), s("you must prove yourself against me"), s("now!")])).await;
                    if !player.get_cache().has_key(&s("mage_arena")) {
                        player.get_cache().set(&s("mage_arena"), 1);
                    }
                    Functions::teleport(player, 229, 130);
                    Functions::delay().await;
                    Functions::set_current_level(player, Skill::ATTACK().get().id().unwrap(), 0);
                    Functions::set_current_level(player, Skill::STRENGTH().get().id().unwrap(), 0);
                    self.spawn_kolodion_3(player, NpcId::KOLODION_HUMAN.id(), false);
                } else if choice == 1 {
                    Functions::npcsay(player, n, &arr!([s("your loss")])).await;
                }
            }
        })
    }
    pub fn learn_spell_event(&self, player: &Player) {
        let mage_arena: DelayedEvent = player.get_attribute_2(&s("mageArenaEvent"), &null::<DelayedEvent>());
        let mage_arena_event: DelayedEvent = MageArenaDelayedEvent1::new(self, player, &player.get_world(), player, (640 * 3) as i64, &s("Mage Arena Learn Spell Event")).up();
        if !mage_arena.is_null() {
            if mage_arena.should_remove() {
                player.set_attribute(&s("mageArenaEvent"), &mage_arena_event.obj());
                player.get_world().get_server().get_game_event_handler().add(&mage_arena_event);
            }
        } else {
            player.set_attribute(&s("mageArenaEvent"), &mage_arena_event.obj());
            player.get_world().get_server().get_game_event_handler().add(&mage_arena_event);
        }
    }
    pub fn start_kolodion_event(&self, player: &Player) {
        let kol_e: DelayedEvent = player.get_attribute_2(&s("kolodionEvent"), &null::<DelayedEvent>());
        let kolodion_event: DelayedEvent = MageArenaDelayedEvent2::new(self, player, &player.get_world(), player, 640, &s("Mage Arena Kolodion Event")).up();
        if !kol_e.is_null() {
            if kol_e.should_remove() {
                player.set_attribute(&s("kolodionEvent"), &kolodion_event.obj());
                player.get_world().get_server().get_game_event_handler().add(&kolodion_event);
            }
        } else {
            player.set_attribute(&s("kolodionEvent"), &kolodion_event.obj());
            player.get_world().get_server().get_game_event_handler().add(&kolodion_event);
        }
    }
    pub fn spawn_kolodion(&self, player: &Player, id: i32) {
        self.spawn_kolodion_3(player, id, false);
    }
    pub fn spawn_kolodion_3(&self, player: &Player, id: i32, is_continue: bool) {
        player.set_attribute(&s("spawned_kolodion"), &Functions::addnpc_int_int_int_int_player(id, 227, 130, TimeUnit::SECONDS.to_millis(516) as i32, player).obj());
        if !is_continue {
            player.get_cache().set(&s("kolodion_stage"), id);
            player.message(&cat!("kolodion blasts you ", if id == NpcId::KOLODION_HUMAN.id() || id == NpcId::KOLODION_OGRE.id() { s("with his staff") } else { s("again") }));
            player.damage(Functions::random(7, 15));
            ActionSender::send_tele_bubble(player, player.get_x(), player.get_y(), true);
        }
        self.start_kolodion_event(player);
    }
    pub fn is_not_allowed(&self, player: &Player, item: &Item) -> bool {
        let def: ItemDefinition = item.get_def(&player.get_world());
        if def.is_wieldable() {
            if def.get_wield_position() == EquipmentEquipmentSlot::SLOT_NECK.get_index() || def.get_wield_position() == EquipmentEquipmentSlot::SLOT_CAPE.get_index() {
                return false;
            }
            if Functions::in_array(item.get_catalog_id(), &self.f().staves.get()) {
                return false;
            }
            if def.get_wield_position() == EquipmentEquipmentSlot::SLOT_MAINHAND.get_index() || def.get_wield_position() == EquipmentEquipmentSlot::SLOT_OFFHAND.get_index() {
                return true;
            }
            if (def.get_magic_bonus() > 0 && def.get_magic_bonus() <= 10 || def.get_prayer_bonus() > 0 && def.get_prayer_bonus() <= 10) && def.get_melee_bonus() <= 5 {
                return false;
            }
            if def.get_armour_bonus() <= 2 && def.get_weapon_power_bonus() == 0 && def.get_weapon_aim_bonus() == 0 || item.get_catalog_id() == ItemId::ICE_GLOVES.id() {
                return false;
            }
            return true;
        } else {
        }
        return false;
    }
    pub fn cant_go_message<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::mes(&arr!([s("You cannot enter the arena...")]));
            Functions::delay_1(3).await;
            Functions::mes(&arr!([s("...while carrying weapons or armour")]));
            Functions::delay_1(3).await;
        })
    }
    pub fn cant_go(&self, player: &Player) -> bool {
        {
            for item in player.get_carried_items().get_inventory().get_items().each() {
                if self.is_not_allowed(player, &item) {
                    return true;
                }
            }
            return false;
        }
        unreachable!()
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::KOLODION.id();
    }
    pub fn block_kill_npc(&self, player: &Player, n: &Npc) -> bool {
        return Functions::in_array_object_objects(&n.get_id().obj(), &arr!([NpcId::KOLODION_HUMAN.id().obj(), NpcId::KOLODION_OGRE.id().obj(), NpcId::KOLODION_SPIDER.id().obj(), NpcId::KOLODION_SOULESS.id().obj(), NpcId::KOLODION_DEMON.id().obj()]));
    }
    pub fn on_kill_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if Functions::in_array_object_objects(&n.get_id().obj(), &arr!([NpcId::KOLODION_HUMAN.id().obj(), NpcId::KOLODION_OGRE.id().obj(), NpcId::KOLODION_SPIDER.id().obj(), NpcId::KOLODION_SOULESS.id().obj(), NpcId::KOLODION_DEMON.id().obj()])) {
                n.remove();
                if n.get_id() == NpcId::KOLODION_HUMAN.id() {
                    Functions::mes(&arr!([s("kolodion slumps to the floor..")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("..his body begins to grow and he changes form")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("He becomes an intimidating ogre")]));
                    Functions::delay_1(3).await;
                    self.spawn_kolodion(player, NpcId::KOLODION_OGRE.id());
                } else if n.get_id() == NpcId::KOLODION_OGRE.id() {
                    Functions::mes(&arr!([s("kolodion slumps to the floor once more..")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("..but again his body begins to grow and he changes form")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("He becomes an enormous spider")]));
                    Functions::delay_1(3).await;
                    self.spawn_kolodion(player, NpcId::KOLODION_SPIDER.id());
                } else if n.get_id() == NpcId::KOLODION_SPIDER.id() {
                    Functions::mes(&arr!([s("kolodion again slumps to the floor..")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("..but again his body begins to grow as he changes form")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("He becomes an ethereal being")]));
                    Functions::delay_1(3).await;
                    self.spawn_kolodion(player, NpcId::KOLODION_SOULESS.id());
                } else if n.get_id() == NpcId::KOLODION_SOULESS.id() {
                    Functions::mes(&arr!([s("kolodion again slumps to the floor..motionless")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("..but again his body begins to grow as he changes form")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("...larger this time")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("He becomes a vicious demon")]));
                    Functions::delay_1(3).await;
                    self.spawn_kolodion(player, NpcId::KOLODION_DEMON.id());
                } else if n.get_id() == NpcId::KOLODION_DEMON.id() {
                    Functions::mes(&arr!([s("kolodion again slumps to the floor..motionless")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("..he slowly rises to his feet in his true form")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("@yel@Kolodion: \"well done young adventurer\"")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("@yel@Kolodion: \"you truly are a worthy battle mage\"")]));
                    Functions::delay_1(3).await;
                    player.message(&s("kolodion teleports you to his cave"));
                    player.teleport(446, 3370);
                    let kolodion: Npc = Functions::ifnearvisnpc(player, NpcId::KOLODION.id(), 8);
                    if kolodion.is_null() {
                        player.message(&s("kolodion is currently busy"));
                    } else {
                        Functions::say_3(player, &kolodion, &arr!([s("what now kolodion? how can i learn some of those spells?")])).await;
                        Functions::npcsay(player, &kolodion, &arr!([s("these spells are gifts from the gods"), s("first you must choose which god..."), s("...you will represent in the mage arena")])).await;
                        Functions::say_3(player, &kolodion, &arr!([s("cool")])).await;
                        Functions::npcsay(player, &kolodion, &arr!([s("step into the magic pool, it will carry you to the chamber")])).await;
                        Functions::say_3(player, &kolodion, &arr!([s("the chamber?")])).await;
                        Functions::npcsay(player, &kolodion, &arr!([s("there you must decide your loyalty")])).await;
                        Functions::say_3(player, &kolodion, &arr!([s("ok kolodion , thanks for the battle")])).await;
                        Functions::npcsay(player, &kolodion, &arr!([s("remember young mage, you must use the spells..."), s("...many times in the arena before you can use them outside")])).await;
                        Functions::say_3(player, &kolodion, &arr!([s("no problem")])).await;
                    }
                    player.get_cache().set(&s("mage_arena"), 2);
                    player.get_cache().remove(&s("kolodion_stage"));
                }
            }
        })
    }
    pub fn on_spell_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if Functions::in_array_object_objects(&n.get_id().obj(), &arr!([NpcId::KOLODION_HUMAN.id().obj(), NpcId::KOLODION_OGRE.id().obj(), NpcId::KOLODION_SPIDER.id().obj(), NpcId::KOLODION_SOULESS.id().obj(), NpcId::KOLODION_DEMON.id().obj()])) {
                if !n.get_attribute_2(&s("spawnedFor"), &null::<Object>()).obj().equals(&player.obj()) {
                    player.message(&s("that mage is busy."));
                }
            } else if Functions::in_array_object_objects(&n.get_id().obj(), &arr!([NpcId::BATTLE_MAGE_GUTHIX.id().obj(), NpcId::BATTLE_MAGE_ZAMORAK.id().obj(), NpcId::BATTLE_MAGE_SARADOMIN.id().obj()])) && (!player.get_cache().has_key(&s("mage_arena")) || player.get_cache().get_int(&s("mage_arena")) < 2) {
                player.message(&s("you are not yet ready to fight the battle mages"));
            }
        })
    }
    pub fn block_spell_npc(&self, player: &Player, n: &Npc) -> bool {
        if Functions::in_array_object_objects(&n.get_id().obj(), &arr!([NpcId::KOLODION_HUMAN.id().obj(), NpcId::KOLODION_OGRE.id().obj(), NpcId::KOLODION_SPIDER.id().obj(), NpcId::KOLODION_SOULESS.id().obj(), NpcId::KOLODION_DEMON.id().obj()])) {
            if !n.get_attribute_2(&s("spawnedFor"), &null::<Object>()).obj().equals(&player.obj()) {
                return true;
            }
        } else if Functions::in_array_object_objects(&n.get_id().obj(), &arr!([NpcId::BATTLE_MAGE_GUTHIX.id().obj(), NpcId::BATTLE_MAGE_ZAMORAK.id().obj(), NpcId::BATTLE_MAGE_SARADOMIN.id().obj()])) && (!player.get_cache().has_key(&s("mage_arena")) || player.get_cache().get_int(&s("mage_arena")) < 2) {
            return true;
        }
        return false;
    }
    pub fn god_spell_object(&self, affected_mob: &Mob, spell_enum: Spells) {
        match spell_enum.checked() {
            Spells::CLAWS_OF_GUTHIX => {
                let guthix: GameObject = GameObject::new_5(&affected_mob.get_world(), &affected_mob.get_location(), 1142, 0, 0);
                affected_mob.get_world().register_game_object(&guthix);
                affected_mob.get_world().get_server().get_game_event_handler().add(&ObjectRemover::new(&affected_mob.get_world(), &guthix, 2));
            }
            Spells::SARADOMIN_STRIKE => {
                let sara: GameObject = GameObject::new_5(&affected_mob.get_world(), &affected_mob.get_location(), 1031, 0, 0);
                affected_mob.get_world().register_game_object(&sara);
                affected_mob.get_world().get_server().get_game_event_handler().add(&ObjectRemover::new(&affected_mob.get_world(), &sara, 2));
            }
            Spells::FLAMES_OF_ZAMORAK => {
                let zammy: GameObject = GameObject::new_5(&affected_mob.get_world(), &affected_mob.get_location(), 1036, 0, 0);
                affected_mob.get_world().register_game_object(&zammy);
                affected_mob.get_world().get_server().get_game_event_handler().add(&ObjectRemover::new(&affected_mob.get_world(), &zammy, 2));
            }
            Spells::CHARGE => {
                let charge: GameObject = GameObject::new_5(&affected_mob.get_world(), &affected_mob.get_location(), 1147, 0, 0);
                affected_mob.get_world().register_game_object(&charge);
                affected_mob.get_world().get_server().get_game_event_handler().add(&ObjectRemover::new(&affected_mob.get_world(), &charge, 2));
            }
            _ => {}
        }
    }
    pub fn block_op_loc(&self, player: &Player, obj: &GameObject, command: &Str) -> bool {
        return obj.get_id() == 1019 || obj.get_id() == 1020 || obj.get_id() == 1027 || obj.get_id() == MageArena::SARADOMIN_STONE || obj.get_id() == MageArena::GUTHIX_STONE || obj.get_id() == MageArena::ZAMORAK_STONE;
    }
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            let mut first_time_enchant: bool = false;
            if obj.get_id() == 1019 || obj.get_id() == 1020 {
                player.message(&s("you open the gate ..."));
                player.message(&s("... and walk through"));
                Functions::do_gate(player, obj).await;
                if player.get_cache().has_key(&s("mage_arena")) && player.get_cache().get_int(&s("mage_arena")) == 4 {
                    self.learn_spell_event(player);
                }
            } else if obj.get_id() == 1027 {
                if player.get_y() >= 120 {
                    player.message(&s("you pass through the mystical barrier"));
                    Functions::teleport(player, 228, 118);
                    let kolodion: Npc = player.get_attribute_2(&s("spawned_kolodion"), &null::<Npc>());
                    if !kolodion.is_null() {
                        kolodion.remove();
                    }
                } else {
                    if player.get_cache().has_key(&s("mage_arena")) && player.get_cache().get_int(&s("mage_arena")) >= 4 {
                        Functions::mes(&arr!([s("the barrier is checking your person for weapons")]));
                        Functions::delay_1(3).await;
                        if !self.cant_go(player) {
                            Functions::teleport(player, 228, 120);
                        } else {
                            self.cant_go_message(player).await;
                        }
                    } else {
                        player.message(&s("you cannot enter without the permission of kolodion"));
                    }
                }
            } else if obj.get_id() == MageArena::SARADOMIN_STONE {
                if player.get_cache().has_key(&s("mage_arena")) && player.get_cache().get_int(&s("mage_arena")) >= 3 {
                    Functions::mes(&arr!([s("you kneel and chant to saradomin")]));
                    Functions::delay_1(3).await;
                    if !self.already_has_cape(player) {
                        Functions::mes(&arr!([s("you feel a rush of energy charge through your veins")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("...and a cape appears before you")]));
                        Functions::delay_1(3).await;
                        Functions::give(player, ItemId::SARADOMIN_CAPE.id(), 1);
                    } else {
                        Functions::mes(&arr!([s("but there is no response")]));
                        Functions::delay_1(3).await;
                    }
                } else if player.get_cache().has_key(&s("mage_arena")) && player.get_cache().get_int(&s("mage_arena")) == 2 {
                    Functions::mes(&arr!([s("you kneel and begin to chant to saradomin")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("you feel a rush of energy charge through your veins")]));
                    Functions::delay_1(3).await;
                    ActionSender::send_tele_bubble(player, player.get_x(), player.get_y(), true);
                    Functions::give(player, ItemId::SARADOMIN_CAPE.id(), 1);
                    player.get_cache().set(&s("mage_arena"), 3);
                    first_time_enchant = true;
                }
            } else if obj.get_id() == MageArena::GUTHIX_STONE {
                if player.get_cache().has_key(&s("mage_arena")) && player.get_cache().get_int(&s("mage_arena")) >= 3 {
                    Functions::mes(&arr!([s("you kneel and chant to guthix")]));
                    Functions::delay_1(3).await;
                    if !self.already_has_cape(player) {
                        Functions::mes(&arr!([s("you feel a rush of energy charge through your veins")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("...and a cape appears before you")]));
                        Functions::delay_1(3).await;
                        Functions::give(player, ItemId::GUTHIX_CAPE.id(), 1);
                    } else {
                        Functions::mes(&arr!([s("but there is no response")]));
                        Functions::delay_1(3).await;
                    }
                } else if player.get_cache().has_key(&s("mage_arena")) && player.get_cache().get_int(&s("mage_arena")) == 2 {
                    Functions::mes(&arr!([s("you kneel and begin to chant to guthix")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("you feel a rush of energy charge through your veins")]));
                    Functions::delay_1(3).await;
                    ActionSender::send_tele_bubble(player, player.get_x(), player.get_y(), true);
                    Functions::give(player, ItemId::GUTHIX_CAPE.id(), 1);
                    player.get_cache().set(&s("mage_arena"), 3);
                    first_time_enchant = true;
                }
            } else if obj.get_id() == MageArena::ZAMORAK_STONE {
                if player.get_cache().has_key(&s("mage_arena")) && player.get_cache().get_int(&s("mage_arena")) >= 3 {
                    Functions::mes(&arr!([s("you kneel and chant to zamorak")]));
                    Functions::delay_1(3).await;
                    if !self.already_has_cape(player) {
                        Functions::mes(&arr!([s("you feel a rush of energy charge through your veins")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("...and a cape appears before you")]));
                        Functions::delay_1(3).await;
                        Functions::give(player, ItemId::ZAMORAK_CAPE.id(), 1);
                    } else {
                        Functions::mes(&arr!([s("but there is no response")]));
                        Functions::delay_1(3).await;
                    }
                } else if player.get_cache().has_key(&s("mage_arena")) && player.get_cache().get_int(&s("mage_arena")) == 2 {
                    Functions::mes(&arr!([s("you kneel and begin to chant to zamorak")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("you feel a rush of energy charge through your veins")]));
                    Functions::delay_1(3).await;
                    ActionSender::send_tele_bubble(player, player.get_x(), player.get_y(), true);
                    Functions::give(player, ItemId::ZAMORAK_CAPE.id(), 1);
                    player.get_cache().set(&s("mage_arena"), 3);
                    first_time_enchant = true;
                }
            }
            if first_time_enchant {
                player.send_mini_game_complete(self.get_mini_game_id(), &Optional::<Str>::empty());
            }
        })
    }
    pub fn already_has_cape(&self, player: &Player) -> bool {
        let is_carrying_cape: bool = player.get_carried_items().has_catalog_id_2(ItemId::ZAMORAK_CAPE.id(), &Optional::<Option<bool>>::empty()) || player.get_carried_items().has_catalog_id_2(ItemId::SARADOMIN_CAPE.id(), &Optional::<Option<bool>>::empty()) || player.get_carried_items().has_catalog_id_2(ItemId::GUTHIX_CAPE.id(), &Optional::<Option<bool>>::empty());
        let has_banked_cape: bool = player.get_bank().has_item_id(ItemId::ZAMORAK_CAPE.id()) || player.get_bank().has_item_id(ItemId::SARADOMIN_CAPE.id()) || player.get_bank().has_item_id(ItemId::GUTHIX_CAPE.id());
        return is_carrying_cape || has_banked_cape;
    }
    pub fn on_attack_npc<'a>(&'a self, player: &'a Player, affectedmob: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if Functions::in_array_object_objects(&affectedmob.get_id().obj(), &arr!([NpcId::KOLODION_HUMAN.id().obj(), NpcId::KOLODION_OGRE.id().obj(), NpcId::KOLODION_SPIDER.id().obj(), NpcId::KOLODION_SOULESS.id().obj(), NpcId::KOLODION_DEMON.id().obj()])) {
                if !affectedmob.get_attribute_2(&s("spawnedFor"), &null::<Object>()).obj().equals(&player.obj()) {
                    player.message(&s("that mage is busy."));
                }
            } else if Functions::in_array_object_objects(&affectedmob.get_id().obj(), &arr!([NpcId::BATTLE_MAGE_GUTHIX.id().obj(), NpcId::BATTLE_MAGE_ZAMORAK.id().obj(), NpcId::BATTLE_MAGE_SARADOMIN.id().obj()])) {
                if !player.get_cache().has_key(&s("mage_arena")) || player.get_cache().get_int(&s("mage_arena")) <= 2 {
                    player.message(&s("you are not yet ready to fight the battle mages"));
                } else {
                }
            }
        })
    }
    pub fn block_attack_npc(&self, player: &Player, n: &Npc) -> bool {
        if Functions::in_array_object_objects(&n.get_id().obj(), &arr!([NpcId::KOLODION_HUMAN.id().obj(), NpcId::KOLODION_OGRE.id().obj(), NpcId::KOLODION_SPIDER.id().obj(), NpcId::KOLODION_SOULESS.id().obj(), NpcId::KOLODION_DEMON.id().obj()])) {
            if !n.get_attribute_2(&s("spawnedFor"), &null::<Object>()).obj().equals(&player.obj()) {
                return true;
            }
        } else if Functions::in_array_object_objects(&n.get_id().obj(), &arr!([NpcId::BATTLE_MAGE_GUTHIX.id().obj(), NpcId::BATTLE_MAGE_ZAMORAK.id().obj(), NpcId::BATTLE_MAGE_SARADOMIN.id().obj()])) && (!player.get_cache().has_key(&s("mage_arena")) || player.get_cache().get_int(&s("mage_arena")) <= 2) {
            return true;
        }
        return false;
    }
    pub fn on_player_death<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            if !player.get_attribute_2(&s("spawned_kolodion"), &null::<Object>()).is_null() {
                player.set_attribute(&s("spawned_kolodion"), &null());
            }
        })
    }
    pub fn block_player_death(&self, player: &Player) -> bool {
        return false;
    }
    pub fn block_take_obj(&self, player: &Player, i: &GroundItem) -> bool {
        return i.get_id() == ItemId::ZAMORAK_CAPE.id() || i.get_id() == ItemId::SARADOMIN_CAPE.id() || i.get_id() == ItemId::GUTHIX_CAPE.id();
    }
    pub fn on_take_obj<'a>(&'a self, player: &'a Player, i: &'a GroundItem) -> Later<'a, ()> {
        Box::pin(async move {
            if i.get_id() == ItemId::ZAMORAK_CAPE.id() || i.get_id() == ItemId::SARADOMIN_CAPE.id() || i.get_id() == ItemId::GUTHIX_CAPE.id() {
                if self.already_has_cape(player) {
                    player.message(&s("you may only possess one sacred cape at a time"));
                } else {
                    let item: Item = Item::new_int_int(i.get_id(), i.get_amount());
                    player.get_world().unregister_item(i);
                    player.play_sound(&s("takeobject"));
                    player.get_carried_items().get_inventory().add(&item);
                }
            }
        })
    }
}

class! {
    pub MageArenaDelayedEvent1(MageArenaDelayedEvent1Fields): DelayedEvent, "com.openrsc.server.plugins.authentic.minigames.mage_arena.MageArena$1" [] {
        outer: MageArena,
        c_player: Player,
    }
    methods {
        GAME_TICK_EVENT_RUN: fn(&Obj) = |this| MageArenaDelayedEvent1::of(this).run();
    }
}

impl MageArenaDelayedEvent1 {
    pub fn new(outer: &MageArena, c_player: &Player, world: &World, owner: &Player, delay_ms: i64, descriptor: &Str) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.f().c_player.set(c_player.clone());
        this.init(world, owner, delay_ms, descriptor);
        this
    }
    pub fn init(&self, world: &World, owner: &Player, delay_ms: i64, descriptor: &Str) {
        DelayedEvent::init(self, world, owner, delay_ms, descriptor);
    }
    pub fn run(&self) {
        let recent_maged: bool = self.get_owner().get_attribute_2(&s("maged_kolodion"), &Some(false)).unwrap();
        if !self.get_owner().is_logged_in() || self.get_owner().is_removed() {
            self.stop();
            return;
        }
        if !self.get_owner().get_location().in_mage_arena() {
            self.stop();
            return;
        }
        if self.get_owner().in_combat() {
            return;
        }
        if !recent_maged {
            return;
        }
        if Functions::random(0, 1) == 1 {
            self.get_owner().set_attribute(&s("maged_kolodion"), &Object::from(false));
            return;
        }
        let send_update: bool = self.get_owner().get_client_limitations().f().supports_skill_update.get();
        if self.get_owner().get_skills().get_level(Skill::ATTACK().get().id().unwrap()) > 0 || self.get_owner().get_skills().get_level(Skill::STRENGTH().get().id().unwrap()) > 0 {
            self.get_owner().get_skills().set_level_3(Skill::ATTACK().get().id().unwrap(), 0, send_update);
            self.get_owner().get_skills().set_level_3(Skill::STRENGTH().get().id().unwrap(), 0, send_update);
            if !send_update {
                self.get_owner().get_skills().send_update_all();
            }
        }
        let guthix: Npc = Functions::ifnearvisnpc(&self.f().c_player.get(), NpcId::BATTLE_MAGE_GUTHIX.id(), 2);
        let zamorak: Npc = Functions::ifnearvisnpc(&self.f().c_player.get(), NpcId::BATTLE_MAGE_ZAMORAK.id(), 2);
        let saradomin: Npc = Functions::ifnearvisnpc(&self.f().c_player.get(), NpcId::BATTLE_MAGE_SARADOMIN.id(), 2);
        let random_message: Array<Str> = arr!([s("@yel@zamorak mage: feel the wrath of zamarok"), s("@yel@Saradomin mage: feel the wrath of Saradomin"), s("@yel@guthix mage: feel the wrath of guthix")]);
        self.get_owner().set_attribute(&s("maged_kolodion"), &Object::from(false));
        if !guthix.is_null() && guthix.within_range_entity_int(&self.get_owner(), 1) {
            self.f().outer.get().god_spell_object(&self.get_owner(), Spells::CLAWS_OF_GUTHIX);
            self.f().c_player.get().message(&random_message.at(2));
            if Functions::get_current_level(&self.get_owner(), Skill::HITS().get().id().unwrap()) < 20 {
                self.get_owner().damage(2);
            } else {
                self.get_owner().damage(f64::ceil((Functions::get_current_level(&self.get_owner(), Skill::HITS().get().id().unwrap()) as f64) * 0.08) as i32);
            }
        } else if !zamorak.is_null() && zamorak.within_range_entity_int(&self.get_owner(), 1) {
            self.f().outer.get().god_spell_object(&self.get_owner(), Spells::FLAMES_OF_ZAMORAK);
            self.f().c_player.get().message(&random_message.at(0));
            if Functions::get_current_level(&self.get_owner(), Skill::HITS().get().id().unwrap()) < 20 {
                self.get_owner().damage(2);
            } else {
                self.get_owner().damage(f64::ceil((Functions::get_current_level(&self.get_owner(), Skill::HITS().get().id().unwrap()) as f64) * 0.08) as i32);
            }
        } else if !saradomin.is_null() && saradomin.within_range_entity_int(&self.get_owner(), 1) {
            self.f().outer.get().god_spell_object(&self.get_owner(), Spells::SARADOMIN_STRIKE);
            self.f().c_player.get().message(&random_message.at(1));
            if Functions::get_current_level(&self.get_owner(), Skill::HITS().get().id().unwrap()) < 20 {
                self.get_owner().damage(2);
            } else {
                self.get_owner().damage(f64::ceil((Functions::get_current_level(&self.get_owner(), Skill::HITS().get().id().unwrap()) as f64) * 0.08) as i32);
            }
        }
    }
}

class! {
    pub MageArenaDelayedEvent2(MageArenaDelayedEvent2Fields): DelayedEvent, "com.openrsc.server.plugins.authentic.minigames.mage_arena.MageArena$2" [] {
        outer: MageArena,
        c_player: Player,
    }
    methods {
        GAME_TICK_EVENT_RUN: fn(&Obj) = |this| MageArenaDelayedEvent2::of(this).run();
    }
}

impl MageArenaDelayedEvent2 {
    pub fn new(outer: &MageArena, c_player: &Player, world: &World, owner: &Player, delay_ms: i64, descriptor: &Str) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.f().c_player.set(c_player.clone());
        this.init(world, owner, delay_ms, descriptor);
        this
    }
    pub fn init(&self, world: &World, owner: &Player, delay_ms: i64, descriptor: &Str) {
        DelayedEvent::init(self, world, owner, delay_ms, descriptor);
    }
    pub fn run(&self) {
        let npc: Npc = self.get_owner().get_attribute::<Npc>(&s("spawned_kolodion"));
        let recent_maged: bool = self.get_owner().get_attribute_2(&s("maged_kolodion"), &Some(false)).unwrap();
        if npc.is_null() {
            return;
        }
        if !self.get_owner().is_logged_in() || self.get_owner().is_removed() {
            npc.remove();
            self.stop();
            return;
        }
        if !self.f().c_player.get().get_world().has_npc(&npc) {
            self.stop();
            return;
        }
        if !npc.within_range(&self.get_owner()) {
            npc.remove();
            self.stop();
            return;
        }
        if self.get_owner().in_combat() {
            return;
        }
        if !npc.within_range_entity_int(&self.get_owner(), 8) {
            return;
        }
        if Functions::random(1, 100) != 1 && !recent_maged {
            return;
        }
        if Functions::random(0, 1) == 1 && recent_maged {
            self.get_owner().message(&(if DataConversions::get_random().next_boolean() { s("@yel@kolodion: die you foolish mortal") } else { s("@yel@kolodion: the bigger the better") }));
            self.get_owner().set_attribute(&s("maged_kolodion"), &Object::from(false));
            return;
        }
        let mut transform_stage: i32 = 0;
        match NpcId::get_by_id(Some(npc.get_id())).checked() {
            NpcId::KOLODION | NpcId::KOLODION_OGRE => {
                transform_stage = 0;
            }
            NpcId::KOLODION_SPIDER => {
                transform_stage = 1;
            }
            NpcId::KOLODION_SOULESS => {
                transform_stage = 2;
            }
            NpcId::KOLODION_DEMON => {
                transform_stage = 3;
            }
            _ => {}
        }
        let all_elems: bool = transform_stage >= 2;
        let spell_type: i32 = Functions::random(0, 1 + (if all_elems { 1 } else { 0 }));
        match spell_type {
            0 => {
                self.f().outer.get().god_spell_object(&self.get_owner(), Spells::CLAWS_OF_GUTHIX);
            }
            1 => {
                self.f().outer.get().god_spell_object(&self.get_owner(), Spells::SARADOMIN_STRIKE);
            }
            2 => {
                self.f().outer.get().god_spell_object(&self.get_owner(), Spells::FLAMES_OF_ZAMORAK);
            }
            _ => {}
        }
        let reciprocal_slope: i32 = f64::floor(1.0 / (0.06 - 0.01 / 48.0 * (Functions::get_max_level(&self.get_owner(), Skill::HITS().get().id().unwrap()) as f64))) as i32;
        let shift_per_phase: i32 = Math::round((0.004 * (Functions::get_max_level(&self.get_owner(), Skill::HITS().get().id().unwrap()) as f64) + 0.4) * (reciprocal_slope as f64)) as i32;
        let messages: List<Array<Str>> = {
            let it = List::<Array<Str>>::new();
            it.add(&arr!([s("@yel@kolodion: roooaar"), s("claws grab you from below")]));
            it.add(&arr!([s("@yel@kolodion: aaarrgghhh"), s("@yel@kolodion: feel the power of the elements"), s("you are hit by a lightning bolt")]));
            it.add(&arr!([s("@yel@kolodion: feel the power of the elements mortal"), s("you burst into flames")]));
            it
        };
        if transform_stage == 3 && spell_type == 2 && DataConversions::get_random().next_boolean() {
            messages.set(2, &arr!([s("@yel@kolodion: burn fool ....burn"), s("you burst into flames")]));
        }
        self.get_owner().set_attribute(&s("maged_kolodion"), &Object::from(false));
        for message in messages.get(spell_type).each() {
            self.get_owner().message(&message);
            at_once(Functions::delay_1(2));
        }
        at_once(Functions::delay_1(3));
        self.get_owner().damage((f64::ceil(f64::max((Functions::get_current_level(&self.get_owner(), Skill::HITS().get().id().unwrap()) as f64) + ((transform_stage as f64) - 1.0) * (shift_per_phase as f64), 0.0) / (reciprocal_slope as f64)) as i32) + 1);
    }
}
