// Translated from com.openrsc.server.plugins.authentic.npcs.ardougne.west.Mourner by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Mourner(MournerFields): Obj, "com.openrsc.server.plugins.authentic.npcs.ardougne.west.Mourner" [TalkNpcTrigger] {
    }
    methods {
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| Mourner::of(this).on_talk_npc(player, n);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| Mourner::of(this).block_talk_npc(player, n);
    }
}

impl Mourner {
    #[allow(non_snake_case)]
    pub fn MOURNER_444() -> &'static Field<i32> {
        static_field!(i32 = NpcId::MOURNER_BYALRENA.id())
    }
    #[allow(non_snake_case)]
    pub fn MOURNER_451() -> &'static Field<i32> {
        static_field!(i32 = NpcId::MOURNER_BYENTRANCE.id())
    }
    #[allow(non_snake_case)]
    pub fn MOURNER_445() -> &'static Field<i32> {
        static_field!(i32 = NpcId::MOURNER_WESTARDOUGNE.id())
    }
    #[allow(non_snake_case)]
    pub fn HEAD_MOURNER() -> &'static Field<i32> {
        static_field!(i32 = NpcId::HEAD_MOURNER.id())
    }
    #[allow(non_snake_case)]
    pub fn DOOR_MOURNER() -> &'static Field<i32> {
        static_field!(i32 = NpcId::MOURNER_DOOR.id())
    }
    #[allow(non_snake_case)]
    pub fn ATTACK_MOURNER() -> &'static Field<i32> {
        static_field!(i32 = NpcId::MOURNER_ATTACK.id())
    }
    #[allow(non_snake_case)]
    pub fn ILL_MOURNER() -> &'static Field<i32> {
        static_field!(i32 = NpcId::MOURNER_ILL.id())
    }
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn head_mourner_dialogue<'a>(&'a self, player: &'a Player, n: &'a Npc, chosen_option: i32) -> Later<'a, ()> {
        Box::pin(async move {
            if chosen_option == 0 {
                Functions::say_3(player, n, &arr!([s("I need clearance to enter a plague house")])).await;
                Functions::say_3(player, n, &arr!([s("It's in the southeast corner of west ardougne")])).await;
                Functions::npcsay(player, n, &arr!([s("You must be nuts, absolutely not")])).await;
                let submenu: i32 = Functions::multi_3(player, n, &arr!([s("There's a kidnap victim inside"), s("I've got a gasmask though"), s("Yes I'm utterly crazy")])).await;
                if submenu == 0 {
                    Functions::npcsay(player, n, &arr!([s("Well they're as good as dead already then"), s("No point trying to save them")])).await;
                } else if submenu == 1 {
                    Functions::npcsay(player, n, &arr!([s("It's not regulation"), s("Anyway you're not properly trained to deal with the plague")])).await;
                    Functions::say_3(player, n, &arr!([s("How do I get trained")])).await;
                    Functions::npcsay(player, n, &arr!([s("It requires a strict 18 months of training")])).await;
                    Functions::say_3(player, n, &arr!([s("I don't have that sort of time")])).await;
                } else if submenu == 2 {
                    Functions::npcsay(player, n, &arr!([s("You waste my time"), s("I have much work to do")])).await;
                }
            } else if chosen_option == 1 {
                Functions::say_3(player, n, &arr!([s("So what's a mourner?")])).await;
                Functions::npcsay(player, n, &arr!([s("We're working for King Luthas of East ardougne"), s("Trying to contain the accursed plague sweeping west Ardougne"), s("We also do our best to ease these peoples suffering"), s("We're nicknamed mourners"), s("because we spend a lot of time at plague victims funerals"), s("no one else is allowed to risk the funerals"), s("It's a demanding job"), s("And we get little thanks from the people here")])).await;
            } else if chosen_option == 2 {
                Functions::say_3(player, n, &arr!([s("I've not got the plague though")])).await;
                Functions::npcsay(player, n, &arr!([s("Can't risk you being a carrier"), s("that protective clothing you have"), s("isn't regulation issue"), s("It won't meet safety standards")])).await;
            } else if chosen_option == 3 {
                Functions::say_3(player, n, &arr!([s("I'm looking for a woman named Elena")])).await;
                Functions::npcsay(player, n, &arr!([s("ah yes I've heard of her"), s("A missionary I believe"), s("She must be mad coming over here voluntarily"), s("I hear rumours she has probably caught the plague now"), s("Very tragic stupid waste of life")])).await;
            }
        })
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == Mourner::MOURNER_444().get() {
                match player.get_quest_stage(ServerConstantsQuests::PLAGUE_CITY) {
                    0 => {
                        Functions::say_3(player, n, &arr!([s("hello there")])).await;
                        Functions::npcsay(player, n, &arr!([s("Do you a have problem traveller?")])).await;
                        Functions::say_3(player, n, &arr!([s("no i just wondered why your wearing that outfit"), s("is it fancy dress?")])).await;
                        Functions::npcsay(player, n, &arr!([s("no it's for protection")])).await;
                        Functions::say_3(player, n, &arr!([s("protection from what")])).await;
                        Functions::npcsay(player, n, &arr!([s("the plague of course")])).await;
                    }
                    1 => {
                        Functions::say_3(player, n, &arr!([s("hello")])).await;
                        Functions::npcsay(player, n, &arr!([s("what do you want?")])).await;
                        let menu: i32 = Functions::multi_3(player, n, &arr!([s("who are you?"), s("nothing just being polite")])).await;
                        if menu == 0 {
                            Functions::npcsay(player, n, &arr!([s("I'm a mourner"), s("it's my job to help heal the plague victims of west ardougne"), s("and to make sure the disease is contained")])).await;
                            Functions::say_3(player, n, &arr!([s("who pays you?")])).await;
                            Functions::npcsay(player, n, &arr!([s("we feel as the kings henchmen it's our duty to help the people of ardougne")])).await;
                            Functions::say_3(player, n, &arr!([s("very noble of you")])).await;
                            Functions::npcsay(player, n, &arr!([s("if you come down with any symptoms such as a flu or nightmares"), s("let me know immediately")])).await;
                        } else if menu == 1 {
                            Functions::npcsay(player, n, &arr!([s("hmm ok then"), s("be on your way")])).await;
                        }
                    }
                    2 => {
                        if player.get_cache().has_key(&s("soil_soften")) {
                            Functions::say_3(player, n, &arr!([s("hello")])).await;
                            Functions::npcsay(player, n, &arr!([s("what are you up to with old man Edmond?")])).await;
                            Functions::say_3(player, n, &arr!([s("nothing, we've just been chatting")])).await;
                            Functions::npcsay(player, n, &arr!([s("what about, his daughter?")])).await;
                            Functions::say_3(player, n, &arr!([s("oh, you know about that then")])).await;
                            Functions::npcsay(player, n, &arr!([s("we know about everything that goes on in ardougne"), s("we have to if we are to contain the plague")])).await;
                            Functions::say_3(player, n, &arr!([s("have you seen his daughter recently")])).await;
                            Functions::npcsay(player, n, &arr!([s("i imagine she's caught the plague"), s("either way she won't be allowed out of west Ardougne"), s("The risk is to great")])).await;
                            return;
                        }
                        Functions::say_3(player, n, &arr!([s("hello")])).await;
                        Functions::npcsay(player, n, &arr!([s("are you ok")])).await;
                        Functions::say_3(player, n, &arr!([s("yes I'm fine thanks")])).await;
                        Functions::npcsay(player, n, &arr!([s("have you experienced any plague symptoms?")])).await;
                        let menu_opt: i32 = Functions::multi_4(player, n, false, &arr!([s("What are the symptoms?"), s("No i feel fine"), s("No, but tell me where did the plague come from?")])).await;
                        if menu_opt == 0 {
                            Functions::say_3(player, n, &arr!([s("What are the symptoms?")])).await;
                            Functions::npcsay(player, n, &arr!([s("firstly you'll come down with a heavy flu"), s("this is usually followed by horrifying nightmares")])).await;
                            Functions::say_3(player, n, &arr!([s("i used to have nightmares when i was younger")])).await;
                            Functions::npcsay(player, n, &arr!([s("not like these i assure you"), s("soon after a thick black liquid will seep from your nose and eyes")])).await;
                            Functions::say_3(player, n, &arr!([s("yuck!")])).await;
                            Functions::npcsay(player, n, &arr!([s("when it get's to this stage there's nothing we can do for you")])).await;
                        } else if menu_opt == 1 {
                            Functions::say_3(player, n, &arr!([s("no i feel fine")])).await;
                            Functions::npcsay(player, n, &arr!([s("well if you take a turn for the worse let me know straight away")])).await;
                            Functions::say_3(player, n, &arr!([s("can you cure it then?")])).await;
                            Functions::npcsay(player, n, &arr!([s("no"), s("but you will have to be treated")])).await;
                            Functions::say_3(player, n, &arr!([s("treated?")])).await;
                            Functions::npcsay(player, n, &arr!([s("we have to take measures to contain the disease"), s("that's why you must let us know immediately if you take a turn for the worst")])).await;
                        } else if menu_opt == 2 {
                            Functions::say_3(player, n, &arr!([s("no, but tell me where did the plague come from")])).await;
                            Functions::npcsay(player, n, &arr!([s("many put it down to the low living standards of the west ardougnians"), s("however this is not the case"), s("the truth is the king Tyras of west ardougne"), s("unknowingly brought the plague into his kingdom"), s("when returning from one of his visits to the darklands in the north west")])).await;
                        }
                    }
                    3 => {
                        Functions::say_3(player, n, &arr!([s("hello there")])).await;
                        Functions::npcsay(player, n, &arr!([s("been digging have we?")])).await;
                        Functions::say_3(player, n, &arr!([s("what do you mean!")])).await;
                        Functions::npcsay(player, n, &arr!([s("your hands are covered in mud")])).await;
                        Functions::say_3(player, n, &arr!([s("oh that"), s("I've just been helping Edmond with his allotment")])).await;
                        Functions::npcsay(player, n, &arr!([s("funny, you don't look like the gardening type")])).await;
                        Functions::say_3(player, n, &arr!([s("oh no, i love gardening"), s("it's my favourite pass time")])).await;
                    }
                    4 => {
                        Functions::say_3(player, n, &arr!([s("hello there")])).await;
                        Functions::npcsay(player, n, &arr!([s("what are you up to?")])).await;
                        Functions::say_3(player, n, &arr!([s("what do you mean?")])).await;
                        Functions::npcsay(player, n, &arr!([s("you and that Edmond fella"), s("you're looking very suspicious")])).await;
                        Functions::say_3(player, n, &arr!([s("we're just gardening"), s("have you heard any news about west ardougne?")])).await;
                        Functions::npcsay(player, n, &arr!([s("just the usual"), s("everyone's sick or dying"), s("I'm furious at king tyras for bringing this plague to our lands")])).await;
                    }
                    5 | 6 | 7 | 8 | 9 | 10 | 11 | -1 => {
                        Functions::say_3(player, n, &arr!([s("hello")])).await;
                        Functions::npcsay(player, n, &arr!([s("what are you up to?")])).await;
                        Functions::say_3(player, n, &arr!([s("nothing")])).await;
                        Functions::npcsay(player, n, &arr!([s("i don't trust you")])).await;
                        Functions::say_3(player, n, &arr!([s("you don't have to")])).await;
                        Functions::npcsay(player, n, &arr!([s("if i find that you attempting to cross the wall"), s("I'll make sure you never return")])).await;
                    }
                    _ => {}
                }
            }
            if n.get_id() == Mourner::MOURNER_451().get() {
                let mut menu: i32 = 0;
                match player.get_quest_stage(ServerConstantsQuests::PLAGUE_CITY) {
                    0 | 1 => {
                        Functions::say_3(player, n, &arr!([s("hello there")])).await;
                        Functions::npcsay(player, n, &arr!([s("can I help you?")])).await;
                        Functions::say_3(player, n, &arr!([s("what are you doing?")])).await;
                        Functions::npcsay(player, n, &arr!([s("I'm guarding the border to west ardougne"), s("no one except us mourners can pass through")])).await;
                        Functions::say_3(player, n, &arr!([s("why?")])).await;
                        Functions::npcsay(player, n, &arr!([s("the plague of course"), s("we can't risk cross contamination")])).await;
                        menu = Functions::multi_4(player, n, false, &arr!([s("What brought the plague to ardougne?"), s("What are the symptoms of the plague?"), s("Ok then see you around")])).await;
                        if menu == 0 {
                            Functions::say_3(player, n, &arr!([s("what brought the plague to ardougne?")])).await;
                            Functions::npcsay(player, n, &arr!([s("it's all down to king tyras of west ardougne"), s("rather than protecting his people"), s("he spends his time in the lands to the west"), s("when he returned last he brought the plague with him"), s("then left before the problem became serious")])).await;
                            Functions::say_3(player, n, &arr!([s("does he know how bad the situation is now?")])).await;
                            Functions::npcsay(player, n, &arr!([s("if he did he wouldn't care"), s("i believe he wants his people to suffer"), s("he's an evil man")])).await;
                            Functions::say_3(player, n, &arr!([s("isn't that treason?")])).await;
                            Functions::npcsay(player, n, &arr!([s("he's not my king")])).await;
                        } else if menu == 1 {
                            Functions::say_3(player, n, &arr!([s("what are the symptoms of the plague?")])).await;
                            Functions::npcsay(player, n, &arr!([s("the first signs are typical flu symptoms"), s("these tend to be followed by severe nightmares"), s("horrifying hallucinations which drive many to madness")])).await;
                            Functions::say_3(player, n, &arr!([s("sounds nasty")])).await;
                            Functions::npcsay(player, n, &arr!([s("it gets worse"), s("next the victims blood supply changes into a thick black tar like liquid"), s("at this point they're past help"), s("their skin is cold to the touch"), s("the victim is now brain dead"), s("their body however lives on driven by the virus"), s("roaming like a zombie"), s("spreading itself further wherever possible")])).await;
                            Functions::say_3(player, n, &arr!([s("I think I've heard enough")])).await;
                        } else if menu == 2 {
                            Functions::say_3(player, n, &arr!([s("ok then see you around")])).await;
                            Functions::npcsay(player, n, &arr!([s("maybe")])).await;
                        }
                    }
                    2 => {
                        Functions::say_3(player, n, &arr!([s("hello there")])).await;
                        Functions::npcsay(player, n, &arr!([s("can i help you?")])).await;
                        Functions::say_3(player, n, &arr!([s("just being polite")])).await;
                        Functions::npcsay(player, n, &arr!([s("I'm not here to chat"), s("sorry, what is it you do?"), s("i protect people like you from the plague")])).await;
                        Functions::say_3(player, n, &arr!([s("how?")])).await;
                        Functions::npcsay(player, n, &arr!([s("by making sure no one crosses the wall")])).await;
                        Functions::say_3(player, n, &arr!([s("what if they do")])).await;
                        Functions::npcsay(player, n, &arr!([s("then they must be treated immediately")])).await;
                        Functions::say_3(player, n, &arr!([s("treated?")])).await;
                        Functions::npcsay(player, n, &arr!([s("any west ardougnians which cross the wall"), s("must be detained and disposed of safely")])).await;
                        Functions::say_3(player, n, &arr!([s("sound's like nasty work")])).await;
                        Functions::npcsay(player, n, &arr!([s("some find it hard"), s("personally i quite enjoy it")])).await;
                        menu = Functions::multi_4(player, n, false, &arr!([s("what brought the plague to ardougne"), s("what are the symptoms of the plague"), s("you're a very sick man")])).await;
                        if menu == 0 {
                            Functions::say_3(player, n, &arr!([s("what brought the plague to ardougne?")])).await;
                            Functions::npcsay(player, n, &arr!([s("it's all down to king tyras of west ardougne"), s("rather than protecting his people"), s("he spends his time in the lands to the west"), s("when he returned last he brought the plague with him"), s("then left before the problem became serious")])).await;
                            Functions::say_3(player, n, &arr!([s("does he know how bad the situation is now?")])).await;
                            Functions::npcsay(player, n, &arr!([s("if he did he wouldn't care"), s("i believe he wants his people to suffer"), s("he's an evil man")])).await;
                            Functions::say_3(player, n, &arr!([s("isn't that treason?")])).await;
                            Functions::npcsay(player, n, &arr!([s("he's not my king")])).await;
                        } else if menu == 1 {
                            Functions::say_3(player, n, &arr!([s("what are the symptoms of the plague?")])).await;
                            Functions::npcsay(player, n, &arr!([s("the first signs are typical flu symptoms"), s("these tend to be followed by severe nightmares"), s("horrifying hallucinations which drive many to madness")])).await;
                            Functions::say_3(player, n, &arr!([s("sounds nasty")])).await;
                            Functions::npcsay(player, n, &arr!([s("it gets worse"), s("next the victims blood supply changes into a thick black tar like liquid"), s("at this point they're past help"), s("their skin is cold to the touch"), s("the victim is now brain dead"), s("their body however lives on driven by the virus"), s("roaming like a zombie"), s("spreading itself further wherever possible")])).await;
                            Functions::say_3(player, n, &arr!([s("I think I've heard enough")])).await;
                        } else if menu == 2 {
                            Functions::say_3(player, n, &arr!([s("you're a very sick man")])).await;
                            Functions::npcsay(player, n, &arr!([s("What? I'm pretty sure I haven't caught the plague yet")])).await;
                        }
                    }
                    3 => {
                        Functions::say_3(player, n, &arr!([s("hello")])).await;
                        Functions::npcsay(player, n, &arr!([s("what do you want")])).await;
                        Functions::say_3(player, n, &arr!([s("so how did you get into this line of work?")])).await;
                        Functions::npcsay(player, n, &arr!([s("as king lanthas's henchmen"), s("it is our duty to protect his people")])).await;
                        Functions::say_3(player, n, &arr!([s("i thought that was the job of the paladins")])).await;
                        Functions::npcsay(player, n, &arr!([s("their swords and armour have no effect on the plague")])).await;
                        menu = Functions::multi_4(player, n, false, &arr!([s("what brought the plague to ardougne?"), s("what are the symptoms of the plague?"), s("well keep up the good work")])).await;
                        if menu == 0 {
                            Functions::say_3(player, n, &arr!([s("what brought the plague to ardougne?")])).await;
                            Functions::npcsay(player, n, &arr!([s("it's all down to king tyras of west ardougne"), s("rather than protecting his people"), s("he spends his time in the lands to the west"), s("when he returned last he brought the plague with him"), s("then left before the problem became serious")])).await;
                            Functions::say_3(player, n, &arr!([s("does he know how bad the situation is now?")])).await;
                            Functions::npcsay(player, n, &arr!([s("if he did he wouldn't care"), s("i believe he wants his people to suffer"), s("he's an evil man")])).await;
                            Functions::say_3(player, n, &arr!([s("isn't that treason?")])).await;
                            Functions::npcsay(player, n, &arr!([s("he's not my king")])).await;
                        } else if menu == 1 {
                            Functions::say_3(player, n, &arr!([s("what are the symptoms of the plague?")])).await;
                            Functions::npcsay(player, n, &arr!([s("the first signs are typical flu symptoms"), s("these tend to be followed by severe nightmares"), s("horrifying hallucinations which drive many to madness")])).await;
                            Functions::say_3(player, n, &arr!([s("sounds nasty")])).await;
                            Functions::npcsay(player, n, &arr!([s("it gets worse"), s("next the victims blood supply changes into a thick black tar like liquid"), s("at this point they're past help"), s("their skin is cold to the touch"), s("the victim is now brain dead"), s("their body however lives on driven by the virus"), s("roaming like a zombie"), s("spreading itself further wherever possible")])).await;
                            Functions::say_3(player, n, &arr!([s("I think I've heard enough")])).await;
                        } else if menu == 2 {
                            Functions::say_3(player, n, &arr!([s("well keep up the good work")])).await;
                            Functions::npcsay(player, n, &arr!([s("will do")])).await;
                        }
                    }
                    4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | -1 => {
                        Functions::say_3(player, n, &arr!([s("hi")])).await;
                        Functions::npcsay(player, n, &arr!([s("what are you up to?")])).await;
                        Functions::say_3(player, n, &arr!([s("just sight seeing")])).await;
                        Functions::npcsay(player, n, &arr!([s("this is no place for sight seeing"), s("don't you know there's been a plague outbreak?")])).await;
                        Functions::say_3(player, n, &arr!([s("yes i had heard")])).await;
                        Functions::npcsay(player, n, &arr!([s("then i suggest you leave as soon as you can")])).await;
                        menu = Functions::multi_4(player, n, false, &arr!([s("What brought the plague to ardougne?"), s("What are the symptoms of the plague?"), s("thanks for the advice")])).await;
                        if menu == 0 {
                            Functions::say_3(player, n, &arr!([s("what brought the plague to ardougne?")])).await;
                            Functions::npcsay(player, n, &arr!([s("it's all down to king tyras of west ardougne"), s("rather than protecting his people"), s("he spends his time in the lands to the west"), s("when he returned last he brought the plague with him"), s("then left before the problem became serious")])).await;
                            Functions::say_3(player, n, &arr!([s("does he know how bad the situation is now?")])).await;
                            Functions::npcsay(player, n, &arr!([s("if he did he wouldn't care"), s("i believe he wants his people to suffer"), s("he's an evil man")])).await;
                            Functions::say_3(player, n, &arr!([s("isn't that treason?")])).await;
                            Functions::npcsay(player, n, &arr!([s("he's not my king")])).await;
                        } else if menu == 1 {
                            Functions::say_3(player, n, &arr!([s("what are the symptoms of the plague?")])).await;
                            Functions::npcsay(player, n, &arr!([s("the first signs are typical flu symptoms"), s("these tend to be followed by severe nightmares"), s("horrifying hallucinations which drive many to madness")])).await;
                            Functions::say_3(player, n, &arr!([s("sounds nasty")])).await;
                            Functions::npcsay(player, n, &arr!([s("it gets worse"), s("next the victims blood supply changes into a thick black tar like liquid"), s("at this point they're past help"), s("their skin is cold to the touch"), s("the victim is now brain dead"), s("their body however lives on driven by the virus"), s("roaming like a zombie"), s("spreading itself further wherever possible")])).await;
                            Functions::say_3(player, n, &arr!([s("I think I've heard enough")])).await;
                        } else if menu == 2 {
                            Functions::say_3(player, n, &arr!([s("thanks for the advice")])).await;
                        }
                    }
                    _ => {}
                }
            }
            if n.get_id() == Mourner::MOURNER_445().get() || n.get_id() == Mourner::HEAD_MOURNER().get() {
                if n.get_id() == Mourner::HEAD_MOURNER().get() {
                    Functions::npcsay(player, n, &arr!([s("How did you did get into West Ardougne?"), s("Ah well you'll have to stay"), s("Can't risk you spreading the plague outside")])).await;
                } else {
                    Functions::npcsay(player, n, &arr!([s("hmm how did you did get over here?"), s("You're not one of this rabble"), s("Ah well you'll have to stay"), s("Can't risk you going back now")])).await;
                }
                let options: List<Str> = List::<Str>::new();
                if player.get_quest_stage(ServerConstantsQuests::PLAGUE_CITY) >= 9 && n.get_id() == Mourner::HEAD_MOURNER().get() {
                    options.add(&s("I need clearance to enter a plague house"));
                }
                options.add(&s("so what's a mourner?"));
                options.add(&s("I've not got the plague though"));
                if player.get_quest_stage(ServerConstantsQuests::PLAGUE_CITY) >= 0 {
                    options.add(&s("I'm looking for a woman named Elena"));
                }
                let final_options: Array<Str> = Array::<Str>::new(options.size());
                let menu: i32 = Functions::multi_4(player, n, false, &options.to_array_in(&final_options)).await;
                if player.get_quest_stage(ServerConstantsQuests::PLAGUE_CITY) >= 9 && n.get_id() == Mourner::HEAD_MOURNER().get() {
                    self.head_mourner_dialogue(player, n, menu).await;
                } else {
                    if menu >= 0 {
                        self.head_mourner_dialogue(player, n, menu + 1).await;
                    }
                }
            }
            if n.get_id() == Mourner::DOOR_MOURNER().get() {
                if player.get_cache().has_key(&s("rotten_apples")) {
                    Functions::say_3(player, n, &arr!([s("hello there")])).await;
                    Functions::npcsay(player, n, &arr!([s("oh dear oh dear"), s("i feel terrible, i think it was the stew")])).await;
                    Functions::say_3(player, n, &arr!([s("you should be more careful with your ingredients")])).await;
                    if !player.get_carried_items().get_equipment().has_equipped(ItemId::DOCTORS_GOWN.id()) {
                        Functions::npcsay(player, n, &arr!([s("i need a doctor"), s("the nurses' hut is to the south west"), s("go now and bring us a doctor, that's an order")])).await;
                    } else {
                        Functions::npcsay(player, n, &arr!([s("there is one mourner who's really sick resting upstairs"), s("you should see to him first")])).await;
                        Functions::say_3(player, n, &arr!([s("ok i'll see what i can do")])).await;
                    }
                } else if player.get_quest_stage(ServerConstantsQuests::BIOHAZARD) != 0 {
                    Functions::say_3(player, n, &arr!([s("hello"), s("are these the mourner quarters?")])).await;
                    Functions::npcsay(player, n, &arr!([s("yes, why?, what do you want?")])).await;
                    Functions::say_3(player, n, &arr!([s("i need to go inside")])).await;
                    Functions::npcsay(player, n, &arr!([s("they'll be busy feasting all day")])).await;
                    Functions::say_3(player, n, &arr!([s("really, even with the food shortages in west ardounge")])).await;
                    Functions::npcsay(player, n, &arr!([s("we've no food shortage, just the civilians")])).await;
                    let menu: i32 = Functions::multi_3(player, n, &arr!([s("can i join the feast?"), s("you should be ashamed of yourself"), s("well, enjoy your meal")])).await;
                    if menu == 0 {
                        Functions::npcsay(player, n, &arr!([s("don't be so obsurd")])).await;
                        Functions::say_3(player, n, &arr!([s("but why not?")])).await;
                        Functions::npcsay(player, n, &arr!([s("because i don't like your face")])).await;
                    } else if menu == 1 {
                        Functions::say_3(player, n, &arr!([s("there are families here starving, you should be protecting them")])).await;
                        Functions::npcsay(player, n, &arr!([s("that sounds like a lot of hard work"), s("i tell you what, i'll give it some consideration while i'm enjoying my stew")])).await;
                    } else if menu == 2 {
                        Functions::npcsay(player, n, &arr!([s("we will, oh and if you get hungry..."), s("..there are some rotten apples around the corner - help yourself!")])).await;
                    }
                } else {
                    player.message(&s("the mourner doesn't feel like talking"));
                }
            }
            if n.get_id() == Mourner::ATTACK_MOURNER().get() {
                if !player.get_carried_items().get_equipment().has_equipped(ItemId::DOCTORS_GOWN.id()) {
                    Functions::npcsay(player, n, &arr!([s("how did you get in here?"), s("this is a restricted area")])).await;
                    n.set_chasing(player);
                } else {
                    Functions::say_3(player, n, &arr!([s("hello")])).await;
                    Functions::npcsay(player, n, &arr!([s("hello doc, i feel terrible"), s("i think it was the stew")])).await;
                    Functions::say_3(player, n, &arr!([s("be more careful with your ingredients next time")])).await;
                }
            }
            if n.get_id() == Mourner::ILL_MOURNER().get() {
                if player.get_quest_stage(ServerConstantsQuests::BIOHAZARD) > 4 {
                    Functions::mes(&arr!([s("the mourner is sick")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("he doesn't feel like talking")]));
                    Functions::delay_1(3).await;
                    return;
                }
                Functions::say_3(player, n, &arr!([s("hello there")])).await;
                Functions::npcsay(player, n, &arr!([s("you're here at last"), s("i don't know what i've eaten"), s("but i feel like i'm on death's door")])).await;
                Functions::say_3(player, n, &arr!([s("hmm... interesting, sounds like food poisoning")])).await;
                Functions::npcsay(player, n, &arr!([s("yes, i'd figured that out already"), s("what can you give me to help")])).await;
                let menu: i32 = Functions::multi_3(player, n, &arr!([s("just hold your breath and count to ten"), s("the best i can do is pray for you"), s("there's nothing i can do, it's fatal")])).await;
                if menu == 0 {
                    Functions::npcsay(player, n, &arr!([s("what, how will that help?"), s("what kind of doctor are you?")])).await;
                    Functions::say_3(player, n, &arr!([s("erm .. i'm new, i just started")])).await;
                    Functions::npcsay(player, n, &arr!([s("you're no doctor")])).await;
                    n.start_combat(player);
                } else if menu == 1 {
                    Functions::npcsay(player, n, &arr!([s("prey for me?"), s("you're no doctor"), s("an impostor")])).await;
                    n.start_combat(player);
                } else if menu == 2 {
                    Functions::npcsay(player, n, &arr!([s("no, i'm too young to die"), s("i've never even had a girlfriend")])).await;
                    Functions::say_3(player, n, &arr!([s("that's life for you")])).await;
                    Functions::npcsay(player, n, &arr!([s("wait a minute, where's your equipment?")])).await;
                    Functions::say_3(player, n, &arr!([s("it's..erm , at home")])).await;
                    Functions::npcsay(player, n, &arr!([s("you're no doctor")])).await;
                    n.start_combat(player);
                }
            }
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        if n.get_id() == Mourner::MOURNER_451().get() || n.get_id() == Mourner::MOURNER_444().get() || n.get_id() == Mourner::MOURNER_445().get() || n.get_id() == Mourner::HEAD_MOURNER().get() || n.get_id() == Mourner::DOOR_MOURNER().get() || n.get_id() == Mourner::ATTACK_MOURNER().get() || n.get_id() == Mourner::ILL_MOURNER().get() {
            return true;
        }
        return false;
    }
}
