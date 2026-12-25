// Translated from com.openrsc.server.plugins.authentic.quests.free.VampireSlayer by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub VampireSlayer(VampireSlayerFields): Obj, "com.openrsc.server.plugins.authentic.quests.free.VampireSlayer" [QuestInterface, TalkNpcTrigger, OpLocTrigger, KillNpcTrigger, AttackNpcTrigger] {
    }
    methods {
        QUEST_INTERFACE_GET_QUEST_ID: fn(&Obj) -> i32 = |this| VampireSlayer::of(this).get_quest_id();
        QUEST_INTERFACE_GET_QUEST_NAME: fn(&Obj) -> Str = |this| VampireSlayer::of(this).get_quest_name();
        QUEST_INTERFACE_GET_QUEST_POINTS: fn(&Obj) -> i32 = |this| VampireSlayer::of(this).get_quest_points();
        QUEST_INTERFACE_IS_MEMBERS: fn(&Obj) -> bool = |this| VampireSlayer::of(this).is_members();
        QUEST_INTERFACE_HANDLE_REWARD: for<'b> fn(&'b Obj, &'b Player) -> Later<'b, ()> = |this, player| VampireSlayer::of(this).handle_reward(player);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, npc| VampireSlayer::of(this).on_talk_npc(player, npc);
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, player, obj, command| VampireSlayer::of(this).on_op_loc(player, obj, command);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, npc| VampireSlayer::of(this).block_talk_npc(player, npc);
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, player, obj, command| VampireSlayer::of(this).block_op_loc(player, obj, command);
        KILL_NPC_TRIGGER_BLOCK_KILL_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, npc| VampireSlayer::of(this).block_kill_npc(player, npc);
        KILL_NPC_TRIGGER_ON_KILL_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, npc| VampireSlayer::of(this).on_kill_npc(player, npc);
        ATTACK_NPC_TRIGGER_ON_ATTACK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, affected_mob| VampireSlayer::of(this).on_attack_npc(player, affected_mob);
        ATTACK_NPC_TRIGGER_BLOCK_ATTACK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, npc| VampireSlayer::of(this).block_attack_npc(player, npc);
    }
}

