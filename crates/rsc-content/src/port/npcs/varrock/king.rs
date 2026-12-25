// Translated from com.openrsc.server.plugins.authentic.npcs.varrock.King by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub King(KingFields): Obj, "com.openrsc.server.plugins.authentic.npcs.varrock.King" [TalkNpcTrigger] {
    }
    methods {
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| King::of(this).block_talk_npc(player, n);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| King::of(this).on_talk_npc(player, n);
    }
}

impl King {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::KING.id();
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if player.get_carried_items().has_catalog_id_2(ItemId::CERTIFICATE.id(), &Optional::of(&Some(false))) {
                Functions::say_3(player, n, &arr!([s("Your majesty"), s("I have come to claim the reward"), s("For the return of the shield of Arrav")])).await;
                if player.get_quest_stage(ServerConstantsQuests::SHIELD_OF_ARRAV) == 5 {
                    Functions::mes(&arr!([s("You show the certificate to the king")]));
                    Functions::delay_1(3).await;
                    Functions::npcsay(player, n, &arr!([s("My goodness"), s("This is the claim for a reward put out by my father"), s("I never thought I'd see anyone claim this reward"), s("I see you are claiming half the reward"), s("So that would come to 600 gold coins")])).await;
                    Functions::mes(&arr!([s("You hand over a certificate")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("The king gives you 600 coins")]));
                    Functions::delay_1(3).await;
                    player.get_carried_items().remove(&Item::new(ItemId::CERTIFICATE.id()));
                    player.send_quest_complete(ServerConstantsQuests::SHIELD_OF_ARRAV).await;
                    if ShieldOfArrav::is_black_arm_gang(player) {
                        player.update_quest_stage(ServerConstantsQuests::SHIELD_OF_ARRAV, -2);
                    }
                    return;
                } else if player.get_quest_stage(ServerConstantsQuests::SHIELD_OF_ARRAV) >= 0 {
                    Functions::npcsay(player, n, &arr!([s("The name on this certificate isn't yours!"), s("I can't give you the reward"), s("Unless you do the quest yourself")])).await;
                } else {
                    Functions::npcsay(player, n, &arr!([s("You have already claimed the reward"), s("You can't claim it twice")])).await;
                    Functions::mes(&arr!([s("Why don't you give this certificate")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("To whoever helped you get the shield")]));
                    Functions::delay_1(3).await;
                }
                return;
            } else if player.get_carried_items().has_catalog_id_2(ItemId::BROKEN_SHIELD_ARRAV_1.id(), &Optional::of(&Some(false))) && player.get_carried_items().has_catalog_id_2(ItemId::BROKEN_SHIELD_ARRAV_2.id(), &Optional::of(&Some(false))) {
                Functions::say_3(player, n, &arr!([s("Your majesty"), s("I have recovered the shield of Arrav"), s("I would like to claim the reward")])).await;
                Functions::npcsay(player, n, &arr!([s("The shield of Arrav, eh?"), s("Yes, I do recall my father putting a reward out for that"), s("Very well"), s("Go get the authenticity of the shield verified"), s("By the curator at the museum"), s("And I will grant you your reward")])).await;
                return;
            }
            Functions::say_3(player, n, &arr!([s("Greetings, your majesty")])).await;
            Functions::npcsay(player, n, &arr!([s("Do you have anything of import to say?")])).await;
            Functions::say_3(player, n, &arr!([s("Not really")])).await;
            Functions::npcsay(player, n, &arr!([s("You will have to excuse me then"), s("I am very busy"), s("I have a kingdom to run")])).await;
        })
    }
}
