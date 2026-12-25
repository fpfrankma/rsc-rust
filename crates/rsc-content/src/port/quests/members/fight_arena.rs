// Translated from com.openrsc.server.plugins.authentic.quests.members.FightArena by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub FightArena(FightArenaFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.FightArena" [QuestInterface, TalkNpcTrigger, OpLocTrigger, UseLocTrigger, KillNpcTrigger] {
    }
    methods {
        QUEST_INTERFACE_GET_QUEST_ID: fn(&Obj) -> i32 = |this| FightArena::of(this).get_quest_id();
        QUEST_INTERFACE_GET_QUEST_NAME: fn(&Obj) -> Str = |this| FightArena::of(this).get_quest_name();
        QUEST_INTERFACE_GET_QUEST_POINTS: fn(&Obj) -> i32 = |this| FightArena::of(this).get_quest_points();
        QUEST_INTERFACE_IS_MEMBERS: fn(&Obj) -> bool = |this| FightArena::of(this).is_members();
        QUEST_INTERFACE_HANDLE_REWARD: for<'b> fn(&'b Obj, &'b Player) -> Later<'b, ()> = |this, player| FightArena::of(this).handle_reward(player);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| FightArena::of(this).block_talk_npc(player, n);
        KILL_NPC_TRIGGER_BLOCK_KILL_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| FightArena::of(this).block_kill_npc(player, n);
        KILL_NPC_TRIGGER_ON_KILL_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| FightArena::of(this).on_kill_npc(player, n);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| FightArena::of(this).on_talk_npc(player, n);
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, player, obj, command| FightArena::of(this).block_op_loc(player, obj, command);
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, player, obj, command| FightArena::of(this).on_op_loc(player, obj, command);
        USE_LOC_TRIGGER_BLOCK_USE_LOC: fn(&Obj, &Player, &GameObject, &Item) -> bool = |this, player, obj, item| FightArena::of(this).block_use_loc(player, obj, item);
        USE_LOC_TRIGGER_ON_USE_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Item) -> Later<'b, ()> = |this, player, obj, item| FightArena::of(this).on_use_loc(player, obj, item);
    }
}

