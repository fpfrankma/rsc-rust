// Translated from com.openrsc.server.plugins.authentic.npcs.portsarim.BettysMagicEmporium by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub BettysMagicEmporium(BettysMagicEmporiumFields): AbstractShop, "com.openrsc.server.plugins.authentic.npcs.portsarim.BettysMagicEmporium" [] {
        shop: Shop,
    }
    methods {
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, npc| BettysMagicEmporium::of(this).block_talk_npc(player, npc);
        ABSTRACT_SHOP_GET_SHOPS: fn(&Obj, &World) -> Array<Shop> = |this, world| BettysMagicEmporium::of(this).get_shops(world);
        ABSTRACT_SHOP_IS_MEMBERS: fn(&Obj) -> bool = |this| BettysMagicEmporium::of(this).is_members();
        ABSTRACT_SHOP_GET_SHOP: fn(&Obj) -> Shop = |this| BettysMagicEmporium::of(this).get_shop();
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, npc| BettysMagicEmporium::of(this).on_talk_npc(player, npc);
    }
}

impl BettysMagicEmporium {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        AbstractShop::init(self);
        self.f().shop.set(null());
    }
    pub fn block_talk_npc(&self, player: &Player, npc: &Npc) -> bool {
        return npc.get_id() == NpcId::BETTY.id();
    }
    pub fn get_shops(&self, world: &World) -> Array<Shop> {
        return arr!([self.get_shop_1(world)]);
    }
    pub fn is_members(&self) -> bool {
        return false;
    }
    pub fn get_shop(&self) -> Shop {
        return self.f().shop.get();
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, npc: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if npc.get_id() == NpcId::BETTY.id() {
                RuneScript::npcsay(&arr!([s("Welcome to the magic emporium")])).await;
                let options: List<Str> = List::<Str>::new();
                options.add(&s("Can I see your wares?"));
                options.add(&s("Sorry I'm not into magic"));
                let mut quest_stage: i32 = -1;
                let opt: i32 = RuneScript::multi(&options.to_array()).await;
                if opt == 0 {
                    RuneScript::npcsay(&arr!([s("Yes")])).await;
                    RuneScript::openshop(&self.get_shop_1(&player.get_world()));
                } else if opt == 1 {
                    RuneScript::npcsay(&arr!([s("Send anyone my way who is")])).await;
                }
            }
        })
    }
    pub fn get_shop_1(&self, world: &World) -> Shop {
        if self.f().shop.get().is_null() {
            self.f().shop.set(Shop::new_6(false, 6000, 100, 75, 2, &arr!([Item::new_int_int(ItemId::FIRE_RUNE.id(), 30), Item::new_int_int(ItemId::WATER_RUNE.id(), 30), Item::new_int_int(ItemId::AIR_RUNE.id(), 30), Item::new_int_int(ItemId::EARTH_RUNE.id(), 30), Item::new_int_int(ItemId::MIND_RUNE.id(), 30), Item::new_int_int(ItemId::BODY_RUNE.id(), 30), Item::new_int_int(ItemId::EYE_OF_NEWT.id(), 30), Item::new_int_int(ItemId::BLUE_WIZARDSHAT.id(), 1), Item::new_int_int(ItemId::BLACK_WIZARDSHAT.id(), 1)])));
        }
        return self.f().shop.get();
    }
    pub fn mice_to_meet_you<'a>(&'a self, player: &'a Player, npc: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if !RuneScript::ifheld(ItemId::EAK_THE_MOUSE.id(), 1) {
                RuneScript::mes(&arr!([s("Oh no! You seem to have lost Eak!")]));
                RuneScript::delay_1(3).await;
                RuneScript::mes(&arr!([s("Maybe you should go back to Hetty")]));
                RuneScript::delay_1(3).await;
                RuneScript::mes(&arr!([s("And see if she knows where to find them")]));
                return;
            }
            if RuneScript::ifvar(&s("mice_to_meet_you"), MiceQuestStates::EAK_CAN_TALK) {
                RuneScript::mes(&arr!([s("Betty starts when you mention her sister")]));
                RuneScript::delay_1(3).await;
                RuneScript::npcsay(&arr!([s("My sister?"), s("Tell her I'll pay her back next week")])).await;
                if RuneScript::multi(&arr!([s("What?"), s("Uh okay")])).await == -1 {
                    return;
                }
                RuneScript::npcsay(&arr!([s("Oh"), s("Aggie didn't send you to collect the money I owe her?")])).await;
                RuneScript::mes(&arr!([s("Betty lets out a long sigh")]));
                RuneScript::delay_1(3).await;
                RuneScript::npcsay(&arr!([s("Alright then, what do you need?")])).await;
                if RuneScript::multi(&arr!([s("I need to enchant this mouse"), s("Nothing, nevermind")])).await != 0 {
                    return;
                }
                RuneScript::say(&arr!([s("Hetty said that you've been working on a way to protect rodents"), s("from Death's magic")])).await;
                RuneScript::mes(&arr!([s("You show Eak to Betty")]));
                RuneScript::delay_1(3).await;
                RuneScript::mes(&arr!([s("@yel@Eak the Mouse: Hello!")]));
                RuneScript::delay_1(3).await;
                RuneScript::npcsay(&arr!([s("Oh yes"), s("I'm pretty sure I've got it all figured out"), s("Only thing I'm missing is the ingredients")])).await;
                let mut option: i32 = RuneScript::multi(&arr!([s("Of course you are"), s("I could help you gather them")])).await;
                if option == 0 {
                    RuneScript::mes(&arr!([s("Betty continues talking as though she didn't hear you")]));
                    RuneScript::delay_1(3).await;
                } else if option == 1 {
                    RuneScript::npcsay(&arr!([s("Excellent")])).await;
                } else {
                    return;
                }
                RuneScript::npcsay(&arr!([s("It's quite technicall really"), s("But you bring me the ingredients, and I'll teach it to you"), s("All I'll need is 10 body runes,"), s("1 eye of a newt,"), s("And you'll need to be wearing a wizardshat")])).await;
                option = RuneScript::multi(&arr!([s("Alright then"), s("Hang on, don't you sell all those things?")])).await;
                if option < 0 || option > 1 {
                    return;
                } else if option == 0 {
                    RuneScript::setvar(&s("mice_to_meet_you"), MiceQuestStates::AGREED_TO_BRING_BETTY_INGREDIENTS);
                    return;
                } else if option == 1 {
                    RuneScript::npcsay(&arr!([s("Ah, would you look at that?"), s("It seems that I do"), s("How convenient for you")])).await;
                    RuneScript::say(&arr!([s("Can't we just use what you already have in stock?")])).await;
                    RuneScript::npcsay(&arr!([s("Don't be ridiculous!"), s("I'm not going to use my merchandise"), s("Times are tough enough as it is without rat tails")])).await;
                    option = RuneScript::multi(&arr!([s("But this is to stop Death from killing all the rats...!"), s("How much do you really owe your sister...")])).await;
                    if option == 0 {
                        RuneScript::npcsay(&arr!([s("I need the money")])).await;
                    } else if option == 1 {
                        RuneScript::npcsay(&arr!([s("Not much")])).await;
                    } else {
                        return;
                    }
                    RuneScript::npcsay(&arr!([s("I bought a bunch of black dyes for my wizardshats and if I don't pay her soon")])).await;
                    RuneScript::npcsay(&arr!([s("she's likely to turn me into frog...")])).await;
                    RuneScript::say(&arr!([s("Alright, I'll pay")])).await;
                    RuneScript::setvar(&s("mice_to_meet_you"), MiceQuestStates::AGREED_TO_BRING_BETTY_INGREDIENTS);
                    return;
                }
            } else if RuneScript::ifvar(&s("mice_to_meet_you"), MiceQuestStates::AGREED_TO_BRING_BETTY_INGREDIENTS) {
                if RuneScript::ifheld(ItemId::BODY_RUNE.id(), 10) && RuneScript::ifheld(ItemId::EYE_OF_NEWT.id(), 1) {
                    if self.is_holding_hat() {
                        RuneScript::npcsay(&arr!([s("It looks like you have everything"), s("But you need to be wearing the hat for the spell")])).await;
                        return;
                    }
                    let hat_type: i32 = self.is_wearing_hat(player);
                    if hat_type != -1 {
                        RuneScript::say(&arr!([s("I have everything that you asked for")])).await;
                        RuneScript::npcsay(&arr!([s("Good, good!")])).await;
                        if hat_type == ItemId::BLACK_WIZARDSHAT.id() {
                            RuneScript::npcsay(&arr!([s("And such good taste in fashion too")])).await;
                        }
                        RuneScript::mes(&arr!([s("You hand Betty the runes and eye")]));
                        RuneScript::remove(ItemId::EYE_OF_NEWT.id(), 1);
                        RuneScript::remove(ItemId::BODY_RUNE.id(), 10);
                        RuneScript::setvar(&s("mice_to_meet_you"), MiceQuestStates::GIVEN_BETTY_IMMORTAL_MOUSE_INGREDIENTS);
                        RuneScript::delay_1(3).await;
                        RuneScript::mes(&arr!([s("She takes them and puts them away in a drawer")]));
                        RuneScript::delay_1(3).await;
                        RuneScript::say(&arr!([s("Don't we need those for the spell?")])).await;
                        RuneScript::npcsay(&arr!([s("Don't worry about it, my sweet")])).await;
                        self.mice_spell(player, npc).await;
                        return;
                    }
                }
                RuneScript::npcsay(&arr!([s("It doesn't look like you have everything yet"), s("I can't teach you the spell unless you bring everything I've asked for")])).await;
                RuneScript::npcsay(&arr!([s("All I'll need is 10 body runes,"), s("1 eye of a newt,"), s("And you'll need to be wearing a wizardshat")])).await;
            }
        })
    }
    pub fn mice_spell<'a>(&'a self, player: &'a Player, npc: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if !RuneScript::ifheld(ItemId::EAK_THE_MOUSE.id(), 1) {
                RuneScript::mes(&arr!([s("Oh no! You seem to have lost Eak!")]));
                RuneScript::delay_1(3).await;
                RuneScript::mes(&arr!([s("Maybe you should go back to Hetty")]));
                RuneScript::delay_1(3).await;
                RuneScript::mes(&arr!([s("And see if she knows where to find them")]));
                return;
            }
            RuneScript::npcsay(&arr!([s("I will now teach you how to cast the spell"), s("This spell is very powerful, evil magic"), s("Are you ready?")])).await;
            let mut option: i32 = RuneScript::multi(&arr!([s("I was born ready"), s("As ready as I'll ever be"), s("I need a moment to prepare")])).await;
            if option == 2 || option == -1 {
                return;
            }
            RuneScript::npcsay(&arr!([s("Alright"), s("All you have to do is hold Eak in your hands")])).await;
            RuneScript::mes(&arr!([s("You take Eak in your hands")]));
            RuneScript::delay_1(3).await;
            RuneScript::mes(&arr!([s("They look a little nervous")]));
            RuneScript::delay_1(3).await;
            RuneScript::npcsay(&arr!([s("Close your eyes")])).await;
            RuneScript::mes(&arr!([s("You close your eyes")]));
            RuneScript::delay_1(3).await;
            RuneScript::npcsay(&arr!([s("Concentrate hard")])).await;
            RuneScript::mes(&arr!([s("You screw up your face in concentration")]));
            RuneScript::delay_1(3).await;
            RuneScript::npcsay(&arr!([s("And repeat after me"), s("Custodire")])).await;
            option = RuneScript::multi(&arr!([s("Custodire"), s("Custodian"), s("Custody")])).await;
            if option == -1 {
                return;
            } else if option != 0 {
                self.mess_up().await;
                return;
            }
            RuneScript::mes(&arr!([s("You start to feel breeze around the room")]));
            RuneScript::delay_1(3).await;
            RuneScript::npcsay(&arr!([s("Mus")])).await;
            option = RuneScript::multi(&arr!([s("Mush"), s("Nus"), s("Mus")])).await;
            if option == -1 {
                return;
            } else if option != 2 {
                self.mess_up().await;
                return;
            }
            RuneScript::mes(&arr!([s("You feel Eak squirm a bit in your hands")]));
            RuneScript::delay_1(3).await;
            RuneScript::npcsay(&arr!([s("Brassica!")])).await;
            option = RuneScript::multi(&arr!([s("Cabbage"), s("Brassica"), s("Coleslaw")])).await;
            if option == -1 {
                return;
            } else if option != 1 {
                self.mess_up().await;
                return;
            }
            RuneScript::mes(&arr!([s("Eak stops squirming")]));
            RuneScript::delay_1(3).await;
            RuneScript::mes(&arr!([s("The breeze stops")]));
            RuneScript::delay_1(3).await;
            RuneScript::mes(&arr!([s("You feel very powerful after having cast such a complex spell")]));
            RuneScript::delay_1(3).await;
            ActionSender::send_sound(player, &s("advance"));
            RuneScript::mes(&arr!([s("@gre@You just advanced 99 EvilMagic level")]));
            RuneScript::mes(&arr!([s("@gre@Too bad it isn't a skill anymore")]));
            RuneScript::delay_1(3).await;
            RuneScript::npcsay(&arr!([s("You can open your eyes now")])).await;
            RuneScript::mes(&arr!([s("You do so")]));
            RuneScript::delay_1(3).await;
            RuneScript::npcsay(&arr!([s("Eak is now protected from Death's magic"), s("You should ask them what they think you should do next"), s("If you find anything, go talk to Aggie in Draynor"), s("She's cleverer than me and could probably think of something"), s("I don't think I'll be of any more help")])).await;
            RuneScript::setvar(&s("mice_to_meet_you"), MiceQuestStates::EAK_IS_IMMORTAL);
        })
    }
    pub fn mess_up<'a>(&'a self) -> Later<'a, ()> {
        Box::pin(async move {
            RuneScript::npcsay(&arr!([s("No no!"), s("That's not what I said"), s("We'll have to start all over"), s("Speak to me again when you can do what you're told")])).await;
        })
    }
    pub fn is_holding_hat(&self) -> bool {
        let hat_ids: Array<i32> = arr!([ItemId::BLUE_WIZARDSHAT.id(), ItemId::BLACK_WIZARDSHAT.id()]);
        for hat_id in hat_ids.each() {
            if RuneScript::ifheld(hat_id, 1) {
                return true;
            }
        }
        return false;
    }
    pub fn is_wearing_hat(&self, player: &Player) -> i32 {
        if player.get_carried_items().get_equipment().has_equipped(ItemId::BLUE_WIZARDSHAT.id()) {
            return ItemId::BLUE_WIZARDSHAT.id();
        }
        if player.get_carried_items().get_equipment().has_equipped(ItemId::BLACK_WIZARDSHAT.id()) {
            return ItemId::BLACK_WIZARDSHAT.id();
        }
        return -1;
    }
}
