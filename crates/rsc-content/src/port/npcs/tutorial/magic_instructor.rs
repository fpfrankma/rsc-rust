// Translated from com.openrsc.server.plugins.authentic.npcs.tutorial.MagicInstructor by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub MagicInstructor(MagicInstructorFields): Obj, "com.openrsc.server.plugins.authentic.npcs.tutorial.MagicInstructor" [TalkNpcTrigger] {
    }
    methods {
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| MagicInstructor::of(this).on_talk_npc(player, n);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| MagicInstructor::of(this).block_talk_npc(player, n);
    }
}

impl MagicInstructor {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if player.get_cache().has_key(&s("tutorial")) && player.get_cache().get_int(&s("tutorial")) == 70 {
                Functions::npcsay(player, n, &arr!([s("there's good magic potential in this one"), s("Yes definitely something I can work with")])).await;
                let menu: i32 = Functions::multi_3(player, n, &arr!([s("Hmm are you talking about me?"), s("teach me some magic")])).await;
                if menu == 0 {
                    Functions::npcsay(player, n, &arr!([s("Yes that is the one of which I speak")])).await;
                    self.option_dialogue(player, n).await;
                } else if menu == 1 {
                    Functions::npcsay(player, n, &arr!([s("Teacher, yes I am one of them")])).await;
                    self.option_dialogue(player, n).await;
                }
            } else if player.get_cache().has_key(&s("tutorial")) && player.get_cache().get_int(&s("tutorial")) == 75 {
                Functions::say_3(player, n, &arr!([s("I don't have the runes to cast wind strike")])).await;
                Functions::npcsay(player, n, &arr!([s("How do you expect to do magic without runes?"), s("Ok I shall have to provide you with runes")])).await;
                player.message(&s("The instructor gives you some runes"));
                Functions::give(player, ItemId::AIR_RUNE.id(), 12);
                Functions::give(player, ItemId::MIND_RUNE.id(), 8);
                Functions::give(player, ItemId::WATER_RUNE.id(), 3);
                Functions::give(player, ItemId::EARTH_RUNE.id(), 2);
                Functions::give(player, ItemId::BODY_RUNE.id(), 1);
                Functions::npcsay(player, n, &arr!([s("Ok look at your spell list now"), s("You will see you have the runes for the spell"), s("And it shows up yellow in your list")])).await;
                player.get_cache().set(&s("tutorial"), 76);
            } else if player.get_cache().has_key(&s("tutorial")) && (player.get_cache().get_int(&s("tutorial")) == 76 || player.get_cache().get_int(&s("tutorial")) == 77) {
                let mut chicken: Npc = Functions::ifnearvisnpc(player, NpcId::CHICKEN.id(), 10);
                if chicken.is_null() {
                    Functions::npcsay(player, n, &arr!([s("I think we need a chicken")])).await;
                    player.message(&s("The wizard waves his arms around and chants"));
                    chicken = Functions::addnpc(&player.get_world(), NpcId::CHICKEN.id(), 218, 755);
                    ActionSender::send_tele_bubble(player, 218, 755, true);
                    for pe in player.get_view_area().get_players_in_view().each() {
                        ActionSender::send_tele_bubble(&pe, 218, 755, true);
                    }
                } else {
                    if player.get_cache().get_int(&s("tutorial")) == 76 {
                        Functions::npcsay(player, &chicken, &arr!([s("cluck")])).await;
                        Functions::npcsay(player, n, &arr!([s("Aha a chicken"), s("An Ideal wind strike target"), s("ok click on the wind strike spell in your spell list"), s("then click on the chicken to chose it as a target")])).await;
                        player.get_cache().set(&s("tutorial"), 77);
                    } else {
                        Functions::npcsay(player, n, &arr!([s("To shoot a wind strike at a chicken"), s("select the book icon in the menu bar"), s("then click on the yellow wind strike text"), s("then left click on the chicken to cast the spell")])).await;
                        Functions::npcsay(player, &chicken, &arr!([s("cluck")])).await;
                        player.get_cache().set(&s("tutorial"), 78);
                    }
                }
            } else {
                Functions::npcsay(player, n, &arr!([s("Well done"), s("As you get a higher magic level"), s("You will be able to cast all sorts of interesting spells"), s("Now go through the next door")])).await;
                if player.get_cache().get_int(&s("tutorial")) < 80 {
                    player.get_cache().set(&s("tutorial"), 80);
                }
            }
        })
    }
    pub fn option_dialogue<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::npcsay(player, n, &arr!([s("Ok move your mouse over the book icon on the menu bar"), s("this is your magic menu"), s("You will see at level 1 magic you can only cast wind strike"), s("move your mouse over the wind strike text"), s("If you look at the bottom of the magic window"), s("You will see more information about the spell"), s("runes required for the spell have two numbers over them"), s("The first number is how many runes you have"), s("The second is how many runes the spell requires"), s("Speak to me again when you have checked this")])).await;
            player.get_cache().set(&s("tutorial"), 75);
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::MAGIC_INSTRUCTOR.id();
    }
}
