// Translated from com.openrsc.server.plugins.authentic.quests.members.HerosQuest by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub HerosQuest(HerosQuestFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.HerosQuest" [QuestInterface, TalkNpcTrigger, OpBoundTrigger, UseBoundTrigger, OpLocTrigger, AttackNpcTrigger, PlayerRangeNpcTrigger, SpellNpcTrigger, KillNpcTrigger, TakeObjTrigger] {
    }
    methods {
        QUEST_INTERFACE_GET_QUEST_ID: fn(&Obj) -> i32 = |this| HerosQuest::of(this).get_quest_id();
        QUEST_INTERFACE_GET_QUEST_NAME: fn(&Obj) -> Str = |this| HerosQuest::of(this).get_quest_name();
        QUEST_INTERFACE_GET_QUEST_POINTS: fn(&Obj) -> i32 = |this| HerosQuest::of(this).get_quest_points();
        QUEST_INTERFACE_IS_MEMBERS: fn(&Obj) -> bool = |this| HerosQuest::of(this).is_members();
        QUEST_INTERFACE_HANDLE_REWARD: for<'b> fn(&'b Obj, &'b Player) -> Later<'b, ()> = |this, player| HerosQuest::of(this).handle_reward(player);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| HerosQuest::of(this).block_talk_npc(player, n);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| HerosQuest::of(this).on_talk_npc(player, n);
        TAKE_OBJ_TRIGGER_ON_TAKE_OBJ: for<'b> fn(&'b Obj, &'b Player, &'b GroundItem) -> Later<'b, ()> = |this, player, i| HerosQuest::of(this).on_take_obj(player, i);
        TAKE_OBJ_TRIGGER_BLOCK_TAKE_OBJ: fn(&Obj, &Player, &GroundItem) -> bool = |this, player, i| HerosQuest::of(this).block_take_obj(player, i);
        OP_BOUND_TRIGGER_BLOCK_OP_BOUND: fn(&Obj, &Player, &GameObject, Option<i32>) -> bool = |this, player, obj, click| HerosQuest::of(this).block_op_bound(player, obj, click);
        OP_BOUND_TRIGGER_ON_OP_BOUND: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, Option<i32>) -> Later<'b, ()> = |this, player, obj, click| HerosQuest::of(this).on_op_bound(player, obj, click);
        USE_BOUND_TRIGGER_BLOCK_USE_BOUND: fn(&Obj, &Player, &GameObject, &Item) -> bool = |this, player, obj, item| HerosQuest::of(this).block_use_bound(player, obj, item);
        USE_BOUND_TRIGGER_ON_USE_BOUND: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Item) -> Later<'b, ()> = |this, player, obj, item| HerosQuest::of(this).on_use_bound(player, obj, item);
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, player, obj, command| HerosQuest::of(this).block_op_loc(player, obj, command);
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, player, obj, command| HerosQuest::of(this).on_op_loc(player, obj, command);
        KILL_NPC_TRIGGER_ON_KILL_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| HerosQuest::of(this).on_kill_npc(player, n);
        KILL_NPC_TRIGGER_BLOCK_KILL_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| HerosQuest::of(this).block_kill_npc(player, n);
        ATTACK_NPC_TRIGGER_BLOCK_ATTACK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| HerosQuest::of(this).block_attack_npc(player, n);
        SPELL_NPC_TRIGGER_BLOCK_SPELL_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| HerosQuest::of(this).block_spell_npc(player, n);
        PLAYER_RANGE_NPC_TRIGGER_BLOCK_PLAYER_RANGE_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| HerosQuest::of(this).block_player_range_npc(player, n);
        SPELL_NPC_TRIGGER_ON_SPELL_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| HerosQuest::of(this).on_spell_npc(player, n);
        PLAYER_RANGE_NPC_TRIGGER_ON_PLAYER_RANGE_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| HerosQuest::of(this).on_player_range_npc(player, n);
        ATTACK_NPC_TRIGGER_ON_ATTACK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| HerosQuest::of(this).on_attack_npc(player, n);
    }
}

