// Translated from com.openrsc.server.plugins.authentic.npcs.varrock.Curator by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Curator(CuratorFields): Obj, "com.openrsc.server.plugins.authentic.npcs.varrock.Curator" [TalkNpcTrigger, UseNpcTrigger] {
    }
    methods {
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, npc| Curator::of(this).block_talk_npc(player, npc);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| Curator::of(this).on_talk_npc(player, n);
        USE_NPC_TRIGGER_BLOCK_USE_NPC: fn(&Obj, &Player, &Npc, &Item) -> bool = |this, player, n, item| Curator::of(this).block_use_npc(player, n, item);
        USE_NPC_TRIGGER_ON_USE_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc, &'b Item) -> Later<'b, ()> = |this, player, n, item| Curator::of(this).on_use_npc(player, n, item);
    }
}

impl Curator {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_talk_npc(&self, player: &Player, npc: &Npc) -> bool {
        return npc.get_id() == NpcId::CURATOR.id();
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::npcsay(player, n, &arr!([s("Welcome to the museum of Varrock")])).await;
            if player.get_carried_items().has_catalog_id(ItemId::BROKEN_SHIELD_ARRAV_1.id()) && player.get_carried_items().has_catalog_id(ItemId::BROKEN_SHIELD_ARRAV_2.id()) {
                if player.get_quest_stage(ServerConstantsQuests::SHIELD_OF_ARRAV) == 5 {
                    Functions::say_3(player, n, &arr!([s("I have retrieved the shield of Arrav and I would like to claim my reward")])).await;
                    Functions::npcsay(player, n, &arr!([s("The shield of Arrav?"), s("Let me see that")])).await;
                    Functions::mes(&arr!([s("The curator peers at the shield")]));
                    Functions::delay_1(3).await;
                    Functions::npcsay(player, n, &arr!([s("This is incredible"), s("That shield has been missing for about twenty five years"), s("Well give me the shield"), s("And I'll write you out a certificate"), s("Saying you have returned the shield"), s("So you can claim your reward from the king")])).await;
                    Functions::say_3(player, n, &arr!([s("Can I have two certificates?"), s("I needed significant help from a friend to get the shield"), s("We'll split the reward")])).await;
                    Functions::npcsay(player, n, &arr!([s("Oh ok")])).await;
                    Functions::mes(&arr!([s("You hand over the shield parts")]));
                    Functions::delay_1(3).await;
                    player.get_carried_items().remove(&Item::new(ItemId::BROKEN_SHIELD_ARRAV_1.id()));
                    player.get_carried_items().remove(&Item::new(ItemId::BROKEN_SHIELD_ARRAV_2.id()));
                    Functions::mes(&arr!([s("The curator writes out two certificates")]));
                    Functions::delay_1(3).await;
                    Functions::give(player, ItemId::CERTIFICATE.id(), 1);
                    Functions::give(player, ItemId::CERTIFICATE.id(), 1);
                    Functions::npcsay(player, n, &arr!([s("Take these to the king"), s("And he'll pay you both handsomely")])).await;
                    return;
                }
            } else if player.get_carried_items().has_catalog_id(ItemId::BROKEN_SHIELD_ARRAV_1.id()) || player.get_carried_items().has_catalog_id(ItemId::BROKEN_SHIELD_ARRAV_2.id()) {
                if player.get_quest_stage(ServerConstantsQuests::SHIELD_OF_ARRAV) == 5 || player.get_quest_stage(ServerConstantsQuests::SHIELD_OF_ARRAV) < 0 {
                    Functions::say_3(player, n, &arr!([s("I have half the shield of Arrav here"), s("Can I get a reward")])).await;
                    Functions::npcsay(player, n, &arr!([s("Well it might be worth a small reward"), s("The entire shield would me worth much much more")])).await;
                    Functions::say_3(player, n, &arr!([s("Ok I'll hang onto it"), s("And see if I can find the other half")])).await;
                    return;
                }
            }
            let options: List<Str> = List::<Str>::new();
            options.add(&s("Have you any interesting news?"));
            options.add(&s("Do you know where I could find any treasure?"));
            let option: i32 = Functions::multi_3(player, n, &options.to_array()).await;
            if option == 0 {
                Functions::npcsay(player, n, &arr!([s("No, I'm only interested in old stuff")])).await;
            } else if option == 1 {
                Functions::npcsay(player, n, &arr!([s("This museum is full of treasures")])).await;
                Functions::say_3(player, n, &arr!([s("No, I meant treasures for me")])).await;
                Functions::npcsay(player, n, &arr!([s("Any treasures this museum knows about"), s("It aquires")])).await;
            } else {
            }
        })
    }
    pub fn block_use_npc(&self, player: &Player, n: &Npc, item: &Item) -> bool {
        if n.get_id() == NpcId::CURATOR.id() && (item.get_catalog_id() == ItemId::UNSTAMPED_LETTER_OF_RECOMMENDATION.id() || item.get_catalog_id() == ItemId::LEVEL_1_CERTIFICATE.id() || item.get_catalog_id() == ItemId::LEVEL_2_CERTIFICATE.id() || item.get_catalog_id() == ItemId::LEVEL_3_CERTIFICATE.id()) {
            return true;
        }
        return false;
    }
    pub fn on_use_npc<'a>(&'a self, player: &'a Player, n: &'a Npc, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::CURATOR.id() {
                if item.get_catalog_id() == ItemId::UNSTAMPED_LETTER_OF_RECOMMENDATION.id() {
                    Functions::say_3(player, n, &arr!([s("I have been given this by the examiner at the digsite"), s("Can you stamp this for me ?")])).await;
                    Functions::npcsay(player, n, &arr!([s("What have we here ?"), s("A letter of recommendation indeed"), s("Normally I wouldn't do this"), s("But in this instance I don't see why not"), s("There you go, good luck student...")])).await;
                    player.get_carried_items().remove(&Item::new(ItemId::UNSTAMPED_LETTER_OF_RECOMMENDATION.id()));
                    Functions::give(player, ItemId::STAMPED_LETTER_OF_RECOMMENDATION.id(), 1);
                    Functions::npcsay(player, n, &arr!([s("Be sure to come back and show me your certificates"), s("I would like to see how you get on")])).await;
                    Functions::say_3(player, n, &arr!([s("Okay, I will, thanks, see you later")])).await;
                } else if item.get_catalog_id() == ItemId::STAMPED_LETTER_OF_RECOMMENDATION.id() {
                    Functions::npcsay(player, n, &arr!([s("No, I don't want it back, thankyou")])).await;
                } else if item.get_catalog_id() == ItemId::LEVEL_1_CERTIFICATE.id() {
                    Functions::say_3(player, n, &arr!([s("Look what I have been awarded")])).await;
                    player.get_carried_items().remove(&Item::new(ItemId::LEVEL_1_CERTIFICATE.id()));
                    Functions::npcsay(player, n, &arr!([s("Well that's great, well done"), s("I'll take that for safekeeping"), s("Come and tell me when you are the next level")])).await;
                } else if item.get_catalog_id() == ItemId::LEVEL_2_CERTIFICATE.id() {
                    Functions::say_3(player, n, &arr!([s("Look, I am level 2 now...")])).await;
                    Functions::npcsay(player, n, &arr!([s("Excellent work!")])).await;
                    player.get_carried_items().remove(&Item::new(ItemId::LEVEL_2_CERTIFICATE.id()));
                    Functions::npcsay(player, n, &arr!([s("I'll take that for safekeeping"), s("Remember to come and see me when you have graduated")])).await;
                } else if item.get_catalog_id() == ItemId::LEVEL_3_CERTIFICATE.id() {
                    Functions::say_3(player, n, &arr!([s("Look at this certificate, curator...")])).await;
                    Functions::npcsay(player, n, &arr!([s("Well well, a level 3 graduate!"), s("I'll keep your certificate safe for you"), s("I feel I must reward you for your work..."), s("What would you prefer, something to eat or drink ?")])).await;
                    let menu: i32 = Functions::multi_3(player, n, &arr!([s("Something to eat please"), s("Something to drink please")])).await;
                    if menu == 0 {
                        player.get_carried_items().remove(&Item::new(ItemId::LEVEL_3_CERTIFICATE.id()));
                        Functions::npcsay(player, n, &arr!([s("Very good, come and eat this cake I baked")])).await;
                        Functions::say_3(player, n, &arr!([s("Yum, thanks!")])).await;
                        Functions::give(player, ItemId::CHOCOLATE_CAKE.id(), 1);
                    } else if menu == 1 {
                        player.get_carried_items().remove(&Item::new(ItemId::LEVEL_3_CERTIFICATE.id()));
                        Functions::npcsay(player, n, &arr!([s("Certainly, have this...")])).await;
                        Functions::give(player, ItemId::FRUIT_BLAST.id(), 1);
                        Functions::say_3(player, n, &arr!([s("A cocktail ?")])).await;
                        Functions::npcsay(player, n, &arr!([s("It's a new recipie from the gnome kingdom"), s("You'll like it I'm sure")])).await;
                        Functions::say_3(player, n, &arr!([s("Cheers!")])).await;
                        Functions::npcsay(player, n, &arr!([s("Cheers!")])).await;
                    }
                }
            }
        })
    }
}
