// Translated from com.openrsc.server.plugins.authentic.npcs.grandtree.Gnomes by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Gnomes(GnomesFields): Obj, "com.openrsc.server.plugins.authentic.npcs.grandtree.Gnomes" [TalkNpcTrigger] {
    }
    methods {
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| Gnomes::of(this).block_talk_npc(player, n);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| Gnomes::of(this).on_talk_npc(player, n);
    }
}

impl Gnomes {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return Functions::in_array_object_objects(&n.get_id().obj(), &arr!([NpcId::GNOME_LOCAL_RED.id().obj(), NpcId::GNOME_LOCAL_PURPLE.id().obj(), NpcId::GNOME_CHILD_GREEN_PURPLE.id().obj(), NpcId::GNOME_CHILD_PURPLE_PINK.id().obj(), NpcId::GNOME_CHILD_PINK_GREEN.id().obj(), NpcId::GNOME_CHILD_CREAM_PURPLE.id().obj()]));
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::GNOME_LOCAL_RED.id() {
                Functions::say_3(player, n, &arr!([s("hello")])).await;
                let chat_random: i32 = DataConversions::get_random().below(4);
                match chat_random {
                    0 => {
                        Functions::npcsay(player, n, &arr!([s("can't stop sorry, busy, busy, busy")])).await;
                        player.message(&s("the gnome is too busy to talk"));
                    }
                    1 => {
                        Functions::npcsay(player, n, &arr!([s("hello traveller"), s("are you enjoying your stay?")])).await;
                        Functions::say_3(player, n, &arr!([s("it's a nice place")])).await;
                        Functions::npcsay(player, n, &arr!([s("yes, we try to keep it that way")])).await;
                    }
                    2 => {
                        Functions::npcsay(player, n, &arr!([s("i don't think i can take much more")])).await;
                        Functions::say_3(player, n, &arr!([s("what's wrong?")])).await;
                        Functions::npcsay(player, n, &arr!([s("it's just the wife, she won't stop moaning")])).await;
                        Functions::say_3(player, n, &arr!([s("maybe you should give her less to moan about")])).await;
                        Functions::npcsay(player, n, &arr!([s("she'll always find something")])).await;
                    }
                    3 => {
                        Functions::npcsay(player, n, &arr!([s("how's life treating you")])).await;
                        Functions::say_3(player, n, &arr!([s("not bad, not bad at all")])).await;
                        Functions::npcsay(player, n, &arr!([s("it's good to see a human with a positive attitude")])).await;
                    }
                    _ => {}
                }
            } else if n.get_id() == NpcId::GNOME_LOCAL_PURPLE.id() {
                Functions::say_3(player, n, &arr!([s("hello")])).await;
                let chat_random: i32 = DataConversions::get_random().below(5);
                match chat_random {
                    0 => {
                        Functions::npcsay(player, n, &arr!([s("hello traveller"), s("are you eating properly?, you look tired")])).await;
                        Functions::say_3(player, n, &arr!([s("i think so")])).await;
                        Functions::npcsay(player, n, &arr!([s("here get this worm down you"), s("it'll do you the world of good")])).await;
                        player.message(&s("the gnome gives you a worm"));
                        Functions::give(player, ItemId::KING_WORM.id(), 1);
                        Functions::say_3(player, n, &arr!([s("thanks!")])).await;
                    }
                    1 => {
                        Functions::say_3(player, n, &arr!([s("how are you?")])).await;
                        Functions::npcsay(player, n, &arr!([s("not bad, a little worn out")])).await;
                        Functions::say_3(player, n, &arr!([s("maybe you should have a lie down")])).await;
                        Functions::npcsay(player, n, &arr!([s("with three kids to feed i've no time for naps")])).await;
                        Functions::say_3(player, n, &arr!([s("sounds like hard work")])).await;
                        Functions::npcsay(player, n, &arr!([s("it is but they're worth it")])).await;
                    }
                    2 => {
                        Functions::npcsay(player, n, &arr!([s("Some people grumble because roses have thorns"), s("I'm thankful that thorns have roses")])).await;
                        Functions::say_3(player, n, &arr!([s("good attitude")])).await;
                    }
                    4 => {
                        Functions::npcsay(player, n, &arr!([s("well good day to you kind sir"), s("are you new to these parts?")])).await;
                        Functions::say_3(player, n, &arr!([s("kind of")])).await;
                        Functions::npcsay(player, n, &arr!([s("well if your looking for a good night out"), s("blurberrys cocktail bar's great")])).await;
                    }
                    _ => {}
                }
            } else if n.get_id() == NpcId::GNOME_CHILD_GREEN_PURPLE.id() || n.get_id() == NpcId::GNOME_CHILD_CREAM_PURPLE.id() {
                Functions::say_3(player, n, &arr!([s("hi there")])).await;
                let chat_random: i32 = DataConversions::get_random().below(6);
                match chat_random {
                    0 => {
                        Functions::npcsay(player, n, &arr!([s("hello, why aren't you green?")])).await;
                        Functions::say_3(player, n, &arr!([s("i don't know")])).await;
                        Functions::npcsay(player, n, &arr!([s("maybe you should eat more vegtables")])).await;
                    }
                    1 => {
                        Functions::npcsay(player, n, &arr!([s("she loves me")])).await;
                        Functions::say_3(player, n, &arr!([s("really")])).await;
                        Functions::npcsay(player, n, &arr!([s("she does i tell you"), s("she really loves me")])).await;
                    }
                    3 => {
                        player.message(&s("the gnome appears to be singing"));
                        Functions::npcsay(player, n, &arr!([s("oh baby, oh my sweet")])).await;
                        Functions::say_3(player, n, &arr!([s("are you talking to me?")])).await;
                        Functions::npcsay(player, n, &arr!([s("no, i'm just singing"), s("i'm gonna sweep you of your feet")])).await;
                    }
                    4 => {
                        Functions::npcsay(player, n, &arr!([s("hello, would you like a worm?")])).await;
                        Functions::say_3(player, n, &arr!([s("erm ok")])).await;
                        player.message(&s("the gnome gives you a worm"));
                        Functions::give(player, ItemId::KING_WORM.id(), 1);
                        Functions::say_3(player, n, &arr!([s("thanks")])).await;
                        Functions::npcsay(player, n, &arr!([s("in the gnome village those who are needy.."), s("recieve what they need, and those who are able.."), s("... give what they can")])).await;
                    }
                    5 => {
                        Functions::npcsay(player, n, &arr!([s("low")])).await;
                        Functions::say_3(player, n, &arr!([s("what?")])).await;
                        Functions::npcsay(player, n, &arr!([s("when?")])).await;
                        Functions::say_3(player, n, &arr!([s("cheeky")])).await;
                        Functions::npcsay(player, n, &arr!([s("hee hee")])).await;
                    }
                    _ => {}
                }
            } else if n.get_id() == NpcId::GNOME_CHILD_PURPLE_PINK.id() {
                Functions::say_3(player, n, &arr!([s("hello little man")])).await;
                let chat_random: i32 = DataConversions::get_random().below(9);
                match chat_random {
                    0 => {
                        Functions::say_3(player, n, &arr!([s("how are you")])).await;
                        Functions::npcsay(player, n, &arr!([s("a warning traveller, the new world.."), s("..will rise from the underground")])).await;
                        Functions::say_3(player, n, &arr!([s("what do you mean underground?")])).await;
                        Functions::npcsay(player, n, &arr!([s("just a warning")])).await;
                    }
                    1 => {
                        Functions::npcsay(player, n, &arr!([s("a little inaccuracy sometimes..."), s("..saves tons of explanation")])).await;
                        Functions::say_3(player, n, &arr!([s("true")])).await;
                    }
                    2 => {
                        Functions::say_3(player, n, &arr!([s("you look happy")])).await;
                        Functions::npcsay(player, n, &arr!([s("i'm always at peace with myself")])).await;
                        Functions::say_3(player, n, &arr!([s("how do you manage that?")])).await;
                        Functions::npcsay(player, n, &arr!([s("i know, therefore i am")])).await;
                    }
                    3 => {
                        Functions::npcsay(player, n, &arr!([s("hello, would you like a worm?")])).await;
                        Functions::say_3(player, n, &arr!([s("erm ok")])).await;
                        player.message(&s("the gnome gives you a worm"));
                        Functions::give(player, ItemId::KING_WORM.id(), 1);
                        Functions::say_3(player, n, &arr!([s("thanks")])).await;
                        Functions::npcsay(player, n, &arr!([s("in the gnome village those who are needy.."), s("recieve what they need, and those who are able.."), s("... give what they can")])).await;
                    }
                    4 => {
                        Functions::npcsay(player, n, &arr!([s("some advice traveller"), s("we can walk, run, row or fly"), s("but never lose sight of the reason for the journey"), s("or miss the chance to see a rainbow on the way")])).await;
                        Functions::say_3(player, n, &arr!([s("i like that")])).await;
                    }
                    5 => {
                        Functions::npcsay(player, n, &arr!([s("my mum says..."), s("A friendly look, a kindly smile"), s("one good act, and life's worthwhile!")])).await;
                        Functions::say_3(player, n, &arr!([s("sweet")])).await;
                    }
                    6 => {
                        Functions::npcsay(player, n, &arr!([s("hello")])).await;
                        Functions::say_3(player, n, &arr!([s("are you alright?")])).await;
                        Functions::npcsay(player, n, &arr!([s("i just want something to happen")])).await;
                        Functions::say_3(player, n, &arr!([s("what?")])).await;
                        Functions::npcsay(player, n, &arr!([s("something, anything i don't know what")])).await;
                    }
                    8 => {
                        Functions::mes(&arr!([s("the gnome is preying")]));
                        Functions::delay_1(3).await;
                        Functions::npcsay(player, n, &arr!([s("guthix's angels fly so high as to be beyond our sight"), s("but they are always looking down upon us")])).await;
                        Functions::say_3(player, n, &arr!([s("maybe")])).await;
                    }
                    _ => {}
                }
            } else if n.get_id() == NpcId::GNOME_CHILD_PINK_GREEN.id() {
                Functions::say_3(player, n, &arr!([s("hello")])).await;
                let chat_random: i32 = DataConversions::get_random().below(9);
                match chat_random {
                    0 => {
                        Functions::npcsay(player, n, &arr!([s("To be or not to be")])).await;
                        Functions::say_3(player, n, &arr!([s("Hey I know that. Where's it from?")])).await;
                        Functions::npcsay(player, n, &arr!([s("Existentialism for insects")])).await;
                    }
                    1 => {
                        Functions::npcsay(player, n, &arr!([s("The human mind is a tremendous thing")])).await;
                    }
                    2 => {
                        Functions::npcsay(player, n, &arr!([s("i have a riddle for you")])).await;
                        Functions::say_3(player, n, &arr!([s("ok")])).await;
                        Functions::npcsay(player, n, &arr!([s("I am the beginning of eternity and the end of time and space..."), s("I am the beginning of every end and the end of every place. What am i?")])).await;
                        Functions::say_3(player, n, &arr!([s("?"), s("erm..not sure...annoying")])).await;
                        Functions::npcsay(player, n, &arr!([s("i'm E, hee hee, do you get it")])).await;
                    }
                    3 => {
                        Functions::npcsay(player, n, &arr!([s("hardy ha ha"), s("hee hee hee")])).await;
                        Functions::say_3(player, n, &arr!([s("are you ok?")])).await;
                        Functions::npcsay(player, n, &arr!([s("i'm a little tree gnome"), s("that is me")])).await;
                        Functions::say_3(player, n, &arr!([s("i've heard better")])).await;
                    }
                    4 => {
                        Functions::say_3(player, n, &arr!([s("hello there")])).await;
                        Functions::npcsay(player, n, &arr!([s("bla bla bla")])).await;
                        Functions::say_3(player, n, &arr!([s("what?")])).await;
                        Functions::npcsay(player, n, &arr!([s("bla bla bla")])).await;
                        player.message(&s("rude little gnome"));
                    }
                    5 => {
                        Functions::npcsay(player, n, &arr!([s("Nice weather we're having today"), s("But then it doesn't tend to rain much round here")])).await;
                    }
                    7 => {
                        Functions::npcsay(player, n, &arr!([s("i have a riddle for you")])).await;
                        Functions::say_3(player, n, &arr!([s("ok")])).await;
                        Functions::npcsay(player, n, &arr!([s("A tree which is planted on Monday and doubles in size each day..."), s("...is fully grown on the following sunday"), s("On what day is it half grown?")])).await;
                        Functions::say_3(player, n, &arr!([s("Erm..i'm not sure")])).await;
                        Functions::npcsay(player, n, &arr!([s("saturday"), s("you big folk really aren't the quickest")])).await;
                    }
                    8 => {
                        Functions::npcsay(player, n, &arr!([s("I worship Guthix, the god of balance"), s("He really does have exceptional co-ordination")])).await;
                    }
                    _ => {}
                }
            }
        })
    }
}