impl VampireSlayer {
    pub const COUNT_DRAYNOR_COFFIN_OPEN: i32 = 136;
    pub const COUNT_DRAYNOR_COFFIN_CLOSED: i32 = 135;
    pub const GARLIC_CUPBOARD_OPEN: i32 = 141;
    pub const GARLIC_CUPBOARD_CLOSED: i32 = 140;
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn get_quest_id(&self) -> i32 {
        return ServerConstantsQuests::VAMPIRE_SLAYER;
    }
    pub fn get_quest_name(&self) -> Str {
        return s("Vampire slayer");
    }
    pub fn get_quest_points(&self) -> i32 {
        return Quest::VAMPIRE_SLAYER().get().reward().get_quest_points();
    }
    pub fn is_members(&self) -> bool {
        return false;
    }
    pub fn handle_reward<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            player.message(&s("Well done you have completed the vampire slayer quest"));
            let reward: QuestReward = Quest::VAMPIRE_SLAYER().get().reward();
            for xp_reward in reward.get_xp_rewards().each() {
                Functions::inc_stat(player, xp_reward.get_skill().id(), Some(xp_reward.get_base_xp()), Some(xp_reward.get_var_xp()));
            }
            Functions::inc_qp(player, Some(reward.get_quest_points()), true);
        })
    }
    pub fn morgan_dialogue<'a>(&'a self, player: &'a Player, npc: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            match player.get_quest_stage_questinterface(&self.up()) {
                0 => {
                    Functions::npcsay(player, npc, &arr!([s("Please please help us, bold hero")])).await;
                    Functions::say_3(player, npc, &arr!([s("What's the problem?")])).await;
                    Functions::npcsay(player, npc, &arr!([s("Our little village has been dreadfully ravaged by an evil vampire"), s("There's hardly any of us left"), s("We need someone to get rid of him once and for good")])).await;
                    let choice: i32 = Functions::multi_3(player, npc, &arr!([s("No. vampires are scary"), s("Ok I'm up for an adventure"), s("I tried fighting him. He wouldn't die")])).await;
                    if choice == 0 {
                        Functions::npcsay(player, npc, &arr!([s("I don't blame you")])).await;
                    } else if choice == 1 {
                        Functions::npcsay(player, npc, &arr!([s("I think first you should seek help"), s("I have a friend who is a retired vampire hunter"), s("Called Dr Harlow"), s("He may be able to give you some tips"), s("He can normally be found in the Jolly boar inn these days"), s("He's a bit of an old soak"), s("Mention his old friend Morgan"), s("I'm sure he wouldn't want me to be killed by a vampire")])).await;
                        Functions::say_3(player, npc, &arr!([s("I'll look him up then")])).await;
                        player.update_quest_stage(self.get_quest_id(), 1);
                    } else if choice == 2 {
                        Functions::npcsay(player, npc, &arr!([s("Maybe you're not going about it right"), s("I think first you should seek help"), s("I have a friend who is a retired vampire hunter"), s("Called Dr Harlow"), s("He may be able to give you some tips"), s("He can normally be found in the Jolly boar inn these days"), s("He's a bit of an old soak"), s("Mention his old friend Morgan"), s("I'm sure he wouldn't want me to be killed by a vampire")])).await;
                        Functions::say_3(player, npc, &arr!([s("I'll look him up then")])).await;
                        player.update_quest_stage(self.get_quest_id(), 1);
                    }
                }
                1 | 2 => {
                    Functions::npcsay(player, npc, &arr!([s("How are you doing with your quest?")])).await;
                    Functions::say_3(player, npc, &arr!([s("I'm working on it still")])).await;
                    Functions::npcsay(player, npc, &arr!([s("Please hurry"), s("Every day we live in fear of lives"), s("That we will be the vampires next victim")])).await;
                }
                -1 => {
                    Functions::npcsay(player, npc, &arr!([s("How are you doing with your quest?")])).await;
                    Functions::say_3(player, npc, &arr!([s("I have slain the foul creature")])).await;
                    Functions::npcsay(player, npc, &arr!([s("Thank you, thank you"), s("You will always be a hero in our village")])).await;
                }
                _ => {}
            }
        })
    }
    pub fn harlow_dialogue<'a>(&'a self, player: &'a Player, npc: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            match player.get_quest_stage_questinterface(&self.up()) {
                -1 | 0 | 1 | 2 => {
                    let mut options: Array<Str> = null();
                    Functions::npcsay(player, npc, &arr!([s("Buy me a drrink pleassh")])).await;
                    if !player.get_carried_items().has_catalog_id_2(ItemId::STAKE.id(), &Optional::<Option<bool>>::empty()) && player.get_quest_stage(ServerConstantsQuests::VAMPIRE_SLAYER) != -1 {
                        options = arr!([s("No you've had enough"), s("Ok mate"), s("Morgan needs your help")]);
                    } else {
                        options = arr!([s("No you've had enough"), s("Ok mate")]);
                    }
                    let choice: i32 = Functions::multi_3(player, npc, &options).await;
                    if choice == 0 {
                    } else if choice == 1 {
                        if player.get_carried_items().has_catalog_id(ItemId::BEER.id()) {
                            player.message(&s("You give a beer to Dr Harlow"));
                            player.get_carried_items().remove(&Item::new(ItemId::BEER.id()));
                            Functions::npcsay(player, npc, &arr!([s("Cheersh matey")])).await;
                        } else {
                            Functions::say_3(player, npc, &arr!([s("I'll just go and buy one")])).await;
                        }
                    } else if choice == 2 {
                        Functions::npcsay(player, npc, &arr!([s("Morgan you shhay?")])).await;
                        Functions::say_3(player, npc, &arr!([s("His village is being terrorised by a vampire"), s("He wanted me to ask you how i should go about stopping it")])).await;
                        Functions::npcsay(player, npc, &arr!([s("Buy me a beer then i'll teash you what you need to know")])).await;
                        let choice2: i32 = Functions::multi_3(player, npc, &arr!([s("Ok mate"), s("But this is your friend Morgan we're talking about")])).await;
                        if choice2 == 0 {
                            if player.get_carried_items().has_catalog_id(ItemId::BEER.id()) {
                                player.message(&s("You give a beer to Dr Harlow"));
                                Functions::npcsay(player, npc, &arr!([s("Cheersh matey")])).await;
                                player.get_carried_items().remove(&Item::new(ItemId::BEER.id()));
                                Functions::say_3(player, npc, &arr!([s("So tell me how to kill vampires then")])).await;
                                Functions::npcsay(player, npc, &arr!([s("Yesh yesh vampires I was very good at killing em once")])).await;
                                player.message(&s("Dr Harlow appears to sober up slightly"));
                                Functions::npcsay(player, npc, &arr!([s("Well you're gonna to kill it with a stake"), s("Otherwishe he'll just regenerate"), s("Yes your killing blow must be done with a stake"), s("I jusht happen to have one on me")])).await;
                                player.message(&s("Dr Harlow hands you a stake"));
                                player.get_carried_items().get_inventory().add(&Item::new(ItemId::STAKE.id()));
                                Functions::npcsay(player, npc, &arr!([s("You'll need a hammer to hand to drive it in properly as well"), s("One last thing"), s("It's wise to carry garlic with you"), s("Vampires are weakened somewhat if they can smell garlic"), s("Dunno where you'd find that though"), s("Remember even then a vampire is a dangeroush foe")])).await;
                                Functions::say_3(player, npc, &arr!([s("Thank you very much")])).await;
                                player.update_quest_stage(self.get_quest_id(), 2);
                            } else {
                                Functions::say_3(player, npc, &arr!([s("I'll just go and buy one")])).await;
                            }
                        } else if choice2 == 1 {
                            Functions::npcsay(player, npc, &arr!([s("Buy ush a drink anyway")])).await;
                        }
                    }
                }
                _ => {}
            }
        })
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, npc: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if npc.get_id() == NpcId::MORGAN.id() {
                self.morgan_dialogue(player, npc).await;
            } else if npc.get_id() == NpcId::DR_HARLOW.id() {
                self.harlow_dialogue(player, npc).await;
            }
        })
    }
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if (obj.get_id() == VampireSlayer::COUNT_DRAYNOR_COFFIN_OPEN || obj.get_id() == VampireSlayer::COUNT_DRAYNOR_COFFIN_CLOSED) && obj.get_y() == 3380 {
                if command.equals_ignore_case(&s("open")) {
                    Functions::open_generic_object(obj, player, VampireSlayer::COUNT_DRAYNOR_COFFIN_OPEN, &arr!([s("You open the coffin")]));
                    if player.get_quest_stage_questinterface(&self.up()) >= 0 {
                        self.spawn_vampire(player);
                    }
                } else if command.equals_ignore_case(&s("close")) {
                    Functions::close_generic_object(obj, player, VampireSlayer::COUNT_DRAYNOR_COFFIN_CLOSED, &arr!([s("You close the coffin")]));
                } else {
                    if player.get_quest_stage_questinterface(&self.up()) == -1 {
                        player.message(&s("There's a pillow in here"));
                        return;
                    } else {
                        self.spawn_vampire(player);
                    }
                }
            } else if (obj.get_id() == VampireSlayer::GARLIC_CUPBOARD_OPEN || obj.get_id() == VampireSlayer::GARLIC_CUPBOARD_CLOSED) && obj.get_y() == 1562 {
                if command.equals_ignore_case(&s("open")) {
                    Functions::open_cupboard(obj, player, VampireSlayer::GARLIC_CUPBOARD_OPEN);
                } else if command.equals_ignore_case(&s("close")) {
                    Functions::close_cupboard(obj, player, VampireSlayer::GARLIC_CUPBOARD_CLOSED);
                } else {
                    player.message(&s("You search the cupboard"));
                    if !player.get_carried_items().has_catalog_id(ItemId::GARLIC.id()) {
                        player.message(&s("You find a clove of garlic that you take"));
                        player.get_carried_items().get_inventory().add(&Item::new(ItemId::GARLIC.id()));
                    } else {
                        player.message(&s("The cupboard is empty"));
                    }
                }
                return;
            }
        })
    }
    pub fn spawn_vampire(&self, player: &Player) {
        let spawned_vampire: Npc = Functions::ifnearvisnpc(player, NpcId::COUNT_DRAYNOR.id(), 15);
        if !spawned_vampire.is_null() {
            return;
        }
        let vampire: Npc = Functions::addnpc(&player.get_world(), NpcId::COUNT_DRAYNOR.id(), 205, 3382);
        if vampire.is_null() {
            return;
        }
        player.message(&s("A vampire jumps out of the coffin"));
    }
    pub fn block_talk_npc(&self, player: &Player, npc: &Npc) -> bool {
        return npc.get_id() == NpcId::MORGAN.id() || npc.get_id() == NpcId::DR_HARLOW.id();
    }
    pub fn block_op_loc(&self, player: &Player, obj: &GameObject, command: &Str) -> bool {
        return (obj.get_id() == VampireSlayer::COUNT_DRAYNOR_COFFIN_OPEN || obj.get_id() == VampireSlayer::COUNT_DRAYNOR_COFFIN_CLOSED) && obj.get_y() == 3380 || (obj.get_id() == VampireSlayer::GARLIC_CUPBOARD_OPEN || obj.get_id() == VampireSlayer::GARLIC_CUPBOARD_CLOSED) && obj.get_y() == 1562;
    }
    pub fn block_kill_npc(&self, player: &Player, npc: &Npc) -> bool {
        return npc.get_id() == NpcId::COUNT_DRAYNOR.id();
    }
    pub fn on_kill_npc<'a>(&'a self, player: &'a Player, npc: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if npc.get_id() == NpcId::COUNT_DRAYNOR.id() {
                if player.get_carried_items().get_equipment().has_equipped(ItemId::STAKE.id()) && player.get_carried_items().has_catalog_id(ItemId::HAMMER.id()) {
                    let mut item: Item = player.get_carried_items().get_inventory().get(player.get_carried_items().get_inventory().get_last_index_by_id_2(ItemId::STAKE.id(), &Optional::of(&Some(false))));
                    if item.is_null() {
                        item = player.get_carried_items().get_equipment().get(player.get_carried_items().get_equipment().search_equipment_for_item(ItemId::STAKE.id()));
                    }
                    if item.is_null() {
                        Mob::f(npc).killed.set(false);
                        return;
                    }
                    player.get_carried_items().remove(&item);
                    player.message(&s("You hammer the stake in to the vampires chest!"));
                    player.get_world().register_item(&GroundItem::new_6(&player.get_world(), ItemId::BONES.id(), npc.get_x(), npc.get_y(), 1, player));
                    npc.remove();
                    if player.get_quest_stage_questinterface(&self.up()) == 2 {
                        player.send_quest_complete(ServerConstantsQuests::VAMPIRE_SLAYER).await;
                    }
                } else {
                    npc.get_skills().set_level(Skill::HITS().get().id().unwrap(), 20);
                    player.message(&s("The vampire seems to regenerate"));
                    Mob::f(npc).killed.set(false);
                }
            }
        })
    }
    pub fn on_attack_npc<'a>(&'a self, player: &'a Player, affected_mob: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if affected_mob.get_id() == NpcId::COUNT_DRAYNOR.id() {
                if player.get_carried_items().has_catalog_id(ItemId::GARLIC.id()) {
                    player.message(&s("The vampire appears to weaken"));
                    let affected_stats: Array<i32> = arr!([Skill::ATTACK().get().id().unwrap(), Skill::STRENGTH().get().id().unwrap(), Skill::DEFENSE().get().id().unwrap()]);
                    let mut factor: f64 = 0.1;
                    for stat in affected_stats.each() {
                        let max_stat: i32 = affected_mob.get_skills().get_max_stat(stat);
                        if affected_mob.get_skills().get_level(stat) == max_stat {
                            if stat == Skill::DEFENSE().get().id().unwrap() {
                                factor = 0.4;
                            }
                            let new_stat: i32 = max_stat - (((max_stat as f64) * factor) as i32);
                            affected_mob.get_skills().set_level(stat, new_stat);
                        }
                    }
                    if affected_mob.get_skills().get_level(Skill::HITS().get().id().unwrap()) >= 34 {
                        affected_mob.damage(10);
                    }
                }
                player.start_combat(affected_mob);
            }
        })
    }
    pub fn block_attack_npc(&self, player: &Player, npc: &Npc) -> bool {
        return npc.get_id() == NpcId::COUNT_DRAYNOR.id();
    }
}
