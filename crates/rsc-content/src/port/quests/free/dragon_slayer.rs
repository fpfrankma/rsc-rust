// Translated from com.openrsc.server.plugins.authentic.quests.free.DragonSlayer by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub DragonSlayer(DragonSlayerFields): Obj, "com.openrsc.server.plugins.authentic.quests.free.DragonSlayer" [QuestInterface, UseLocTrigger, UseInvTrigger, OpBoundTrigger, OpLocTrigger, TalkNpcTrigger, KillNpcTrigger] {
    }
    methods {
        QUEST_INTERFACE_GET_QUEST_ID: fn(&Obj) -> i32 = |this| DragonSlayer::of(this).get_quest_id();
        QUEST_INTERFACE_GET_QUEST_NAME: fn(&Obj) -> Str = |this| DragonSlayer::of(this).get_quest_name();
        QUEST_INTERFACE_GET_QUEST_POINTS: fn(&Obj) -> i32 = |this| DragonSlayer::of(this).get_quest_points();
        QUEST_INTERFACE_IS_MEMBERS: fn(&Obj) -> bool = |this| DragonSlayer::of(this).is_members();
        QUEST_INTERFACE_HANDLE_REWARD: for<'b> fn(&'b Obj, &'b Player) -> Later<'b, ()> = |this, player| DragonSlayer::of(this).handle_reward(player);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| DragonSlayer::of(this).block_talk_npc(player, n);
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, player, obj, command| DragonSlayer::of(this).block_op_loc(player, obj, command);
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, player, obj, command| DragonSlayer::of(this).on_op_loc(player, obj, command);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| DragonSlayer::of(this).on_talk_npc(player, n);
        KILL_NPC_TRIGGER_ON_KILL_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| DragonSlayer::of(this).on_kill_npc(player, n);
        KILL_NPC_TRIGGER_BLOCK_KILL_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, npc| DragonSlayer::of(this).block_kill_npc(player, npc);
        OP_BOUND_TRIGGER_BLOCK_OP_BOUND: fn(&Obj, &Player, &GameObject, Option<i32>) -> bool = |this, player, obj, click| DragonSlayer::of(this).block_op_bound(player, obj, click);
        OP_BOUND_TRIGGER_ON_OP_BOUND: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, Option<i32>) -> Later<'b, ()> = |this, player, obj, click| DragonSlayer::of(this).on_op_bound(player, obj, click);
        USE_INV_TRIGGER_BLOCK_USE_INV: fn(&Obj, &Player, Option<i32>, &Item, &Item) -> bool = |this, player, inv_index, item1, item2| DragonSlayer::of(this).block_use_inv(player, inv_index, item1, item2);
        USE_INV_TRIGGER_ON_USE_INV: for<'b> fn(&'b Obj, &'b Player, Option<i32>, &'b Item, &'b Item) -> Later<'b, ()> = |this, player, inv_index, item1, item2| DragonSlayer::of(this).on_use_inv(player, inv_index, item1, item2);
        USE_LOC_TRIGGER_BLOCK_USE_LOC: fn(&Obj, &Player, &GameObject, &Item) -> bool = |this, player, obj, item| DragonSlayer::of(this).block_use_loc(player, obj, item);
        USE_LOC_TRIGGER_ON_USE_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Item) -> Later<'b, ()> = |this, player, obj, item| DragonSlayer::of(this).on_use_loc(player, obj, item);
    }
}