impl HerosQuest {
    pub const GRIPS_CUPBOARD_OPEN: i32 = 264;
    pub const GRIPS_CUPBOARD_CLOSED: i32 = 263;
    pub const CANDLESTICK_CHEST_OPEN: i32 = 265;
    pub const CANDLESTICK_CHEST_CLOSED: i32 = 266;
    #[allow(non_snake_case)]
    pub fn gripReturnEvent() -> &'static Field<Shared<SingleEvent>> {
        static_field!(Shared<SingleEvent> = Shared::<SingleEvent>::new())
    }
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn get_quest_id(&self) -> i32 {
        return ServerConstantsQuests::HEROS_QUEST;
    }
    pub fn get_quest_name(&self) -> Str {
        return s("Hero's quest (members)");
    }
    pub fn get_quest_points(&self) -> i32 {
        return Quest::HEROS_QUEST().get().reward().get_quest_points();
    }
    pub fn is_members(&self) -> bool {
        return true;
    }
    pub fn handle_reward<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            player.message(&s("Well done you have completed the hero guild entry quest"));
            player.get_cache().remove(&s("talked_grip"));
            player.get_cache().remove(&s("killed_grip"));
            player.get_cache().remove(&s("looted_grip"));
            player.get_cache().remove(&s("grip_keys"));
            player.get_cache().remove(&s("hq_impersonate"));
            player.get_cache().remove(&s("talked_alf"));
            player.get_cache().remove(&s("talked_grubor"));
            player.get_cache().remove(&s("blackarm_mission"));
            player.get_cache().remove(&s("garv_door"));
            player.get_cache().remove(&s("armband"));
            let reward: QuestReward = Quest::HEROS_QUEST().get().reward();
            for xp_reward in reward.get_xp_rewards().each() {
                Functions::inc_stat(player, xp_reward.get_skill().id(), Some(xp_reward.get_base_xp()), Some(xp_reward.get_var_xp()));
            }
            Functions::inc_qp(player, Some(reward.get_quest_points()), true);
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return DataConversions::in_array(&arr!([NpcId::ACHETTIES.id(), NpcId::GRUBOR.id(), NpcId::TROBERT.id(), NpcId::GRIP.id(), NpcId::GARV.id()]), n.get_id());
    }
    pub fn duties_dialogue<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::npcsay(player, n, &arr!([s("You'll have various guard duty shifts"), s("I may have specific tasks to give you as they come up"), s("If anything happens to me you need to take over as head guard"), s("You'll find Important keys to the treasure room and Pete's quarters"), s("Inside my jacket")])).await;
            let sub_menu2: i32 = Functions::multi_3(player, n, &arr!([s("So can I guard the treasure room please"), s("Well I'd better sort my new room out"), s("Anything I can do now?")])).await;
            if sub_menu2 == 0 {
                Functions::npcsay(player, n, &arr!([s("Well I might post you outside it sometimes"), s("I prefer to be the only one allowed inside though"), s("There's some pretty valuable stuff in there"), s("Those keys stay only with the head guard and with Scarface Pete")])).await;
            } else if sub_menu2 == 1 {
                Functions::npcsay(player, n, &arr!([s("Yeah I'll give you time to settle in")])).await;
            } else if sub_menu2 == 2 {
                if !player.get_carried_items().has_catalog_id_2(ItemId::MISCELLANEOUS_KEY.id(), &Optional::<Option<bool>>::empty()) {
                    Functions::npcsay(player, n, &arr!([s("Hmm well you could find out what this key does"), s("Apparantly it's to something in this building"), s("Though I don't for the life of me know what")])).await;
                    Functions::say_3(player, n, &arr!([s("Grip hands you a key")])).await;
                    Functions::give(player, ItemId::MISCELLANEOUS_KEY.id(), 1);
                } else {
                    Functions::npcsay(player, n, &arr!([s("Can't think of anything right now")])).await;
                }
            }
        })
    }
    pub fn treasure_room_dialogue<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::npcsay(player, n, &arr!([s("Well I might post you outside it sometimes"), s("I prefer to be the only one allowed inside though"), s("There's some pretty valuable stuff in there"), s("Those keys stay only with the head guard and with Scarface Pete")])).await;
            let sub_menu: i32 = Functions::multi_3(player, n, &arr!([s("So what do my duties involve?"), s("Well I'd better sort my new room out")])).await;
            if sub_menu == 0 {
                Functions::npcsay(player, n, &arr!([s("You'll have various guard duty shifts"), s("I may have specific tasks to give you as they come up"), s("If anything happens to me you need to take over as head guard"), s("You'll find Important keys to the treasure room and Pete's quarters"), s("Inside my jacket")])).await;
                let sub_menu2: i32 = Functions::multi_3(player, n, &arr!([s("So can I guard the treasure room please"), s("Well I'd better sort my new room out"), s("Anything I can do now?")])).await;
                if sub_menu2 == 0 {
                    Functions::npcsay(player, n, &arr!([s("Well I might post you outside it sometimes"), s("I prefer to be the only one allowed inside though"), s("There's some pretty valuable stuff in there"), s("Those keys stay only with the head guard and with Scarface Pete")])).await;
                } else if sub_menu2 == 1 {
                    Functions::npcsay(player, n, &arr!([s("Yeah I'll give you time to settle in")])).await;
                } else if sub_menu2 == 2 {
                    if !player.get_carried_items().has_catalog_id_2(ItemId::MISCELLANEOUS_KEY.id(), &Optional::<Option<bool>>::empty()) {
                        Functions::npcsay(player, n, &arr!([s("Hmm well you could find out what this key does"), s("Apparantly it's to something in this building"), s("Though I don't for the life of me know what")])).await;
                        Functions::say_3(player, n, &arr!([s("Grip hands you a key")])).await;
                        Functions::give(player, ItemId::MISCELLANEOUS_KEY.id(), 1);
                    } else {
                        Functions::npcsay(player, n, &arr!([s("Can't think of anything right now")])).await;
                    }
                }
            } else if sub_menu == 1 {
                Functions::npcsay(player, n, &arr!([s("Yeah I'll give you time to settle in")])).await;
            }
        })
    }
    pub fn garv_inspect_dialogue<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::say_3(player, n, &arr!([s("Hi, I'm Hartigen"), s("I've come to work here")])).await;
            if player.get_carried_items().get_equipment().has_equipped(ItemId::BLACK_PLATE_MAIL_LEGS.id()) && player.get_carried_items().get_equipment().has_equipped(ItemId::LARGE_BLACK_HELMET.id()) && player.get_carried_items().get_equipment().has_equipped(ItemId::BLACK_PLATE_MAIL_BODY.id()) {
                Functions::npcsay(player, n, &arr!([s("So have you got your i.d paper?")])).await;
                if player.get_carried_items().has_catalog_id_2(ItemId::ID_PAPER.id(), &Optional::of(&Some(false))) {
                    Functions::npcsay(player, n, &arr!([s("You had better come in then"), s("Grip will want to talk to you")])).await;
                    player.get_cache().store(&s("garv_door"), Some(true));
                } else {
                    Functions::say_3(player, n, &arr!([s("No I must have left it in my other suit of armour")])).await;
                }
            } else {
                Functions::npcsay(player, n, &arr!([s("Hartigen the black knight?"), s("I don't think so - he doesn't dress like that")])).await;
            }
        })
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::GARV.id() {
                Functions::npcsay(player, n, &arr!([s("Hello, what do you want?")])).await;
                if ShieldOfArrav::is_black_arm_gang(player) && player.get_cache().has_key(&s("hq_impersonate")) && !player.get_cache().has_key(&s("garv_door")) {
                    self.garv_inspect_dialogue(player, n).await;
                } else {
                    let opts: i32 = Functions::multi_3(player, n, &arr!([s("Can I go in there?"), s("I want for nothing")])).await;
                    if opts == 0 {
                        Functions::npcsay(player, n, &arr!([s("No in there is private")])).await;
                    } else if opts == 1 {
                        Functions::npcsay(player, n, &arr!([s("You're one of a very lucky few then")])).await;
                    }
                }
            } else if n.get_id() == NpcId::GRIP.id() {
                if player.get_cache().has_key(&s("talked_grip")) || player.get_quest_stage_questinterface(&self.up()) == -1 {
                    let menu: i32 = Functions::multi_3(player, n, &arr!([s("So can I guard the treasure room please"), s("So what do my duties involve?"), s("Well I'd better sort my new room out")])).await;
                    if menu == 0 {
                        self.treasure_room_dialogue(player, n).await;
                    } else if menu == 1 {
                        self.duties_dialogue(player, n).await;
                    } else if menu == 2 {
                        Functions::npcsay(player, n, &arr!([s("Yeah I'll give you time to settle in")])).await;
                    }
                    return;
                }
                Functions::say_3(player, n, &arr!([s("Hi I am Hartigen"), s("I've come to take the job as your deputy")])).await;
                Functions::npcsay(player, n, &arr!([s("Ah good at last, you took you're time getting here"), s("Now let me see"), s("Your quarters will be that room nearest the sink"), s("I'll get your hours of duty sorted in a bit"), s("Oh and have you got your I.D paper"), s("Internal security is almost as important as external security for a guard")])).await;
                if !player.get_carried_items().has_catalog_id_2(ItemId::ID_PAPER.id(), &Optional::of(&Some(false))) {
                    Functions::say_3(player, n, &arr!([s("Oh dear I don't have that with me any more")])).await;
                } else {
                    player.message(&s("You hand your I.D paper to grip"));
                    player.get_carried_items().remove(&Item::new(ItemId::ID_PAPER.id()));
                    player.get_cache().store(&s("talked_grip"), Some(true));
                    let menu: i32 = Functions::multi_3(player, n, &arr!([s("So can I guard the treasure room please"), s("So what do my duties involve?"), s("Well I'd better sort my new room out")])).await;
                    if menu == 0 {
                        self.treasure_room_dialogue(player, n).await;
                    } else if menu == 1 {
                        self.duties_dialogue(player, n).await;
                    } else if menu == 2 {
                        Functions::npcsay(player, n, &arr!([s("Yeah I'll give you time to settle in")])).await;
                    }
                }
            } else if n.get_id() == NpcId::TROBERT.id() {
                if player.get_quest_stage_questinterface(&self.up()) == -1 {
                    return;
                }
                if player.get_cache().has_key(&s("hq_impersonate")) {
                    if player.get_carried_items().has_catalog_id_2(ItemId::ID_PAPER.id(), &Optional::<Option<bool>>::empty()) {
                        return;
                    } else {
                        Functions::say_3(player, n, &arr!([s("I have lost Hartigen's I.D paper")])).await;
                        Functions::npcsay(player, n, &arr!([s("That was careless"), s("He had a spare fortunatley"), s("Here it is")])).await;
                        Functions::give(player, ItemId::ID_PAPER.id(), 1);
                        Functions::npcsay(player, n, &arr!([s("Be more careful this time")])).await;
                    }
                    return;
                }
                Functions::npcsay(player, n, &arr!([s("Hi, welcome to our Brimhaven headquarters"), s("I'm Trobert and I'm in charge here")])).await;
                let menu: i32 = Functions::multi_4(player, n, false, &arr!([s("So can you help me get Scarface Pete's candlesticks?"), s("pleased to meet you")])).await;
                if menu == 0 {
                    Functions::say_3(player, n, &arr!([s("So can you help me get Scarface Pete's candlesticks?")])).await;
                    Functions::npcsay(player, n, &arr!([s("Well we have made some progress there"), s("We know one of the keys to Pete's treasure room is carried by Grip the head guard"), s("So we thought it might be good to get close to the head guard"), s("Grip was taking on a new deputy called Hartigen"), s("Hartigen was an Asgarnian black knight"), s("However he was deserting the black knight fortress and seeking new employment"), s("We managed to waylay him on the way here"), s("We now have his i.d paper"), s("Next we need someone to impersonate the black knight")])).await;
                    let sec_menu: i32 = Functions::multi_3(player, n, &arr!([s("I volunteer to undertake that mission"), s("Well good luck then")])).await;
                    if sec_menu == 0 {
                        Functions::npcsay(player, n, &arr!([s("Well here's the I.d")])).await;
                        Functions::give(player, ItemId::ID_PAPER.id(), 1);
                        player.get_cache().store(&s("hq_impersonate"), Some(true));
                        Functions::npcsay(player, n, &arr!([s("Take that to the guard room at Scarface Pete's mansion")])).await;
                    }
                } else if menu == 1 {
                    Functions::say_3(player, n, &arr!([s("Pleased to meet you")])).await;
                }
            } else if n.get_id() == NpcId::GRUBOR.id() {
                Functions::say_3(player, n, &arr!([s("Hi")])).await;
                Functions::npcsay(player, n, &arr!([s("Hi, I'm a little busy right now")])).await;
            } else if n.get_id() == NpcId::ACHETTIES.id() {
                let choices: List<Str> = List::<Str>::new();
                match player.get_quest_stage_questinterface(&self.up()) {
                    0 => {
                        Functions::npcsay(player, n, &arr!([s("Greetings welcome to the hero's guild"), s("Only the foremost hero's of the land can enter here")])).await;
                        choices.add(&s("I'm a hero, may I apply to join?"));
                        choices.add(&s("Good for the foremost hero's of the land"));
                        if self.can_buy_cape(player) {
                            choices.add(&s("Is your cape also only for the foremost hero's of the land?"));
                        }
                        let opt: i32 = Functions::multi_3(player, n, &choices.to_array()).await;
                        if opt == 0 {
                            if player.get_quest_stage(ServerConstantsQuests::LOST_CITY) == -1 && (player.get_quest_stage(ServerConstantsQuests::SHIELD_OF_ARRAV) == -1 || player.get_quest_stage(ServerConstantsQuests::SHIELD_OF_ARRAV) == -2) && player.get_quest_stage(ServerConstantsQuests::MERLINS_CRYSTAL) == -1 && player.get_quest_stage(ServerConstantsQuests::DRAGON_SLAYER) == -1 && player.get_quest_points() >= 55 {
                                Functions::npcsay(player, n, &arr!([s("Ok you may begin the tasks for joining the hero's guild"), s("You need the feather of an Entrana firebird"), s("A master thief armband"), s("And a cooked lava eel")])).await;
                                player.update_quest_stage_questinterface_int(&self.up(), 1);
                                let opt2: i32 = Functions::multi_4(player, n, false, &arr!([s("Any hints on getting the armband?"), s("Any hints on getting the feather?"), s("Any hints on getting the eel?"), s("I'll start looking for all those things then")])).await;
                                if opt2 == 0 {
                                    Functions::say_3(player, n, &arr!([s("Any hints on getting the thieves armband?")])).await;
                                    Functions::npcsay(player, n, &arr!([s("I'm sure you have relevant contacts to find out about that")])).await;
                                } else if opt2 == 1 {
                                    Functions::say_3(player, n, &arr!([s("Any hints on getting the feather?")])).await;
                                    Functions::npcsay(player, n, &arr!([s("Not really - Entrana firebirds live on Entrana")])).await;
                                } else if opt2 == 2 {
                                    Functions::say_3(player, n, &arr!([s("Any hints on getting the eel?")])).await;
                                    Functions::npcsay(player, n, &arr!([s("Maybe go and find someone who knows a lot about fishing?")])).await;
                                }
                            } else {
                                Functions::npcsay(player, n, &arr!([s("You're a hero?, I've never heard of you")])).await;
                                Functions::mes(&arr!([s("You need to have 55 quest points to file for an application")]));
                                Functions::delay_1(3).await;
                                Functions::mes(&arr!([s("You also need to have completed the following quests")]));
                                Functions::delay_1(3).await;
                                Functions::mes(&arr!([s("The shield of arrav, the lost city")]));
                                Functions::delay_1(3).await;
                                Functions::mes(&arr!([s("Merlin's crystal and dragon slayer\"")]));
                                Functions::delay_1(3).await;
                            }
                        } else if self.can_buy_cape(player) && opt == 2 {
                            self.skillcape(player, n).await;
                        }
                    }
                    1 | 2 => {
                        Functions::npcsay(player, n, &arr!([s("Greetings welcome to the hero's guild"), s("How goes thy quest?")])).await;
                        if player.get_carried_items().has_catalog_id_2(ItemId::MASTER_THIEF_ARMBAND.id(), &Optional::of(&Some(false))) && player.get_carried_items().has_catalog_id_2(ItemId::LAVA_EEL.id(), &Optional::of(&Some(false))) && player.get_carried_items().has_catalog_id_2(ItemId::RED_FIREBIRD_FEATHER.id(), &Optional::of(&Some(false))) {
                            Functions::say_3(player, n, &arr!([s("I have all the things needed")])).await;
                            player.get_carried_items().remove(&Item::new(ItemId::MASTER_THIEF_ARMBAND.id()));
                            player.get_carried_items().remove(&Item::new(ItemId::LAVA_EEL.id()));
                            player.get_carried_items().remove(&Item::new(ItemId::RED_FIREBIRD_FEATHER.id()));
                            player.send_quest_complete(ServerConstantsQuests::HEROS_QUEST).await;
                        } else {
                            Functions::say_3(player, n, &arr!([s("It's tough, I've not done it yet")])).await;
                            Functions::npcsay(player, n, &arr!([s("Remember you need the feather of an Entrana firebird"), s("A master thief armband"), s("And a cooked lava eel")])).await;
                            choices.add(&s("Any hints on getting the armband?"));
                            choices.add(&s("Any hints on getting the feather?"));
                            choices.add(&s("Any hints on getting the eel?"));
                            let cape_dialog: Str = s("Any hints on getting a cape like yours?");
                            if self.can_buy_cape(player) {
                                choices.add(&cape_dialog);
                            }
                            choices.add(&s("I'll start looking for all those things then"));
                            let opt2: i32 = Functions::multi_4(player, n, false, &choices.to_array()).await;
                            if opt2 == 0 {
                                Functions::say_3(player, n, &arr!([s("Any hints on getting the thieves armband?")])).await;
                                Functions::npcsay(player, n, &arr!([s("I'm sure you have relevant contacts to find out about that")])).await;
                            } else if opt2 == 1 {
                                Functions::say_3(player, n, &arr!([s("Any hints on getting the feather?")])).await;
                                Functions::npcsay(player, n, &arr!([s("Not really - Entrana firebirds live on Entrana")])).await;
                            } else if opt2 == 2 {
                                Functions::say_3(player, n, &arr!([s("Any hints on getting the eel?")])).await;
                                Functions::npcsay(player, n, &arr!([s("Maybe go and find someone who knows a lot about fishing?")])).await;
                            } else if self.can_buy_cape(player) && choices.get(opt2).equals_ignore_case(&cape_dialog) {
                                Functions::say_3(player, n, &arr!([cape_dialog.clone()])).await;
                                self.skillcape(player, n).await;
                            }
                        }
                    }
                    -1 => {
                        Functions::npcsay(player, n, &arr!([s("Greetings welcome to the hero's guild")])).await;
                        if self.can_buy_cape(player) {
                            if Functions::multi_3(player, n, &arr!([s("Could I get a heroic cape like yours?"), s("Thank you")])).await == 0 {
                                self.skillcape(player, n).await;
                            }
                        }
                    }
                    _ => {}
                }
            }
        })
    }
    pub fn can_buy_cape(&self, player: &Player) -> bool {
        return false;
    }
    pub fn skillcape<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::npcsay(player, n, &arr!([s("Yes indeed"), s("I see that you have the strength of a hero"), s("I'd be willing to sell you a cape for 99,000 gold")])).await;
            if Functions::multi_3(player, n, &arr!([s("Alright then"), s("No thank you")])).await == 0 {
                if player.get_carried_items().get_inventory().count_id(ItemId::COINS.id()) >= 99000 {
                    Functions::mes(&arr!([s("Achetties takes your coins")]));
                    Functions::delay_1(3).await;
                    if player.get_carried_items().remove(&Item::new_int_int(ItemId::COINS.id(), 99000)) > -1 {
                        Functions::mes(&arr!([s("And hands you a Strength cape")]));
                        Functions::delay_1(3).await;
                        Functions::give(player, ItemId::STRENGTH_CAPE.id(), 1);
                        Functions::npcsay(player, n, &arr!([s("Here you go"), s("This cape will help increase your combat efficiency"), s("By allowing you to perform critical hits")])).await;
                    }
                } else {
                    Functions::npcsay(player, n, &arr!([s("Heroes usually have more coins than that"), s("You don't have enough")])).await;
                }
            }
        })
    }
    pub fn on_take_obj<'a>(&'a self, player: &'a Player, i: &'a GroundItem) -> Later<'a, ()> {
        Box::pin(async move {
            if i.get_id() == ItemId::RED_FIREBIRD_FEATHER.id() {
                if player.get_quest_stage_questinterface(&self.up()) <= 0 {
                    Functions::say_3(player, &null(), &arr!([s("It looks dangerously hot")])).await;
                    Functions::say_3(player, &null(), &arr!([s("And I have no reason to take it")])).await;
                } else if !player.get_carried_items().get_equipment().has_equipped(ItemId::ICE_GLOVES.id()) {
                    player.message(&s("Ouch that is too hot to take"));
                    player.message(&s("I need something cold to pick it up with"));
                    let damage: i32 = Math::round((player.get_skills().get_level(Skill::HITS().get().id().unwrap()) as f64) * 0.15) as i32;
                    player.damage(damage);
                }
            } else if i.get_id() == ItemId::BUNCH_OF_KEYS.id() {
                if i.get_attribute_2(&s("fromGrip"), &Some(false)).unwrap() {
                    if !player.get_cache().has_key(&s("grip_keys")) && player.get_quest_stage_questinterface(&self.up()) >= 1 {
                        player.get_cache().store(&s("grip_keys"), Some(true));
                    }
                }
                player.get_world().unregister_item(i);
                Functions::give(player, ItemId::BUNCH_OF_KEYS.id(), 1);
            }
        })
    }
    pub fn block_take_obj(&self, player: &Player, i: &GroundItem) -> bool {
        if i.get_id() == ItemId::RED_FIREBIRD_FEATHER.id() {
            if player.get_quest_stage_questinterface(&self.up()) <= 0 || !player.get_carried_items().get_equipment().has_equipped(ItemId::ICE_GLOVES.id()) {
                return true;
            }
        } else if i.get_id() == ItemId::BUNCH_OF_KEYS.id() {
            return true;
        }
        return false;
    }
    pub fn block_op_bound(&self, player: &Player, obj: &GameObject, click: Option<i32>) -> bool {
        return obj.get_id() == 78 && obj.get_x() == 448 && obj.get_y() == 682 || obj.get_id() == 76 && obj.get_x() == 439 && obj.get_y() == 694 || obj.get_id() == 75 && obj.get_x() == 463 && obj.get_y() == 681 || obj.get_id() == 77 && obj.get_x() == 463 && obj.get_y() == 676 || obj.get_id() == 79 || obj.get_id() == 80 && obj.get_x() == 459 && obj.get_y() == 674 || obj.get_id() == 81 && obj.get_x() == 472 && obj.get_y() == 674;
    }
    pub fn on_op_bound<'a>(&'a self, player: &'a Player, obj: &'a GameObject, click: Option<i32>) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == 78 && obj.get_x() == 448 && obj.get_y() == 682 {
                if player.get_cache().has_key(&s("talked_alf")) || player.get_quest_stage_questinterface(&self.up()) == -1 {
                    player.message(&s("you open the door"));
                    player.message(&s("You go through the door"));
                    Functions::do_door(obj, player);
                } else {
                    let alf: Npc = Functions::ifnearvisnpc(player, NpcId::ALFONSE_THE_WAITER.id(), 10);
                    if !alf.is_null() {
                        Functions::npcsay(player, &alf, &arr!([s("Hey you can't go through there, that's private")])).await;
                    }
                }
            } else if obj.get_id() == 76 && obj.get_x() == 439 && obj.get_y() == 694 {
                let grubor: Npc = Functions::ifnearvisnpc(player, NpcId::GRUBOR.id(), 10);
                if player.get_quest_stage_questinterface(&self.up()) == -1 {
                    if !grubor.is_null() {
                        Functions::npcsay(player, &grubor, &arr!([s("Yes? what do you want?")])).await;
                        let mem: i32 = Functions::multi_4(player, &grubor, false, &arr!([s("Would you like to have your windows refitting?"), s("I want to come in"), s("Do you want to trade?")])).await;
                        if mem == 0 {
                            Functions::say_3(player, &grubor, &arr!([s("Would you like to have your windows refitting?")])).await;
                            Functions::npcsay(player, &grubor, &arr!([s("Don't be daft, we don't have any windows")])).await;
                        } else if mem == 1 {
                            Functions::say_3(player, &grubor, &arr!([s("I want to come in")])).await;
                            Functions::npcsay(player, &grubor, &arr!([s("No, go away")])).await;
                        } else if mem == 2 {
                            Functions::say_3(player, &grubor, &arr!([s("Do you want to trade")])).await;
                            Functions::npcsay(player, &grubor, &arr!([s("No I'm busy")])).await;
                        }
                    }
                    return;
                }
                if player.get_cache().has_key(&s("blackarm_mission")) {
                    if player.get_cache().has_key(&s("talked_grubor")) {
                        player.message(&s("you open the door"));
                        player.message(&s("You go through the door"));
                        Functions::do_door(obj, player);
                    } else {
                        if !grubor.is_null() {
                            Functions::npcsay(player, &grubor, &arr!([s("Yes? what do you want?")])).await;
                            let menu: i32 = Functions::multi_4(player, &grubor, false, &arr!([s("Rabbit's foot"), s("four leaved clover"), s("Lucky Horseshoe"), s("Black cat")])).await;
                            if menu == 1 {
                                Functions::say_3(player, &grubor, &arr!([s("Four leaved clover")])).await;
                                Functions::npcsay(player, &grubor, &arr!([s("Oh you're one of the gang are you"), s("Just a second I'll let you in")])).await;
                                player.message(&s("You here the door being unbarred"));
                                player.get_cache().store(&s("talked_grubor"), Some(true));
                                return;
                            }
                            if menu == 0 {
                                Functions::say_3(player, &grubor, &arr!([s("Rabbit's foot")])).await;
                            } else if menu == 2 {
                                Functions::say_3(player, &grubor, &arr!([s("Lucky Horseshoe")])).await;
                            } else if menu == 3 {
                                Functions::say_3(player, &grubor, &arr!([s("Black cat")])).await;
                            }
                            Functions::npcsay(player, &grubor, &arr!([s("What are you on about"), s("Go away")])).await;
                            return;
                        }
                    }
                } else {
                    player.message(&s("The door won't open"));
                }
            } else if obj.get_id() == 75 && obj.get_x() == 463 && obj.get_y() == 681 {
                let garv: Npc = Functions::ifnearvisnpc(player, NpcId::GARV.id(), 12);
                if player.get_cache().has_key(&s("garv_door")) || player.get_quest_stage_questinterface(&self.up()) == -1 {
                    player.message(&s("you open the door"));
                    player.message(&s("You go through the door"));
                    Functions::do_door(obj, player);
                    return;
                }
                if !garv.is_null() {
                    Functions::npcsay(player, &garv, &arr!([s("Where do you think you're going?")])).await;
                    if ShieldOfArrav::is_black_arm_gang(player) && player.get_cache().has_key(&s("hq_impersonate")) {
                        self.garv_inspect_dialogue(player, &garv).await;
                    }
                }
            } else if obj.get_id() == 77 && obj.get_x() == 463 && obj.get_y() == 676 {
                if player.get_cache().has_key(&s("talked_grip")) || player.get_quest_stage_questinterface(&self.up()) == -1 {
                    let grip: Npc = Functions::ifnearvisnpc(player, NpcId::GRIP.id(), 15);
                    let move_grip: bool = player.get_y() <= 675 && !grip.is_null() && grip.get_y() <= 675 && !grip.is_chasing();
                    player.message(&s("you open the door"));
                    player.message(&s("You go through the door"));
                    if move_grip {
                        grip.walk(463, 675);
                    }
                    Functions::do_door(obj, player);
                    if move_grip {
                        self.remove_return_event_if_present(player);
                        player.get_world().get_server().get_game_event_handler().add(&HerosQuestSingleEvent1::new(self, &grip, &player.get_world(), &null(), 640 * 2, &s("Heroes Quest Grip through door"), DuplicationStrategy::ALLOW_MULTIPLE));
                    }
                } else {
                    player.message(&s("You can't get through the door"));
                    player.message(&s("You need to speak to grip first"));
                }
            } else if obj.get_id() == 79 {
                player.play_sound(&s("secretdoor"));
                player.message(&s("You just went through a secret door"));
                Functions::do_door_3(obj, player, 11);
            } else if obj.get_id() == 80 && obj.get_x() == 459 && obj.get_y() == 674 {
                player.message(&s("The door is locked"));
                Functions::say_3(player, &null(), &arr!([s("This room isn't a lot of use on it's own"), s("Maybe I can get extra help from the inside somehow"), s("I wonder if any of the other players have found a way in")])).await;
            } else if obj.get_id() == 81 && obj.get_x() == 472 && obj.get_y() == 674 {
                player.message(&s("The door is locked"));
            }
        })
    }
    pub fn block_use_bound(&self, player: &Player, obj: &GameObject, item: &Item) -> bool {
        return obj.get_id() == 80 || obj.get_id() == 81;
    }
    pub fn on_use_bound<'a>(&'a self, player: &'a Player, obj: &'a GameObject, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == 80 {
                if item.get_catalog_id() == ItemId::MISCELLANEOUS_KEY.id() {
                    Functions::thinkbubble(item);
                    player.message(&s("You unlock the door"));
                    player.message(&s("You go through the door"));
                    Functions::do_door(obj, player);
                }
            } else if obj.get_id() == 81 {
                if item.get_catalog_id() == ItemId::BUNCH_OF_KEYS.id() {
                    player.message(&s("You open the door"));
                    player.message(&s("You go through the door"));
                    Functions::do_door(obj, player);
                }
            }
        })
    }
    pub fn block_op_loc(&self, player: &Player, obj: &GameObject, command: &Str) -> bool {
        return obj.get_id() == HerosQuest::GRIPS_CUPBOARD_OPEN || obj.get_id() == HerosQuest::GRIPS_CUPBOARD_CLOSED || obj.get_id() == HerosQuest::CANDLESTICK_CHEST_OPEN || obj.get_id() == HerosQuest::CANDLESTICK_CHEST_CLOSED;
    }
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            let guard: Npc = Functions::ifnearvisnpc(player, NpcId::GUARD_PIRATE.id(), 10);
            let grip: Npc = Functions::ifnearvisnpc(player, NpcId::GRIP.id(), 15);
            if obj.get_id() == HerosQuest::GRIPS_CUPBOARD_OPEN || obj.get_id() == HerosQuest::GRIPS_CUPBOARD_CLOSED {
                if command.equals_ignore_case(&s("open")) || command.equals_ignore_case(&s("search")) {
                    if !guard.is_null() {
                        Functions::npcsay(player, &guard, &arr!([s("I don't think Mr Grip will like you opening that up"), s("That's his drinks cabinet")])).await;
                        let menu: i32 = Functions::multi_3(player, &guard, &arr!([s("He won't notice me having a quick look"), s("Ok I'll leave it")])).await;
                        if menu == 0 {
                            if !grip.is_null() {
                                if grip.get_y() <= 675 {
                                    grip.walk(463, 673);
                                } else {
                                    grip.teleport(463, 673);
                                    HerosQuest::gripReturnEvent().get().set(&HerosQuestSingleEvent2::new(self, &grip, &player.get_world(), &null(), 640 * 1000, &s("Heroes Quest Delayed Return Grip"), DuplicationStrategy::ALLOW_MULTIPLE));
                                    player.get_world().get_server().get_game_event_handler().add(&HerosQuest::gripReturnEvent().get().get());
                                }
                                Functions::npcsay(player, &grip, &arr!([s("Hey what are you doing there"), s("That's my drinks cabinet get away from it")])).await;
                            } else {
                                if command.equals_ignore_case(&s("open")) {
                                    Functions::open_cupboard(obj, player, HerosQuest::GRIPS_CUPBOARD_OPEN);
                                } else {
                                    player.message(&s("You find a bottle of whisky in the cupboard"));
                                    Functions::give(player, ItemId::DRAYNOR_WHISKY.id(), 1);
                                }
                            }
                        }
                    } else {
                        player.message(&s("The guard is busy at the moment"));
                    }
                } else if command.equals_ignore_case(&s("close")) {
                    Functions::close_cupboard(obj, player, HerosQuest::GRIPS_CUPBOARD_CLOSED);
                }
            } else if obj.get_id() == HerosQuest::CANDLESTICK_CHEST_OPEN || obj.get_id() == HerosQuest::CANDLESTICK_CHEST_CLOSED {
                if command.equals_ignore_case(&s("open")) {
                    Functions::open_generic_object(obj, player, HerosQuest::CANDLESTICK_CHEST_OPEN, &arr!([s("You open the chest")]));
                } else if command.equals_ignore_case(&s("close")) {
                    Functions::close_generic_object(obj, player, HerosQuest::CANDLESTICK_CHEST_CLOSED, &arr!([s("You close the chest")]));
                } else {
                    if !player.get_carried_items().has_catalog_id_2(ItemId::CANDLESTICK.id(), &Optional::<Option<bool>>::empty()) && (player.get_cache().has_key(&s("grip_keys")) || player.get_quest_stage_questinterface(&self.up()) == -1) {
                        Functions::give(player, ItemId::CANDLESTICK.id(), 2);
                        Functions::mes(&arr!([s("You find two candlesticks in the chest")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("So that will be one for you")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("And one to the person who killed grip for you")]));
                        Functions::delay_1(3).await;
                        if player.get_quest_stage_questinterface(&self.up()) == 1 {
                            player.update_quest_stage_questinterface_int(&self.up(), 2);
                        }
                        if !player.get_cache().has_key(&s("looted_grip")) && player.get_quest_stage_questinterface(&self.up()) >= 1 {
                            player.get_cache().store(&s("looted_grip"), Some(true));
                        }
                    } else {
                        player.message(&s("The chest is empty"));
                    }
                }
            }
        })
    }
    pub fn remove_return_event_if_present(&self, player: &Player) {
        if !HerosQuest::gripReturnEvent().get().get().is_null() {
            player.get_world().get_server().get_game_event_handler().remove(&HerosQuest::gripReturnEvent().get().get());
            HerosQuest::gripReturnEvent().get().set(&null::<SingleEvent>());
        }
    }
    pub fn on_kill_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::GRIP.id() {
                let keys: GroundItem = GroundItem::new_6(&player.get_world(), ItemId::BUNCH_OF_KEYS.id(), n.get_x(), n.get_y(), 1, &null());
                keys.set_attribute(&s("fromGrip"), &Object::from(true));
                player.get_world().register_item(&keys);
                if !player.get_cache().has_key(&s("killed_grip")) && player.get_quest_stage_questinterface(&self.up()) >= 1 {
                    player.get_cache().store(&s("killed_grip"), Some(true));
                }
                self.remove_return_event_if_present(player);
            }
        })
    }
    pub fn block_kill_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::GRIP.id();
    }
    pub fn block_attack_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::GRIP.id();
    }
    pub fn block_spell_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::GRIP.id() && !player.get_location().in_hero_quest_range_room();
    }
    pub fn block_player_range_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::GRIP.id() && !player.get_location().in_hero_quest_range_room();
    }
    pub fn on_spell_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::GRIP.id() && !player.get_location().in_hero_quest_range_room() {
                Functions::say_3(player, &null(), &arr!([s("I can't attack the head guard here"), s("There are too many witnesses to see me do it"), s("I'd have the whole of Brimhaven after me"), s("Besides if he dies I want to have the chance of being promoted")])).await;
                player.message(&s("Maybe you need another player's help"));
            }
        })
    }
    pub fn on_player_range_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::GRIP.id() && !player.get_location().in_hero_quest_range_room() {
                Functions::say_3(player, &null(), &arr!([s("I can't attack the head guard here"), s("There are too many witnesses to see me do it"), s("I'd have the whole of Brimhaven after me"), s("Besides if he dies I want to have the chance of being promoted")])).await;
                player.message(&s("Maybe you need another player's help"));
            }
        })
    }
    pub fn on_attack_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::GRIP.id() {
                if !player.get_location().in_hero_quest_range_room() {
                    Functions::say_3(player, &null(), &arr!([s("I can't attack the head guard here"), s("There are too many witnesses to see me do it"), s("I'd have the whole of Brimhaven after me"), s("Besides if he dies I want to have the chance of being promoted")])).await;
                    player.message(&s("Maybe you need another player's help"));
                }
            }
        })
    }
}

