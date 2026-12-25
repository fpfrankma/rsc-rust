// Translated from com.openrsc.server.plugins.authentic.npcs.lumbridge.DukeOfLumbridge by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub DukeOfLumbridge(DukeOfLumbridgeFields): Obj, "com.openrsc.server.plugins.authentic.npcs.lumbridge.DukeOfLumbridge" [TalkNpcTrigger] {
    }
    methods {
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| DukeOfLumbridge::of(this).on_talk_npc(player, n);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| DukeOfLumbridge::of(this).block_talk_npc(player, n);
    }
}

impl DukeOfLumbridge {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::npcsay(player, n, &arr!([s("Greetings welcome to my castle")])).await;
            let menu: List<Str> = List::<Str>::new();
            let quests: Str = s("Have you any quests for me?");
            let money: Str = s("Where can I find money?");
            let rune_mysteries: Str = s("Rune mysteries");
            let anti_dragon_breath_shield: Str = s("I seek a shield that will protect me from dragon breath");
            let mut christmas: Str = s("");
            menu.add(&quests);
            menu.add(&money);
            if player.get_quest_stage(ServerConstantsQuests::DRAGON_SLAYER) >= 2 || player.get_quest_stage(ServerConstantsQuests::DRAGON_SLAYER) < 0 && !player.get_carried_items().has_catalog_id_2(ItemId::ANTI_DRAGON_BREATH_SHIELD.id(), &Optional::<Option<bool>>::empty()) {
                menu.insert(0, &anti_dragon_breath_shield);
            }
            let choice: i32 = Functions::multi_4(player, n, false, &menu.to_array()).await;
            if choice == -1 {
                return;
            } else if menu.get(choice).equals(&anti_dragon_breath_shield) {
                Functions::say_3(player, n, &arr!([s("I seek a shield that will protect me from dragon's breath")])).await;
                Functions::npcsay(player, n, &arr!([s("A knight going on a dragon quest hmm?"), s("A most worthy cause"), s("Guard this well my friend")])).await;
                Functions::mes(&arr!([s("The duke hands you a shield")]));
                Functions::delay_1(3).await;
                Functions::give(player, ItemId::ANTI_DRAGON_BREATH_SHIELD.id(), 1);
            } else if menu.get(choice).equals(&quests) {
                Functions::say_3(player, n, &arr!([s("Have you any quests for me?")])).await;
                Functions::npcsay(player, n, &arr!([s("All is well for me")])).await;
                return;
            } else if menu.get(choice).equals(&money) {
                Functions::say_3(player, n, &arr!([s("Where can I find money?")])).await;
                Functions::npcsay(player, n, &arr!([s("I've heard the blacksmiths are prosperous amoung the peasantry")])).await;
                Functions::npcsay(player, n, &arr!([s("Maybe you could try your hand at that")])).await;
            } else if menu.get(choice).equals(&rune_mysteries) {
            } else if menu.get(choice).equals(&christmas) {
            }
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::DUKE_OF_LUMBRIDGE.id();
    }
}
