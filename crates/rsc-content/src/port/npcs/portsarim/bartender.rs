// Translated from com.openrsc.server.plugins.authentic.npcs.portsarim.Bartender by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub PortsarimBartender(PortsarimBartenderFields): Obj, "com.openrsc.server.plugins.authentic.npcs.portsarim.Bartender" [TalkNpcTrigger] {
    }
    methods {
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| PortsarimBartender::of(this).block_talk_npc(player, n);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| PortsarimBartender::of(this).on_talk_npc(player, n);
    }
}

impl PortsarimBartender {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::BARTENDER_PORTSARIM.id();
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            let options: List<Str> = List::<Str>::new();
            options.add(&s("Could i buy a beer please?"));
            if player.get_quest_stage(ServerConstantsQuests::GOBLIN_DIPLOMACY) == 0 {
                options.add(&s("Not very busy in here today is it?"));
            } else {
                options.add(&s("Have you heard any more rumours in here?"));
            }
            if player.get_cache().has_key(&s("barcrawl")) && !player.get_cache().has_key(&s("barsix")) && player.get_carried_items().has_catalog_id_2(ItemId::BARCRAWL_CARD.id(), &Optional::of(&Some(false))) {
                options.add(&s("I'm doing Alfred Grimhand's barcrawl"));
            }
            let final_options: Array<Str> = Array::<Str>::new(options.size());
            let option: i32 = Functions::multi_3(player, n, &options.to_array_in(&final_options)).await;
            if option == 0 {
                Functions::npcsay(player, n, &arr!([s("Sure that will be 2 gold coins please")])).await;
                if Functions::ifheld_3(player, ItemId::COINS.id(), 2) {
                    Functions::say_3(player, n, &arr!([s("Ok here you go thanks")])).await;
                    player.get_carried_items().remove(&Item::new_int_int(ItemId::COINS.id(), 2));
                    player.message(&s("you buy a pint of beer"));
                    Functions::give(player, ItemId::BEER.id(), 1);
                } else {
                    player.message(&s("You dont have enough coins for the beer"));
                }
            } else if option == 1 {
                if player.get_quest_stage(ServerConstantsQuests::GOBLIN_DIPLOMACY) == 0 {
                    Functions::npcsay(player, n, &arr!([s("No it was earlier"), s("There was a guy in here saying the goblins up by the mountain are arguing again"), s("Of all things about the colour of their armour."), s("Knowing the goblins, it could easily turn into a full blown war"), s("Which wouldn't be good"), s("Goblin wars make such a mess of the countryside")])).await;
                    Functions::say_3(player, n, &arr!([s("Well if I have time I'll see if I can go and knock some sense into them")])).await;
                    player.update_quest_stage(ServerConstantsQuests::GOBLIN_DIPLOMACY, 1);
                } else {
                    Functions::npcsay(player, n, &arr!([s("No it hasn't been very busy lately")])).await;
                }
            } else if option == 2 {
                Functions::npcsay(player, n, &arr!([s("Are you sure you look a bit skinny for that")])).await;
                Functions::say_3(player, n, &arr!([s("Just give me whatever drink I need to drink here")])).await;
                Functions::npcsay(player, n, &arr!([s("Ok one black skull ale coming up, 8 coins please")])).await;
                if Functions::ifheld_3(player, ItemId::COINS.id(), 8) {
                    player.get_carried_items().remove(&Item::new_int_int(ItemId::COINS.id(), 8));
                    Functions::mes(&arr!([s("You buy a black skull ale")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("You drink your black skull ale")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("Your vision blurs")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("The bartender signs your card")]));
                    Functions::delay_1(3).await;
                    player.get_cache().store(&s("barsix"), Some(true));
                    Functions::say_3(player, n, &arr!([s("hiccup"), s("hiccup")])).await;
                } else {
                    Functions::say_3(player, n, &arr!([s("I don't have 8 coins with me")])).await;
                }
            }
        })
    }
}