class! {
    pub HerosQuestSingleEvent1(HerosQuestSingleEvent1Fields): SingleEvent, "com.openrsc.server.plugins.authentic.quests.members.HerosQuest$1" [] {
        outer: HerosQuest,
        c_grip: Npc,
    }
    methods {
        SINGLE_EVENT_ACTION: fn(&Obj) = |this| HerosQuestSingleEvent1::of(this).action();
    }
}

impl HerosQuestSingleEvent1 {
    pub fn new(outer: &HerosQuest, c_grip: &Npc, world: &World, owner: &Player, delay: i32, descriptor: &Str, duplication_strategy: DuplicationStrategy) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.f().c_grip.set(c_grip.clone());
        this.init(world, owner, delay, descriptor, duplication_strategy);
        this
    }
    pub fn init(&self, world: &World, owner: &Player, delay: i32, descriptor: &Str, duplication_strategy: DuplicationStrategy) {
        SingleEvent::init_5(self, world, owner, delay, descriptor, duplication_strategy);
    }
    pub fn action(&self) {
        self.f().c_grip.get().teleport(463, 676);
    }
}

class! {
    pub HerosQuestSingleEvent2(HerosQuestSingleEvent2Fields): SingleEvent, "com.openrsc.server.plugins.authentic.quests.members.HerosQuest$2" [] {
        outer: HerosQuest,
        c_grip: Npc,
    }
    methods {
        SINGLE_EVENT_ACTION: fn(&Obj) = |this| HerosQuestSingleEvent2::of(this).action();
    }
}

impl HerosQuestSingleEvent2 {
    pub fn new(outer: &HerosQuest, c_grip: &Npc, world: &World, owner: &Player, delay: i32, descriptor: &Str, duplication_strategy: DuplicationStrategy) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.f().c_grip.set(c_grip.clone());
        this.init(world, owner, delay, descriptor, duplication_strategy);
        this
    }
    pub fn init(&self, world: &World, owner: &Player, delay: i32, descriptor: &Str, duplication_strategy: DuplicationStrategy) {
        SingleEvent::init_5(self, world, owner, delay, descriptor, duplication_strategy);
    }
    pub fn action(&self) {
        if !self.f().c_grip.get().is_null() && self.f().c_grip.get().get_y() <= 675 {
            self.f().c_grip.get().teleport(463, 677);
        }
    }
}
