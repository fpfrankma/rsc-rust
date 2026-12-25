// Translated from com.openrsc.server.plugins.authentic.npcs.tutorial.CookingInstructor by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub CookingInstructor(CookingInstructorFields): Obj, "com.openrsc.server.plugins.authentic.npcs.tutorial.CookingInstructor" [TalkNpcTrigger] {
    }
    methods {
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| CookingInstructor::of(this).on_talk_npc(player, n);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| CookingInstructor::of(this).block_talk_npc(player, n);
    }
}

impl CookingInstructor {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if player.get_cache().has_key(&s("tutorial")) && player.get_cache().get_int(&s("tutorial")) == 25 {
                Functions::npcsay(player, n, &arr!([s("looks like you've been fighting"), s("If you get hurt in a fight"), s("You will slowly heal"), s("Eating food will heal you much more quickly"), s("I'm here to show you some simple cooking")])).await;
                if !player.get_carried_items().has_catalog_id(ItemId::RAW_RAT_MEAT.id()) {
                    Functions::give(player, ItemId::RAW_RAT_MEAT.id(), 1);
                    Functions::npcsay(player, n, &arr!([s("First you need something to cook")])).await;
                    player.message(&s("the instructor gives you a piece of meat"));
                } else {
                    Functions::npcsay(player, n, &arr!([s("I see you have bought your own meat"), s("good stuff")])).await;
                }
                Functions::npcsay(player, n, &arr!([s("ok cook it on the range"), s("To use an item you are holding"), s("Open your inventory and click on the item you wish to use"), s("Then click on whatever you wish to use it on"), s("In this case use it on the range")])).await;
            } else if player.get_cache().has_key(&s("tutorial")) && player.get_cache().get_int(&s("tutorial")) == 30 {
                Functions::say_3(player, n, &arr!([s("I burnt the meat")])).await;
                Functions::npcsay(player, n, &arr!([s("Well I'm sure you'll get the hang of it soon"), s("Let's try again")])).await;
                if !player.get_carried_items().has_catalog_id(ItemId::RAW_RAT_MEAT.id()) {
                    Functions::npcsay(player, n, &arr!([s("Here's another piece of meat to cook")])).await;
                    Functions::give(player, ItemId::RAW_RAT_MEAT.id(), 1);
                }
            } else if player.get_cache().has_key(&s("tutorial")) && player.get_cache().get_int(&s("tutorial")) == 31 {
                Functions::say_3(player, n, &arr!([s("I've cooked the meat correctly this time")])).await;
                Functions::npcsay(player, n, &arr!([s("Very well done"), s("Now you can tell whether you need to eat or not"), s("look in your stats menu"), s("Click on bar graph icon in the menu bar"), s("Your stats are low right now"), s("As you use the various skills, these stats will increase"), s("If you look at your hits you will see 2 numbers"), s("The number on the right is your hits when you are at full health"), s("The number on the left is your current hits"), s("If the number on the left is lower eat some food to be healed")])).await;
                player.get_cache().set(&s("tutorial"), 34);
            } else if player.get_cache().has_key(&s("tutorial")) && player.get_cache().get_int(&s("tutorial")) >= 34 {
                if player.get_carried_items().has_catalog_id(ItemId::COOKEDMEAT.id()) && Functions::get_current_level(player, Skill::HITS().get().id().unwrap()) < 10 {
                    Functions::npcsay(player, n, &arr!([s("to eat the food left click on it in your inventory")])).await;
                } else {
                    Functions::npcsay(player, n, &arr!([s("There are many other sorts of food you can cook"), s("As your cooking level increases you will be able to cook even more"), s("Some of these dishes are more complicated to prepare"), s("If you want to know more about cookery"), s("You could consult the online manual"), s("Now proceed through the next door")])).await;
                }
                if player.get_cache().has_key(&s("tutorial")) && player.get_cache().get_int(&s("tutorial")) < 35 {
                    player.get_cache().set(&s("tutorial"), 35);
                }
            }
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::COOKING_INSTRUCTOR.id();
    }
}