impl DragonSlayer {
    pub const PORT_SARIM: i32 = 0;
    pub const CRANDOR: i32 = 1;
    pub const DWARVEN_CHEST_OPEN: i32 = 230;
    pub const DWARVEN_CHEST_CLOSED: i32 = 231;
    pub const MELZAR_CHEST_OPEN: i32 = 228;
    pub const MELZAR_CHEST_CLOSED: i32 = 229;
    pub const LUMBRIDGE_LADY_SARIM1: i32 = 224;
    pub const LUMBRIDGE_LADY_SARIM2: i32 = 225;
    pub const LUMBRIDGE_LADY_CRANDOR1: i32 = 233;
    pub const LUMBRIDGE_LADY_CRANDOR2: i32 = 234;
    pub const BOATS_LADDER: i32 = 227;
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn get_quest_id(&self) -> i32 {
        return ServerConstantsQuests::DRAGON_SLAYER;
    }
    pub fn get_quest_name(&self) -> Str {
        return s("Dragon slayer");
    }
    pub fn get_quest_points(&self) -> i32 {
        return Quest::DRAGON_SLAYER().get().reward().get_quest_points();
    }
    pub fn is_members(&self) -> bool {
        return false;
    }
    pub fn handle_reward<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            player.message(&s("Well done you have completed the dragon slayer quest"));
            let reward: QuestReward = Quest::DRAGON_SLAYER().get().reward();
            Functions::inc_qp(player, Some(reward.get_quest_points()), true);
            for xp_reward in reward.get_xp_rewards().each() {
                Functions::inc_stat(player, xp_reward.get_skill().id(), Some(xp_reward.get_base_xp()), Some(xp_reward.get_var_xp()));
            }
            player.teleport_3(410, 3481, false);
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::OZIACH.id() && player.get_quest_stage_questinterface(&self.up()) != -1;
    }
    pub fn oziach_dialogue<'a>(&'a self, player: &'a Player, n: &'a Npc, c_id: i32) -> Later<'a, ()> {
        Box::pin(async move {
            if c_id == -1 {
                match player.get_quest_stage_questinterface(&self.up()) {
                    2 => {
                        Functions::npcsay(player, n, &arr!([s("So how is thy quest going?")])).await;
                        let map: i32 = Functions::multi_3(player, n, &arr!([s("So where can I find this dragon?"), s("Where can I get an antidragon shield?")])).await;
                        if map == 0 {
                            self.oziach_dialogue(player, n, DragonSlayerOziach::FIND_DRAGON).await;
                        } else if map == 1 {
                            self.oziach_dialogue(player, n, DragonSlayerOziach::ANTIDRAGON_SHIELD).await;
                        }
                    }
                    1 => {
                        Functions::npcsay(player, n, &arr!([s("Aye tiz a fair day my friend")])).await;
                        let menu: i32 = Functions::multi_3(player, n, &arr!([s("Can you sell me some rune plate mail?"), s("I'm not your friend"), s("Yes it's a very nice day")])).await;
                        if menu == 0 {
                            Functions::npcsay(player, n, &arr!([s("Soo how does thee know I 'ave some?")])).await;
                            let sub_menu: i32 = Functions::multi_3(player, n, &arr!([s("The guildmaster of the champion guild told me"), s("I am a master detective")])).await;
                            if sub_menu == 0 {
                                Functions::npcsay(player, n, &arr!([s("Well if you're worthy of his advise"), s("You must have something going for you"), s("He has been known to let some weeklin's into his guild though"), s("I don't want just any old pumpkinmush to have this armour"), s("Jus cos they have a large amount of cash")])).await;
                                self.oziach_dialogue(player, n, DragonSlayerOziach::HERO).await;
                            } else if sub_menu == 1 {
                                Functions::npcsay(player, n, &arr!([s("well however you found out about it")])).await;
                                self.oziach_dialogue(player, n, DragonSlayerOziach::HERO).await;
                            }
                        } else if menu == 1 {
                            Functions::npcsay(player, n, &arr!([s("I'd be suprised if your anyone's friend with that sort of manners")])).await;
                        } else if menu == 2 {
                            Functions::npcsay(player, n, &arr!([s("Aye may the Gods walk by your side")])).await;
                        }
                    }
                    0 => {
                        Functions::npcsay(player, n, &arr!([s("Aye tiz a fair day my friend")])).await;
                        let menu2: i32 = Functions::multi_3(player, n, &arr!([s("I'm not your friend"), s("Yes it's a very nice day")])).await;
                        if menu2 == 0 {
                            Functions::npcsay(player, n, &arr!([s("I'd be suprised if your anyone's friend with that sort of manners")])).await;
                        } else if menu2 == 1 {
                            Functions::npcsay(player, n, &arr!([s("Aye may the Gods walk by your side")])).await;
                        }
                    }
                    _ => {}
                }
                return;
            }
            match c_id {
                DragonSlayerOziach::ANTIDRAGON_SHIELD => {
                    Functions::npcsay(player, n, &arr!([s("I believe the Duke of Lumbridge Castle may have one in his armoury")])).await;
                    let sub_menu4: i32 = Functions::multi_3(player, n, &arr!([s("So where can I find this dragon?"), s("Ok I'll try and get everything together")])).await;
                    if sub_menu4 == 0 {
                        self.oziach_dialogue(player, n, DragonSlayerOziach::FIND_DRAGON).await;
                    }
                    if sub_menu4 == 1 {
                        Functions::npcsay(player, n, &arr!([s("Fare ye well")])).await;
                    }
                }
                DragonSlayerOziach::DRAGON_FUN => {
                    Functions::npcsay(player, n, &arr!([s("Elvarg really is one of the most powerful dragons")])).await;
                    Functions::npcsay(player, n, &arr!([s("I really wouldn't recommend charging in without special equipment")])).await;
                    Functions::npcsay(player, n, &arr!([s("Her breath is the main thing to watch out for")])).await;
                    Functions::npcsay(player, n, &arr!([s("You can get fried very fast")])).await;
                    Functions::npcsay(player, n, &arr!([s("Unless you have a special flameproof antidragon shield")])).await;
                    Functions::npcsay(player, n, &arr!([s("It won't totally protect you")])).await;
                    Functions::npcsay(player, n, &arr!([s("but it should prevent some of the damage to you")])).await;
                    player.update_quest_stage_questinterface_int(&self.up(), 2);
                    let funmenu: i32 = Functions::multi_3(player, n, &arr!([s("So where can I find this dragon?"), s("Where can I get an antidragon shield?")])).await;
                    if funmenu == 0 {
                        self.oziach_dialogue(player, n, DragonSlayerOziach::FIND_DRAGON).await;
                    }
                    if funmenu == 1 {
                        self.oziach_dialogue(player, n, DragonSlayerOziach::ANTIDRAGON_SHIELD).await;
                    }
                }
                DragonSlayerOziach::HERO => {
                    Functions::npcsay(player, n, &arr!([s("This is armour fit for a hero to be sure"), s("So you'll need to prove to me that you're a hero before you can buy some")])).await;
                    let sub_menu2: i32 = Functions::multi_3(player, n, &arr!([s("So how am I meant to prove that?"), s("That's a pity, I'm not a hero")])).await;
                    if sub_menu2 == 0 {
                        self.oziach_dialogue(player, n, DragonSlayerOziach::PROVE_THAT).await;
                    }
                }
                DragonSlayerOziach::PROVE_THAT => {
                    Functions::npcsay(player, n, &arr!([s("Well if you want to prove yourself"), s("You could try and defeat Elvarg the dragon of the Isle of Crandor")])).await;
                    let sub_menu3: i32 = Functions::multi_4(player, n, false, &arr!([s("A dragon, that sounds like fun"), s("And will i need anything to defeat this dragon"), s("I may be a champion, but I don't think I'm up to dragon killing yet")])).await;
                    if sub_menu3 == 0 {
                        Functions::say_3(player, n, &arr!([s("A dragon that sounds like fun")])).await;
                        self.oziach_dialogue(player, n, DragonSlayerOziach::DRAGON_FUN).await;
                    } else if sub_menu3 == 1 {
                        Functions::say_3(player, n, &arr!([s("And will I need anything to defeat this dragon?")])).await;
                        Functions::npcsay(player, n, &arr!([s("It's funny you shoud say that")])).await;
                        self.oziach_dialogue(player, n, DragonSlayerOziach::DRAGON_FUN).await;
                    } else if sub_menu3 == 2 {
                        Functions::say_3(player, n, &arr!([s("I may be a champion, but I don't think I'm up to dragon killing yet")])).await;
                        Functions::npcsay(player, n, &arr!([s("Yes I can understand that")])).await;
                    }
                }
                DragonSlayerOziach::FIND_DRAGON => {
                    Functions::npcsay(player, n, &arr!([s("That is a problem too yes"), s("No one knows where the Isle of Crandor is located"), s("There was a map"), s("But it was torn up into three pieces"), s("Which are now scattered across Asgarnia"), s("You'll also struggle to find someone bold enough to take a ship to Crandor Island")])).await;
                    let map: i32 = Functions::multi_3(player, n, &arr!([s("Where is the first piece of map?"), s("Where is the second piece of map?"), s("Where is the third piece of map?"), s("Where can I get an antidragon shield?")])).await;
                    if map == 0 {
                        self.oziach_dialogue(player, n, DragonSlayerOziach::FIRST_PIECE).await;
                    } else if map == 1 {
                        self.oziach_dialogue(player, n, DragonSlayerOziach::SECOND_PIECE).await;
                    } else if map == 2 {
                        self.oziach_dialogue(player, n, DragonSlayerOziach::THIRD_PIECE).await;
                    } else if map == 3 {
                        self.oziach_dialogue(player, n, DragonSlayerOziach::ANTIDRAGON_SHIELD).await;
                    }
                }
                DragonSlayerOziach::FIRST_PIECE => {
                    Functions::npcsay(player, n, &arr!([s("deep in a strange building known as Melzar's maze")])).await;
                    Functions::npcsay(player, n, &arr!([s("Located north west of Rimmington")])).await;
                    if !player.get_carried_items().has_catalog_id_2(ItemId::MAZE_KEY.id(), &Optional::of(&Some(false))) {
                        Functions::npcsay(player, n, &arr!([s("You will need this to get in")])).await;
                        Functions::npcsay(player, n, &arr!([s("This is the key to the front entrance to the maze")])).await;
                        Functions::mes(&arr!([s("Oziach hands you a key")]));
                        Functions::delay_1(3).await;
                        Functions::give(player, ItemId::MAZE_KEY.id(), 1);
                    }
                    let menu: i32 = Functions::multi_3(player, n, &arr!([s("Where can I get an antidragon shield?"), s("Where is the second piece of map?"), s("Where is the third piece of map?"), s("Ok I'll try and get everything together")])).await;
                    if menu == 0 {
                        self.oziach_dialogue(player, n, DragonSlayerOziach::ANTIDRAGON_SHIELD).await;
                    } else if menu == 1 {
                        self.oziach_dialogue(player, n, DragonSlayerOziach::SECOND_PIECE).await;
                    } else if menu == 2 {
                        self.oziach_dialogue(player, n, DragonSlayerOziach::THIRD_PIECE).await;
                    } else if menu == 3 {
                        Functions::npcsay(player, n, &arr!([s("Fare ye well")])).await;
                    }
                }
                DragonSlayerOziach::SECOND_PIECE => {
                    Functions::npcsay(player, n, &arr!([s("You will need to talk to the oracle on the ice mountain")])).await;
                    let menu2: i32 = Functions::multi_3(player, n, &arr!([s("Where can I get an antidragon shield?"), s("Where is the first piece of map?"), s("Where is the third piece of map?"), s("Ok I'll try and get everything together")])).await;
                    if menu2 == 0 {
                        self.oziach_dialogue(player, n, DragonSlayerOziach::ANTIDRAGON_SHIELD).await;
                    } else if menu2 == 1 {
                        self.oziach_dialogue(player, n, DragonSlayerOziach::FIRST_PIECE).await;
                    } else if menu2 == 2 {
                        self.oziach_dialogue(player, n, DragonSlayerOziach::THIRD_PIECE).await;
                    } else if menu2 == 3 {
                        Functions::npcsay(player, n, &arr!([s("Fare ye well")])).await;
                    }
                }
                DragonSlayerOziach::THIRD_PIECE => {
                    Functions::npcsay(player, n, &arr!([s("That was stolen by one of the goblins from the goblin village")])).await;
                    let menu3: i32 = Functions::multi_3(player, n, &arr!([s("Where can I get an antidragon shield?"), s("Where is the first piece of map?"), s("Where is the second piece of map?"), s("Ok I'll try and get everything together")])).await;
                    if menu3 == 0 {
                        self.oziach_dialogue(player, n, DragonSlayerOziach::ANTIDRAGON_SHIELD).await;
                    } else if menu3 == 1 {
                        self.oziach_dialogue(player, n, DragonSlayerOziach::FIRST_PIECE).await;
                    } else if menu3 == 2 {
                        self.oziach_dialogue(player, n, DragonSlayerOziach::SECOND_PIECE).await;
                    } else if menu3 == 3 {
                        Functions::npcsay(player, n, &arr!([s("Fare ye well")])).await;
                    }
                }
                _ => {}
            }
        })
    }
    pub fn block_op_loc(&self, player: &Player, obj: &GameObject, command: &Str) -> bool {
        return obj.get_y() == 643 && (obj.get_id() == DragonSlayer::LUMBRIDGE_LADY_SARIM1 || obj.get_id() == DragonSlayer::LUMBRIDGE_LADY_SARIM2) || obj.get_y() == 641 && (obj.get_id() == DragonSlayer::LUMBRIDGE_LADY_CRANDOR1 || obj.get_id() == DragonSlayer::LUMBRIDGE_LADY_CRANDOR2) || obj.get_id() == DragonSlayer::BOATS_LADDER || ((obj.get_y() == 3458 || obj.get_y() == 3331) && (obj.get_id() == DragonSlayer::MELZAR_CHEST_OPEN || obj.get_id() == DragonSlayer::MELZAR_CHEST_CLOSED) || (obj.get_id() == DragonSlayer::DWARVEN_CHEST_OPEN || obj.get_id() == DragonSlayer::DWARVEN_CHEST_CLOSED));
    }
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            match obj.get_id() {
                DragonSlayer::DWARVEN_CHEST_OPEN | DragonSlayer::DWARVEN_CHEST_CLOSED => {
                    if command.equals_ignore_case(&s("open")) {
                        Functions::open_generic_object(obj, player, DragonSlayer::DWARVEN_CHEST_OPEN, &arr!([s("You open the chest")]));
                    } else if command.equals_ignore_case(&s("close")) {
                        Functions::close_generic_object(obj, player, DragonSlayer::DWARVEN_CHEST_CLOSED, &arr!([s("You close the chest")]));
                    } else {
                        if !player.get_carried_items().has_catalog_id_2(ItemId::MAP_PIECE_3.id(), &Optional::<Option<bool>>::empty()) && player.get_quest_stage(ServerConstantsQuests::DRAGON_SLAYER) == 2 && player.get_cache().has_key(&s("dwarven_unlocked")) {
                            Functions::give(player, ItemId::MAP_PIECE_3.id(), 1);
                            player.message(&s("You find a piece of map in the chest"));
                            player.get_cache().remove(&s("dwarven_unlocked"));
                        } else {
                            player.message(&s("You find nothing in the chest"));
                        }
                    }
                }
                DragonSlayer::MELZAR_CHEST_OPEN | DragonSlayer::MELZAR_CHEST_CLOSED => {
                    if command.equals_ignore_case(&s("open")) {
                        Functions::open_generic_object(obj, player, DragonSlayer::MELZAR_CHEST_OPEN, &arr!([s("You open the chest")]));
                    } else if command.equals_ignore_case(&s("close")) {
                        Functions::close_generic_object(obj, player, DragonSlayer::MELZAR_CHEST_CLOSED, &arr!([s("You close the chest")]));
                    } else {
                        if !player.get_carried_items().has_catalog_id_2(ItemId::MAP_PIECE_2.id(), &Optional::<Option<bool>>::empty()) && player.get_quest_stage(ServerConstantsQuests::DRAGON_SLAYER) == 2 && player.get_cache().has_key(&s("melzar_unlocked")) {
                            Functions::give(player, ItemId::MAP_PIECE_2.id(), 1);
                            player.message(&s("You find a piece of map in the chest"));
                            player.get_cache().remove(&s("melzar_unlocked"));
                        } else {
                            player.message(&s("You find nothing in the chest"));
                        }
                    }
                }
                DragonSlayer::LUMBRIDGE_LADY_SARIM1 | DragonSlayer::LUMBRIDGE_LADY_SARIM2 => {
                    if player.get_cache().has_key(&s("owns_ship")) {
                        player.get_cache().set(&s("lumb_lady"), DragonSlayer::PORT_SARIM);
                        if !player.get_cache().has_key(&s("ship_fixed")) && !player.get_cache().has_key(&s("ned_hired")) || player.get_cache().has_key(&s("crandor_shortcut")) {
                            player.teleport_3(259, 3472, false);
                        } else if player.get_cache().has_key(&s("ship_fixed")) && !player.get_cache().has_key(&s("ned_hired")) {
                            player.teleport_3(259, 3493, false);
                        } else if !player.get_cache().has_key(&s("ship_fixed")) && player.get_cache().has_key(&s("ned_hired")) {
                            player.teleport_3(281, 3472, false);
                        } else if player.get_cache().has_key(&s("ship_fixed")) && player.get_cache().has_key(&s("ned_hired")) {
                            player.teleport_3(281, 3493, false);
                        }
                    } else {
                        let klarense: Npc = Functions::ifnearvisnpc(player, NpcId::KLARENSE.id(), 15);
                        if !klarense.is_null() {
                            klarense.initialize_talk_script(player);
                        } else {
                            player.message(&s("You must talk to the owner about this."));
                        }
                    }
                }
                DragonSlayer::BOATS_LADDER => {
                    if player.get_cache().has_key(&s("lumb_lady")) && player.get_cache().get_int(&s("lumb_lady")) == DragonSlayer::CRANDOR {
                        player.teleport_3(409, 638, false);
                    } else {
                        player.teleport_3(259, 641, false);
                    }
                    player.message(&s("You leave the ship"));
                }
                DragonSlayer::LUMBRIDGE_LADY_CRANDOR1 | DragonSlayer::LUMBRIDGE_LADY_CRANDOR2 => {
                    player.get_cache().set(&s("lumb_lady"), DragonSlayer::CRANDOR);
                    if player.get_cache().has_key(&s("crandor_shortcut")) {
                        player.teleport_3(259, 3472, false);
                    } else {
                        player.teleport_3(281, 3472, false);
                    }
                }
                _ => {}
            }
        })
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::OZIACH.id() {
                self.oziach_dialogue(player, n, -1).await;
            }
        })
    }
    pub fn on_kill_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::WORMBRAIN.id() {
                player.get_world().register_item(&GroundItem::new_6(&player.get_world(), ItemId::MAP_PIECE_1.id(), n.get_x(), n.get_y(), 1, player));
            }
            if n.get_id() == NpcId::DRAGON.id() && player.get_quest_stage_questinterface(&self.up()) == 3 {
                player.send_quest_complete(self.get_quest_id()).await;
            }
        })
    }
    pub fn block_kill_npc(&self, player: &Player, npc: &Npc) -> bool {
        return DataConversions::in_array(&arr!([NpcId::WORMBRAIN.id(), NpcId::RAT_WMAZEKEY.id(), NpcId::GHOST_WMAZEKEY.id(), NpcId::SKELETON_WMAZEKEY.id(), NpcId::ZOMBIE_WMAZEKEY.id(), NpcId::MELZAR_THE_MAD.id(), NpcId::LESSER_DEMON_WMAZEKEY.id(), NpcId::DRAGON.id()]), npc.get_id());
    }
    pub fn block_op_bound(&self, player: &Player, obj: &GameObject, click: Option<i32>) -> bool {
        return obj.get_id() == 57 || obj.get_id() == 58 || obj.get_id() == 59 || obj.get_id() == 60;
    }
    pub fn on_op_bound<'a>(&'a self, player: &'a Player, obj: &'a GameObject, click: Option<i32>) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == 57 {
                if player.get_x() >= 259 && player.get_carried_items().has_catalog_id_2(ItemId::WIZARDS_MIND_BOMB.id(), &Optional::of(&Some(false))) && player.get_carried_items().has_catalog_id_2(ItemId::SILK.id(), &Optional::of(&Some(false))) && player.get_carried_items().has_catalog_id_2(ItemId::LOBSTER_POT.id(), &Optional::of(&Some(false))) && player.get_carried_items().has_catalog_id_2(ItemId::UNFIRED_BOWL.id(), &Optional::of(&Some(false))) {
                    let location: Point = Point::location(player.get_x(), player.get_y());
                    Functions::do_door(obj, player);
                    if !player.get_location().obj().equals(&location.obj()) {
                        player.get_carried_items().remove(&Item::new(ItemId::WIZARDS_MIND_BOMB.id()));
                        player.get_carried_items().remove(&Item::new(ItemId::SILK.id()));
                        player.get_carried_items().remove(&Item::new(ItemId::LOBSTER_POT.id()));
                        player.get_carried_items().remove(&Item::new(ItemId::UNFIRED_BOWL.id()));
                        player.get_cache().store(&s("dwarven_unlocked"), Some(true));
                    }
                } else if player.get_x() <= 258 {
                    Functions::do_door(obj, player);
                } else {
                    player.message(&s("the door is locked"));
                }
            } else if obj.get_id() == 58 {
                if player.get_y() <= 3517 {
                    player.message(&s("You just went through a secret door"));
                    if !player.get_cache().has_key(&s("crandor_shortcut")) {
                        player.message(&s("You remember where the door is for future use"));
                        player.get_cache().store(&s("crandor_shortcut"), Some(true));
                    }
                    Functions::do_door_3(obj, player, 11);
                } else {
                    if player.get_cache().has_key(&s("crandor_shortcut")) {
                        player.message(&s("You just went through a secret door"));
                        Functions::do_door_3(obj, player, 11);
                    } else {
                        player.message(&s("nothing interesting happens"));
                    }
                }
            } else if obj.get_id() == 59 {
                if player.get_quest_stage_questinterface(&self.up()) == 3 || player.get_x() >= 414 {
                    Functions::do_door(obj, player);
                } else {
                    player.player_server_message(MessageType::QUEST, &s("the door is locked"));
                }
            } else if obj.get_id() == 60 {
                player.message(&s("Nothing interesting happens"));
            }
        })
    }
    pub fn block_use_inv(&self, player: &Player, inv_index: Option<i32>, item1: &Item, item2: &Item) -> bool {
        return DataConversions::in_array(&arr!([ItemId::MAP_PIECE_1.id(), ItemId::MAP_PIECE_2.id(), ItemId::MAP_PIECE_3.id()]), item1.get_catalog_id()) && DataConversions::in_array(&arr!([ItemId::MAP_PIECE_1.id(), ItemId::MAP_PIECE_2.id(), ItemId::MAP_PIECE_3.id()]), item2.get_catalog_id());
    }
    pub fn on_use_inv<'a>(&'a self, player: &'a Player, inv_index: Option<i32>, item1: &'a Item, item2: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if DataConversions::in_array(&arr!([ItemId::MAP_PIECE_1.id(), ItemId::MAP_PIECE_2.id(), ItemId::MAP_PIECE_3.id()]), item1.get_catalog_id()) && DataConversions::in_array(&arr!([ItemId::MAP_PIECE_1.id(), ItemId::MAP_PIECE_2.id(), ItemId::MAP_PIECE_3.id()]), item2.get_catalog_id()) {
                if player.get_carried_items().has_catalog_id_2(ItemId::MAP_PIECE_1.id(), &Optional::of(&Some(false))) && player.get_carried_items().has_catalog_id_2(ItemId::MAP_PIECE_2.id(), &Optional::of(&Some(false))) && player.get_carried_items().has_catalog_id_2(ItemId::MAP_PIECE_3.id(), &Optional::of(&Some(false))) {
                    player.get_carried_items().remove(&Item::new(ItemId::MAP_PIECE_1.id()));
                    player.get_carried_items().remove(&Item::new(ItemId::MAP_PIECE_2.id()));
                    player.get_carried_items().remove(&Item::new(ItemId::MAP_PIECE_3.id()));
                    Functions::give(player, ItemId::MAP.id(), 1);
                }
            }
        })
    }
    pub fn block_use_loc(&self, player: &Player, obj: &GameObject, item: &Item) -> bool {
        return obj.get_id() == 226 || obj.get_id() == 232;
    }
    pub fn on_use_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if (obj.get_id() == 226 || obj.get_id() == 232) && item.get_catalog_id() == ItemId::PLANK.id() {
                if player.get_cache().has_key(&s("lumb_lady")) && player.get_cache().get_int(&s("lumb_lady")) == DragonSlayer::CRANDOR {
                    player.message(&s("The ship doesn't seem easily repairable at the moment"));
                } else {
                    if player.get_cache().has_key(&s("crandor_shortcut")) {
                        player.message(&s("You don't need to mess about with broken ships"));
                        player.message(&s("Now you have found that secret passage from Karamja"));
                    } else if !player.get_cache().has_key(&s("ship_repair")) && Functions::ifheld_3(player, ItemId::NAILS.id(), 4) && player.get_carried_items().has_catalog_id_2(ItemId::PLANK.id(), &Optional::of(&Some(false))) {
                        player.message(&s("You hammer the plank over the hole"));
                        player.message(&s("You still need more planks to close the hole completely"));
                        player.get_carried_items().remove(&Item::new_int_int(ItemId::NAILS.id(), 4));
                        player.get_carried_items().remove(&Item::new(ItemId::PLANK.id()));
                        player.get_cache().set(&s("ship_repair"), 1);
                    } else if Functions::ifheld_3(player, ItemId::NAILS.id(), 4) && player.get_carried_items().has_catalog_id_2(ItemId::PLANK.id(), &Optional::of(&Some(false))) {
                        let planks_added: i32 = player.get_cache().get_int(&s("ship_repair"));
                        player.message(&s("You hammer the plank over the hole"));
                        player.get_carried_items().remove(&Item::new_int_int(ItemId::NAILS.id(), 4));
                        player.get_carried_items().remove(&Item::new(ItemId::PLANK.id()));
                        if planks_added + 1 == 3 {
                            player.get_cache().remove(&s("ship_repair"));
                            player.get_cache().store(&s("ship_fixed"), Some(true));
                            player.message(&s("You board up the hole in the ship"));
                            player.teleport_3(281, 3493, false);
                        } else {
                            player.get_cache().set(&s("ship_repair"), planks_added + 1);
                            player.message(&s("You still need more planks to close the hole completely"));
                        }
                    } else if !Functions::ifheld_3(player, ItemId::NAILS.id(), 4) {
                        player.message(&s("You need 4 steel nails to attach the plank with"));
                    } else if !player.get_carried_items().has_catalog_id_2(ItemId::HAMMER.id(), &Optional::of(&Some(false))) {
                        player.message(&s("You need a hammer to hammer the nails in with"));
                    } else {
                        player.message(&s("Nothing interesting happens"));
                    }
                }
            } else if obj.get_id() == 226 || obj.get_id() == 232 {
                player.message(&s("Nothing interesting happens"));
            }
        })
    }
}

class! {
    pub DragonSlayerOziach(DragonSlayerOziachFields): Obj, "com.openrsc.server.plugins.authentic.quests.free.DragonSlayer$Oziach" [] {
        outer: DragonSlayer,
    }
    methods {
    }
}

impl DragonSlayerOziach {
    pub const THIRD_PIECE: i32 = 9;
    pub const SECOND_PIECE: i32 = 8;
    pub const FIRST_PIECE: i32 = 7;
    pub const DRAGON_FUN: i32 = 6;
    pub const ANTIDRAGON_SHIELD: i32 = 5;
    pub const FIND_DRAGON: i32 = 4;
    pub const WHAT_NEED: i32 = 3;
    pub const NOT_HERO: i32 = 2;
    pub const PROVE_THAT: i32 = 1;
    pub const HERO: i32 = 0;
    pub fn new(outer: &DragonSlayer) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.init();
        this
    }
    pub fn init(&self) {
    }
}