impl FightArena {
    pub const GUARDS_CUPBOARD_OPEN: i32 = 382;
    pub const GUARDS_CUPBOARD_CLOSED: i32 = 381;
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn get_quest_id(&self) -> i32 {
        return ServerConstantsQuests::FIGHT_ARENA;
    }
    pub fn get_quest_name(&self) -> Str {
        return s("Fight Arena (members)");
    }
    pub fn get_quest_points(&self) -> i32 {
        return Quest::FIGHT_ARENA().get().reward().get_quest_points();
    }
    pub fn is_members(&self) -> bool {
        return true;
    }
    pub fn handle_reward<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::mes(&arr!([s("you have completed the fight arena quest")]));
            Functions::delay_1(3).await;
            Functions::mes(&arr!([s("Lady Servil gives you 1000 gold coins")]));
            Functions::delay_1(3).await;
            Functions::mes(&arr!([s("you gain two quest points")]));
            Functions::delay_1(3).await;
            Functions::give(player, ItemId::COINS.id(), 1000);
            let reward: QuestReward = Quest::FIGHT_ARENA().get().reward();
            Functions::inc_qp(player, Some(reward.get_quest_points()), true);
            for xp_reward in reward.get_xp_rewards().each() {
                Functions::inc_stat(player, xp_reward.get_skill().id(), Some(xp_reward.get_base_xp()), Some(xp_reward.get_var_xp()));
            }
            player.get_cache().remove(&s("freed_servil"));
            player.get_cache().remove(&s("killed_ogre"));
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return DataConversions::in_array(&arr!([NpcId::LADY_SERVIL.id(), NpcId::LOCAL.id(), NpcId::GUARD_KHAZARD_BRIBABLE.id(), NpcId::GUARD_KHAZARD_BYPRISONER.id(), NpcId::GUARD_KHAZARD_MACE.id(), NpcId::JEREMY_SERVIL.id(), NpcId::HENGRAD.id(), NpcId::GENERAL_KHAZARD.id()]), n.get_id());
    }
    pub fn block_kill_npc(&self, player: &Player, n: &Npc) -> bool {
        return DataConversions::in_array(&arr!([NpcId::KHAZARD_SCORPION.id(), NpcId::KHAZARD_OGRE.id(), NpcId::BOUNCER.id(), NpcId::GENERAL_KHAZARD.id()]), n.get_id());
    }
    pub fn on_kill_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::KHAZARD_OGRE.id() {
                if !player.get_cache().has_key(&s("killed_ogre")) {
                    player.get_cache().store(&s("killed_ogre"), Some(true));
                }
                player.message(&s("You kill the ogre"));
                Functions::mes(&arr!([s("Jeremy's father survives")]));
                Functions::delay_1(3).await;
                let justin: Npc = Functions::ifnearvisnpc(player, NpcId::JUSTIN_SERVIL.id(), 15);
                if !justin.is_null() {
                    Functions::npcsay(player, &justin, &arr!([s("You saved my life and my son's"), s("I am eternally in your debt brave traveller")])).await;
                }
                Functions::addnpc_world_int_int_int_int(&player.get_world(), NpcId::GENERAL_KHAZARD.id(), 613, 708, 30000);
                Functions::delay_1(2).await;
                let general: Npc = Functions::ifnearvisnpc(player, NpcId::GENERAL_KHAZARD.id(), 8);
                if !general.is_null() {
                    Functions::npcsay(player, &general, &arr!([s("Haha, well done, well done that was rather entertaining"), s("I'm the great General Khazard"), s("And the two men you just saved are my property")])).await;
                    Functions::say_3(player, &general, &arr!([s("They belong to no one")])).await;
                    Functions::npcsay(player, &general, &arr!([s("I suppose we could find some arrangement"), s("for their freedom... hmmmm")])).await;
                    Functions::say_3(player, &general, &arr!([s("What do you mean?")])).await;
                    Functions::npcsay(player, &general, &arr!([s("I'll let them go but you must stay and fight for me"), s("You'll make me double the gold if you manage to last a few fights"), s("Guards! take him away!")])).await;
                    player.message(&s("Khazard's men have locked you in a cell"));
                    player.teleport_3(609, 715, false);
                    general.remove();
                }
            } else if n.get_id() == NpcId::KHAZARD_SCORPION.id() {
                player.message(&s("You defeat the scorpion"));
                Functions::addnpc_world_int_int_int_int(&player.get_world(), NpcId::GENERAL_KHAZARD.id(), 613, 708, 30000);
                Functions::delay_1(2).await;
                let general_again: Npc = Functions::ifnearvisnpc(player, NpcId::GENERAL_KHAZARD.id(), 15);
                if !general_again.is_null() {
                    Functions::npcsay(player, &general_again, &arr!([s("Not bad, not bad at all"), s("I think you need a tougher challenge"), s("Time for my puppy"), s("Guards, guards bring on bouncer")])).await;
                    general_again.remove();
                }
                Functions::mes(&arr!([s("From above you hear a voice...")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("Ladies and gentlemen!")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("Todays second round")]));
                Functions::delay_1(3).await;
                Functions::addnpc_world_int_int_int_int(&player.get_world(), NpcId::BOUNCER.id(), 612, 708, TimeUnit::SECONDS.to_millis(1000) as i32);
                player.message(&s("between the Outsider and bouncer"));
                let bouncer: Npc = player.get_world().get_npc_by_id(NpcId::BOUNCER.id());
                if !bouncer.is_null() {
                    bouncer.set_chasing(player);
                }
            } else if n.get_id() == NpcId::BOUNCER.id() {
                if player.get_quest_stage(self.get_quest_id()) != 2 {
                    return;
                }
                player.message(&s("You defeat bouncer"));
                Functions::addnpc_world_int_int_int_int(&player.get_world(), NpcId::GENERAL_KHAZARD.id(), 613, 708, TimeUnit::SECONDS.to_millis(1000) as i32);
                Functions::delay_1(2).await;
                let general_again: Npc = Functions::ifnearvisnpc(player, NpcId::GENERAL_KHAZARD.id(), 15);
                if !general_again.is_null() {
                    Functions::npcsay(player, &general_again, &arr!([s("nooooo! bouncer, how dare you?"), s("you've taken the life of my only friend!")])).await;
                    player.message(&s("Khazard looks very angry"));
                    Functions::npcsay(player, &general_again, &arr!([s("now you'll suffer traveller, prepare to meet your maker")])).await;
                    Functions::mes(&arr!([s("No, he doesn't look happy at all")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("You might want to run for it")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("Go back to lady servil to claim your reward")]));
                    Functions::delay_1(3).await;
                    general_again.set_chasing(player);
                }
                player.update_quest_stage(self.get_quest_id(), 3);
            } else if n.get_id() == NpcId::GENERAL_KHAZARD.id() {
                player.message(&s("You kill general khazard"));
                player.message(&s("but he shall return"));
            }
        })
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::HENGRAD.id() {
                if player.get_quest_stage(self.get_quest_id()) == 2 && player.get_cache().has_key(&s("killed_ogre")) {
                    Functions::say_3(player, n, &arr!([s("Are you ok stranger?")])).await;
                    Functions::npcsay(player, n, &arr!([s("I'm fine thanks, my name's Hengrad"), s("So khazard got his hands on you too?")])).await;
                    Functions::say_3(player, n, &arr!([s("I'm afraid so")])).await;
                    Functions::npcsay(player, n, &arr!([s("If you're lucky you may last as long as me")])).await;
                    Functions::say_3(player, n, &arr!([s("How long have you been here?")])).await;
                    Functions::npcsay(player, n, &arr!([s("I've been in khazard's prisons ever since i can remember"), s("I was a child when his men kidnapped me"), s("My whole life has been spent killing and fighting"), s("All in the hope that one day I'll escape")])).await;
                    Functions::say_3(player, n, &arr!([s("Don't give up")])).await;
                    Functions::npcsay(player, n, &arr!([s("Thanks friend..wait..sshh,the guard is coming"), s("He'll be taking one of us to the arena")])).await;
                    Functions::mes(&arr!([s("A guard approaches the cell")]));
                    Functions::delay_1(3).await;
                    Functions::npcsay(player, n, &arr!([s("Looks like it's you,good luck friend")])).await;
                    Functions::mes(&arr!([s("The guard leads you to the arena")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("For your battle")]));
                    Functions::delay_1(3).await;
                    player.teleport_3(609, 705, false);
                    Functions::mes(&arr!([s("From above you hear a voice...")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("Ladies and gentlemen!")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("Todays first fight between the outsider")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("And everyone's favorite scorpion has begun")]));
                    Functions::delay_1(3).await;
                    Functions::addnpc_world_int_int_int_int(&player.get_world(), NpcId::KHAZARD_SCORPION.id(), 609, 707, TimeUnit::SECONDS.to_millis(1000) as i32);
                    let scorp: Npc = player.get_world().get_npc_by_id(NpcId::KHAZARD_SCORPION.id());
                    if !scorp.is_null() {
                        scorp.set_chasing(player);
                    }
                }
            } else if n.get_id() == NpcId::JEREMY_SERVIL.id() {
                if player.get_quest_stage(self.get_quest_id()) >= 3 || player.get_quest_stage(self.get_quest_id()) == -1 {
                    player.message(&s("You need to kill the creatures in the arena"));
                    return;
                }
                if player.get_quest_stage(self.get_quest_id()) == 2 && player.get_cache().has_key(&s("freed_servil")) {
                    Functions::say_3(player, n, &arr!([s("Jeremy where's your father?")])).await;
                    Functions::npcsay(player, n, &arr!([s("Quick, help him! that beast will kill him"), s("He can't fight! he's too old!")])).await;
                    Functions::mes(&arr!([s("You see Jeremy's father Justin")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("Trying to escape an ogre")]));
                    Functions::delay_1(3).await;
                    Functions::npcsay(player, n, &arr!([s("Please help him!")])).await;
                    Functions::addnpc_world_int_int_int_int(&player.get_world(), NpcId::KHAZARD_OGRE.id(), 611, 706, TimeUnit::SECONDS.to_millis(1000) as i32);
                    let ogre: Npc = player.get_world().get_npc_by_id(NpcId::KHAZARD_OGRE.id());
                    if !ogre.is_null() {
                        ogre.set_chasing(player);
                    }
                }
            } else if n.get_id() == NpcId::GUARD_KHAZARD.id() {
                if player.get_quest_stage(self.get_quest_id()) == 3 || player.get_quest_stage(self.get_quest_id()) == -1 {
                    Functions::say_3(player, n, &arr!([s("hello")])).await;
                    Functions::npcsay(player, n, &arr!([s("You're the outsider who killed bouncer!"), s("on-guard fiend!")])).await;
                    n.set_chasing(player);
                    return;
                }
                if player.get_carried_items().get_equipment().has_equipped(ItemId::KHAZARD_HELMET.id()) && player.get_carried_items().get_equipment().has_equipped(ItemId::KHAZARD_CHAINMAIL.id()) {
                    Functions::say_3(player, n, &arr!([s("hello")])).await;
                    Functions::npcsay(player, n, &arr!([s("damn thieves, that was good armour"), s("did you see anyone around here?")])).await;
                    Functions::say_3(player, n, &arr!([s("me? no, no one")])).await;
                    Functions::npcsay(player, n, &arr!([s("hmmmmm")])).await;
                } else {
                    Functions::say_3(player, n, &arr!([s("Hello")])).await;
                    Functions::npcsay(player, n, &arr!([s("Who goes there?")])).await;
                    Functions::say_3(player, n, &arr!([s("..er .. i'm..")])).await;
                    Functions::npcsay(player, n, &arr!([s("I don't know you"), s("Get out of my house strange")])).await;
                    player.message(&s("He doesn't seem too friendly"));
                }
            } else if n.get_id() == NpcId::GUARD_KHAZARD_MACE.id() {
                if player.get_quest_stage(self.get_quest_id()) == 3 || player.get_quest_stage(self.get_quest_id()) == -1 {
                    Functions::say_3(player, n, &arr!([s("hello")])).await;
                    Functions::npcsay(player, n, &arr!([s("you're the outsider who killed bouncer"), s("die traitor!")])).await;
                    n.set_chasing(player);
                    return;
                }
                Functions::say_3(player, n, &arr!([s("hello")])).await;
                if player.get_carried_items().get_equipment().has_equipped(ItemId::KHAZARD_HELMET.id()) && player.get_carried_items().get_equipment().has_equipped(ItemId::KHAZARD_CHAINMAIL.id()) {
                    Functions::npcsay(player, n, &arr!([s("can i help you stranger?"), s("oh.. you're a guard as well"), s("that's ok then"), s("we don't like outsiders around here")])).await;
                } else {
                    Functions::npcsay(player, n, &arr!([s("i don't know you stranger"), s("get of our land")])).await;
                    n.set_chasing(player);
                }
            } else if n.get_id() == NpcId::GUARD_KHAZARD_BYPRISONER.id() {
                if player.get_quest_stage(self.get_quest_id()) >= 2 || player.get_quest_stage(self.get_quest_id()) == -1 {
                    if player.get_carried_items().get_equipment().has_equipped(ItemId::KHAZARD_HELMET.id()) && player.get_carried_items().get_equipment().has_equipped(ItemId::KHAZARD_CHAINMAIL.id()) {
                        if DataConversions::get_random().next_boolean() {
                            Functions::say_3(player, n, &arr!([s("hello again")])).await;
                            Functions::npcsay(player, n, &arr!([s("i hope you're keeping busy?")])).await;
                            Functions::say_3(player, n, &arr!([s("of course")])).await;
                        } else {
                            Functions::say_3(player, n, &arr!([s("hello")])).await;
                            Functions::npcsay(player, n, &arr!([s("hello, hope you're keeping busy?")])).await;
                            Functions::say_3(player, n, &arr!([s("of course")])).await;
                        }
                        if player.get_quest_stage(self.get_quest_id()) != 2 {
                            Functions::npcsay(player, n, &arr!([s("General Khazard doesn't tolerate the lazy"), s("if you're not keeping busy"), s("i'll practice my combat skills on your hide")])).await;
                        }
                    } else {
                        Functions::npcsay(player, n, &arr!([s("this area is restricted, leave now"), s("OUT and don't come back!")])).await;
                        Functions::mes(&arr!([s("the guard has thrown you out")]));
                        Functions::delay_1(3).await;
                        player.teleport_3(602, 717, false);
                    }
                    return;
                }
                Functions::say_3(player, n, &arr!([s("long live General Khazard")])).await;
                Functions::npcsay(player, n, &arr!([s("erm.. yes.. soldier"), s("i take it you're new")])).await;
                Functions::say_3(player, n, &arr!([s("you could say that")])).await;
                Functions::npcsay(player, n, &arr!([s("Khazard died two hundred years ago"), s("however his dark spirit remains"), s("in the form of the undead maniac...General Khazard"), s("remember he is your master, always watching"), s("you got that, newbie?")])).await;
                Functions::say_3(player, n, &arr!([s("undead, maniac, master, got it - loud and clear")])).await;
            } else if n.get_id() == NpcId::GUARD_KHAZARD_BRIBABLE.id() {
                if player.get_quest_stage(self.get_quest_id()) == 3 || player.get_quest_stage(self.get_quest_id()) == -1 {
                    if player.get_carried_items().get_equipment().has_equipped(ItemId::KHAZARD_HELMET.id()) && player.get_carried_items().get_equipment().has_equipped(ItemId::KHAZARD_CHAINMAIL.id()) {
                        Functions::say_3(player, n, &arr!([s("hello")])).await;
                        Functions::npcsay(player, n, &arr!([s("less chat and more work"), s("i can't stand lazy guards")])).await;
                    } else {
                        Functions::npcsay(player, n, &arr!([s("this area is restricted, leave now"), s("OUT and don't come back!")])).await;
                        Functions::mes(&arr!([s("the guard has thrown you out")]));
                        Functions::delay_1(3).await;
                        player.teleport_3(621, 698, false);
                    }
                    return;
                }
                if player.get_cache().has_key(&s("guard_sleeping")) || player.get_cache().has_key(&s("freed_servil")) {
                    if player.get_carried_items().has_catalog_id_2(ItemId::KHAZARD_CELL_KEYS.id(), &Optional::of(&Some(false))) {
                        Functions::npcsay(player, n, &arr!([s("please, let me rest")])).await;
                    } else {
                        Functions::say_3(player, n, &arr!([s("i've lost the keys")])).await;
                        Functions::npcsay(player, n, &arr!([s("what?! you're foolish.."), s("hiccup.. and i'm drunk"), s("here, i've got another set")])).await;
                        Functions::give(player, ItemId::KHAZARD_CELL_KEYS.id(), 1);
                    }
                    return;
                }
                if player.get_quest_stage(self.get_quest_id()) == 2 {
                    Functions::say_3(player, n, &arr!([s("hello again")])).await;
                    Functions::npcsay(player, n, &arr!([s("bored, bored, bored"), s("you would think the slaves would be more entertaining"), s("selfish.. the lot of 'em")])).await;
                    if player.get_carried_items().has_catalog_id_2(ItemId::KHALI_BREW.id(), &Optional::of(&Some(false))) {
                        Functions::say_3(player, n, &arr!([s("do you still fancy a drink?")])).await;
                        Functions::npcsay(player, n, &arr!([s("I really shouldn't... ok then, just the one"), s("this stuff looks good")])).await;
                        player.get_carried_items().remove(&Item::new(ItemId::KHALI_BREW.id()));
                        Functions::mes(&arr!([s("the guard takes a mouthful of drink")]));
                        Functions::delay_1(3).await;
                        Functions::npcsay(player, n, &arr!([s("blimey this stuff is pretty good"), s("it's not too strong is it?")])).await;
                        Functions::say_3(player, n, &arr!([s("no, not at all, you'll be fine")])).await;
                        Functions::mes(&arr!([s("the guard finishes the bottle")]));
                        Functions::delay_1(3).await;
                        Functions::npcsay(player, n, &arr!([s("that is some gooood stuff"), s("yeah... woooh... yeah")])).await;
                        Functions::mes(&arr!([s("the guard seems quite typsy")]));
                        Functions::delay_1(3).await;
                        Functions::say_3(player, n, &arr!([s("are you alright?")])).await;
                        Functions::npcsay(player, n, &arr!([s("yeesshh, ooohh, 'hiccup'"), s("maybe i should relax for a while....")])).await;
                        Functions::say_3(player, n, &arr!([s("good idea, i'll look after the prisoners")])).await;
                        Functions::npcsay(player, n, &arr!([s("ok then, here, 'hiccup',"), s("take these keys"), s("any trouble you give 'em a good beating")])).await;
                        Functions::say_3(player, n, &arr!([s("no problem, i'll keep them in line")])).await;
                        Functions::npcsay(player, n, &arr!([s("zzzzz zzzzz zzzzz")])).await;
                        Functions::mes(&arr!([s("the guard is asleep")]));
                        Functions::delay_1(3).await;
                        player.get_cache().store(&s("guard_sleeping"), Some(true));
                        Functions::give(player, ItemId::KHAZARD_CELL_KEYS.id(), 1);
                    }
                    return;
                }
                Functions::say_3(player, n, &arr!([s("long live General Khazard")])).await;
                Functions::npcsay(player, n, &arr!([s("erm.. yes.. quite right"), s("have you come to laugh at the fight slaves?"), s("i used to really enjoy it"), s("but after a while they become quite boring"), s("now i just want a decent drink"), s("mind you, too much khali brew and i'll fall asleep")])).await;
            } else if n.get_id() == NpcId::LOCAL.id() {
                if player.get_quest_stage(self.get_quest_id()) == 3 || player.get_quest_stage(self.get_quest_id()) == -1 {
                    if player.get_carried_items().get_equipment().has_equipped(ItemId::KHAZARD_HELMET.id()) && player.get_carried_items().get_equipment().has_equipped(ItemId::KHAZARD_CHAINMAIL.id()) {
                        Functions::say_3(player, n, &arr!([s("hello")])).await;
                        Functions::npcsay(player, n, &arr!([s("please, i haven't done anything")])).await;
                        Functions::say_3(player, n, &arr!([s("what?")])).await;
                        Functions::npcsay(player, n, &arr!([s("i love General Khazard, please believe me")])).await;
                    } else {
                        Functions::say_3(player, n, &arr!([s("hello")])).await;
                        Functions::npcsay(player, n, &arr!([s("hello stranger"), s("Khazard's got some great fights lined up this week"), s("i can't wait")])).await;
                    }
                    return;
                }
                if player.get_quest_stage(self.get_quest_id()) == 2 {
                    Functions::say_3(player, n, &arr!([s("hello")])).await;
                    Functions::npcsay(player, n, &arr!([s("are you enjoying the arena?"), s("i heard the servil family are fighting soon"), s("should be very entertaining")])).await;
                    return;
                }
                if player.get_quest_stage(self.get_quest_id()) == 1 {
                    Functions::say_3(player, n, &arr!([s("hello")])).await;
                    Functions::npcsay(player, n, &arr!([s("hello stranger are you new to these parts?")])).await;
                    Functions::say_3(player, n, &arr!([s("i suppose i am")])).await;
                    Functions::npcsay(player, n, &arr!([s("what's your business?")])).await;
                    Functions::say_3(player, n, &arr!([s("just visiting friends in the cells")])).await;
                    Functions::npcsay(player, n, &arr!([s("visiting, that's funny"), s("only khazard guards are allowed to see prisoners"), s("so unless you know where to get some khazard armour"), s("you won't be visiting anyone")])).await;
                    return;
                }
                Functions::say_3(player, n, &arr!([s("hello")])).await;
                Functions::npcsay(player, n, &arr!([s("hello stranger are you new to these parts?"), s("you look lost"), s("i suppose you're here for the fight arena?"), s("there are some rich folk fighting tomorrow"), s("should be entertaining")])).await;
            } else if n.get_id() == NpcId::LADY_SERVIL.id() {
                match player.get_quest_stage_questinterface(&self.up()) {
                    0 => {
                        Functions::say_3(player, n, &arr!([s("hi there, looks like you're in some trouble")])).await;
                        Functions::npcsay(player, n, &arr!([s("oh, i wish this broken cart was my only problem")])).await;
                        Functions::npcsay(player, n, &arr!([s("sob.. i've got to find my family.. sob")])).await;
                        let first: i32 = Functions::multi_3(player, n, &arr!([s("I hope you can, good luck"), s("can i help you?")])).await;
                        if first == 0 {
                            Functions::npcsay(player, n, &arr!([s(" sob..sob")])).await;
                        } else if first == 1 {
                            Functions::npcsay(player, n, &arr!([s("sob.. would you? please?"), s("i'm Lady Servil, my husband's Sir Servil"), s("we were travelling north with my son"), s("when we were ambushed by general Khazard's men")])).await;
                            Functions::say_3(player, n, &arr!([s("general Khazard? i haven't heard of him")])).await;
                            Functions::npcsay(player, n, &arr!([s("he's been after me ever since i"), s("declined his hand in marriage"), s("now he's kidnapped my husband and son"), s("to fight slaves in his"), s("battle arena, to the south of here"), s("i hate to think what he'll do to them"), s("he's a sick, twisted man")])).await;
                            Functions::say_3(player, n, &arr!([s("I'll try my best to return your family")])).await;
                            Functions::npcsay(player, n, &arr!([s("please do, i'm a wealthy woman"), s("and can reward you handsomely"), s("i'll be waiting for you here")])).await;
                            player.update_quest_stage(self.get_quest_id(), 1);
                        }
                    }
                    1 | 2 => {
                        if !player.get_cache().has_key(&s("freed_servil")) {
                            Functions::say_3(player, n, &arr!([s("hello Lady Servil")])).await;
                            Functions::npcsay(player, n, &arr!([s("Brave traveller, please..bring back my family")])).await;
                        } else {
                            Functions::say_3(player, n, &arr!([s("Lady Servil, i've freed your son"), s("but he has returned to the arena to try and help your husband")])).await;
                            Functions::npcsay(player, n, &arr!([s("oh no, they won't stand a chance"), s("please go back and help")])).await;
                        }
                    }
                    3 => {
                        Functions::say_3(player, n, &arr!([s("Lady Servil")])).await;
                        Functions::npcsay(player, n, &arr!([s("you're alive, i thought Khazard's men took you"), s("My son and husband are safe and recovering at home"), s("without you they would certainly be dead"), s("I am truly grateful for your service"), s("all i can offer in return is material wealth"), s("please take these coins and enjoy")])).await;
                        player.send_quest_complete(ServerConstantsQuests::FIGHT_ARENA).await;
                    }
                    -1 => {
                        Functions::say_3(player, n, &arr!([s("Hello lady Servil")])).await;
                        Functions::npcsay(player, n, &arr!([s("oh hello my dear"), s("my husband and son are resting"), s("while i wait for the cart fixer")])).await;
                        Functions::say_3(player, n, &arr!([s("hope he's not too long")])).await;
                        Functions::npcsay(player, n, &arr!([s("thanks again for everything")])).await;
                    }
                    _ => {}
                }
            } else if n.get_id() == NpcId::GENERAL_KHAZARD.id() {
                match player.get_quest_stage_questinterface(&self.up()) {
                    0 | 1 | 2 => {
                        Functions::say_3(player, n, &arr!([s("hello")])).await;
                        Functions::npcsay(player, n, &arr!([s("who dares enter my home?"), s("you, a feeble traveller")])).await;
                        Functions::say_3(player, n, &arr!([s("..feeble!")])).await;
                        Functions::npcsay(player, n, &arr!([s("i'll enjoy spilling your blood"), s("face your doom!")])).await;
                        n.start_combat(player);
                    }
                    3 | -1 => {
                        Functions::say_3(player, n, &arr!([s("i thought i was rid of you")])).await;
                        Functions::npcsay(player, n, &arr!([s("you might not believe it young one"), s("but you can't kill what's already dead"), s("die, foul smelling creature")])).await;
                        n.start_combat(player);
                    }
                    _ => {}
                }
            }
        })
    }
    pub fn block_op_loc(&self, player: &Player, obj: &GameObject, command: &Str) -> bool {
        return (obj.get_id() == FightArena::GUARDS_CUPBOARD_OPEN || obj.get_id() == FightArena::GUARDS_CUPBOARD_CLOSED) && (obj.get_y() == 683 || obj.get_y() == 1623) || obj.get_id() == 371 && (obj.get_y() == 700 || obj.get_y() == 707) || obj.get_id() == 371 && obj.get_y() == 716;
    }
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if (obj.get_id() == FightArena::GUARDS_CUPBOARD_OPEN || obj.get_id() == FightArena::GUARDS_CUPBOARD_CLOSED) && (obj.get_y() == 683 || obj.get_y() == 1623) {
                if command.equals_ignore_case(&s("open")) {
                    Functions::open_cupboard(obj, player, FightArena::GUARDS_CUPBOARD_OPEN);
                } else if command.equals_ignore_case(&s("close")) {
                    Functions::close_cupboard(obj, player, FightArena::GUARDS_CUPBOARD_CLOSED);
                } else {
                    if !player.get_carried_items().has_catalog_id_2(ItemId::KHAZARD_CHAINMAIL.id(), &Optional::<Option<bool>>::empty()) && !player.get_carried_items().has_catalog_id_2(ItemId::KHAZARD_HELMET.id(), &Optional::<Option<bool>>::empty()) && player.get_quest_stage(self.get_quest_id()) >= 1 {
                        player.message(&s("You search the cupboard..."));
                        player.message(&s("You find a khazard helmet"));
                        player.message(&s("You find a khazard chainmail"));
                        Functions::give(player, ItemId::KHAZARD_CHAINMAIL.id(), 1);
                        Functions::give(player, ItemId::KHAZARD_HELMET.id(), 1);
                    } else {
                        player.message(&s("You search the cupboard, but find nothing"));
                    }
                }
            } else if obj.get_id() == 371 && (obj.get_y() == 700 || obj.get_y() == 707) {
                let joe: Npc = Functions::ifnearvisnpc(player, NpcId::FIGHTSLAVE_JOE.id(), 5);
                if !joe.is_null() {
                    Functions::say_3(player, &joe, &arr!([s("are you ok?")])).await;
                    if player.get_carried_items().get_equipment().has_equipped(ItemId::KHAZARD_HELMET.id()) && player.get_carried_items().get_equipment().has_equipped(ItemId::KHAZARD_CHAINMAIL.id()) {
                        Functions::npcsay(player, &joe, &arr!([s("spare me your fake pity"), s("I spit on Khazard's grave and all who do his bidding")])).await;
                    } else {
                        Functions::npcsay(player, &joe, &arr!([s("you're not safe here traveller"), s("leave while you still can")])).await;
                    }
                }
                let kelvin: Npc = Functions::ifnearvisnpc(player, NpcId::FIGHTSLAVE_KELVIN.id(), 5);
                if !kelvin.is_null() {
                    Functions::say_3(player, &kelvin, &arr!([s("hello there")])).await;
                    if player.get_carried_items().get_equipment().has_equipped(ItemId::KHAZARD_HELMET.id()) && player.get_carried_items().get_equipment().has_equipped(ItemId::KHAZARD_CHAINMAIL.id()) {
                        Functions::npcsay(player, &kelvin, &arr!([s("get away, get away"), s("one day i'll have my revenge"), s("and i'll have all your heads!")])).await;
                    } else {
                        Functions::npcsay(player, &kelvin, &arr!([s("you're a brave man"), s("if the guards get you"), s("you'll be in here next")])).await;
                    }
                }
            } else if obj.get_id() == 371 && obj.get_y() == 716 {
                if player.get_cache().has_key(&s("freed_servil")) || player.get_quest_stage(self.get_quest_id()) == 3 || player.get_quest_stage(self.get_quest_id()) == -1 {
                    player.message(&s("You have already freed jeremy"));
                    return;
                }
                let servil: Npc = Functions::ifnearvisnpc(player, NpcId::JEREMY_SERVIL.id(), 5);
                if !servil.is_null() {
                    if player.get_cache().has_key(&s("guard_sleeping")) && player.get_carried_items().has_catalog_id_2(ItemId::KHAZARD_CELL_KEYS.id(), &Optional::of(&Some(false))) {
                        Functions::say_3(player, &servil, &arr!([s("Jeremy, look, I have the cell keys")])).await;
                        Functions::npcsay(player, &servil, &arr!([s("Wow! Please help me")])).await;
                        Functions::say_3(player, &servil, &arr!([s("ok, keep quiet")])).await;
                        Functions::npcsay(player, &servil, &arr!([s("Set me free then we can find dad")])).await;
                        Functions::mes(&arr!([s("You use your key to open the cell door")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("The gate swings open")]));
                        Functions::delay_1(3).await;
                        player.play_sound(&s("opendoor"));
                        player.get_world().replace_game_object(obj, &GameObject::new_5(&obj.get_world(), &obj.get_location(), 181, obj.get_direction(), obj.get_type()));
                        player.get_world().delayed_spawn_object(&obj.get_loc(), 3000);
                        servil.teleport(605, 718);
                        Functions::say_3(player, &servil, &arr!([s("There you go, now we need to find your father")])).await;
                        Functions::npcsay(player, &servil, &arr!([s("I overheard a guard talking"), s("I think they've taken him to the arena")])).await;
                        Functions::say_3(player, &servil, &arr!([s("OK we'd better hurry")])).await;
                        Functions::npcsay(player, &servil, &arr!([s(" I'll run ahead")])).await;
                        servil.remove();
                        player.get_cache().store(&s("freed_servil"), Some(true));
                        player.get_cache().remove(&s("guard_sleeping"));
                        let guard: Npc = Functions::ifnearvisnpc(player, NpcId::GUARD_KHAZARD_BYPRISONER.id(), 5);
                        if !guard.is_null() {
                            Functions::npcsay(player, &guard, &arr!([s("What are you doing?"), s("It's an imposter!")])).await;
                            Functions::delay_1(2).await;
                            guard.set_chasing(player);
                        }
                        return;
                    }
                    Functions::npcsay(player, &servil, &arr!([s("I'm Jeremy Servil"), s("Please sir, don't hurt me")])).await;
                    Functions::say_3(player, &servil, &arr!([s("I'm here to help"), s("Where do they keep the keys?")])).await;
                    Functions::npcsay(player, &servil, &arr!([s("The guard keeps them.. always")])).await;
                    player.update_quest_stage(self.get_quest_id(), 2);
                }
            }
        })
    }
    pub fn block_use_loc(&self, player: &Player, obj: &GameObject, item: &Item) -> bool {
        return obj.get_id() == 371 && obj.get_y() == 716 && item.get_catalog_id() == ItemId::KHAZARD_CELL_KEYS.id();
    }
    pub fn on_use_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == 371 && obj.get_y() == 716 && item.get_catalog_id() == ItemId::KHAZARD_CELL_KEYS.id() {
                player.message(&s("To unlock the gate, left click on it"));
            }
        })
    }
}
