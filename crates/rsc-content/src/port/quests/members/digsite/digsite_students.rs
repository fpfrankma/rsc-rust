// Translated from com.openrsc.server.plugins.authentic.quests.members.digsite.DigsiteStudents by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub DigsiteStudents(DigsiteStudentsFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.digsite.DigsiteStudents" [TalkNpcTrigger, UseNpcTrigger] {
    }
    methods {
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| DigsiteStudents::of(this).block_talk_npc(player, n);
        USE_NPC_TRIGGER_BLOCK_USE_NPC: fn(&Obj, &Player, &Npc, &Item) -> bool = |this, player, npc, item| DigsiteStudents::of(this).block_use_npc(player, npc, item);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| DigsiteStudents::of(this).on_talk_npc(player, n);
        USE_NPC_TRIGGER_ON_USE_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc, &'b Item) -> Later<'b, ()> = |this, player, npc, item| DigsiteStudents::of(this).on_use_npc(player, npc, item);
    }
}

impl DigsiteStudents {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::STUDENT_ORANGE.id() || n.get_id() == NpcId::STUDENT_PURPLE.id() || n.get_id() == NpcId::STUDENT_GREEN.id();
    }
    pub fn block_use_npc(&self, player: &Player, npc: &Npc, item: &Item) -> bool {
        return (npc.get_id() == NpcId::STUDENT_ORANGE.id() || npc.get_id() == NpcId::STUDENT_PURPLE.id() || npc.get_id() == NpcId::STUDENT_GREEN.id()) && (item.get_catalog_id() == ItemId::CRACKED_ROCK_SAMPLE.id() || item.get_catalog_id() == ItemId::ROCK_SAMPLE_ORANGE.id() || item.get_catalog_id() == ItemId::ROCK_SAMPLE_PURPLE.id() || item.get_catalog_id() == ItemId::ROCK_SAMPLE_GREEN.id()) && !item.get_noted();
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::STUDENT_ORANGE.id() {
                match player.get_quest_stage(ServerConstantsQuests::DIGSITE) {
                    0 | 1 => {
                        Functions::say_3(player, n, &arr!([s("Hello there")])).await;
                        Functions::npcsay(player, n, &arr!([s("Hello there, as you can see I am a student")])).await;
                        Functions::say_3(player, n, &arr!([s("What are you doing here ?")])).await;
                        Functions::npcsay(player, n, &arr!([s("Oh I'm studying for the earth sciences exam")])).await;
                        Functions::say_3(player, n, &arr!([s("Interesting....perhaps I should study it as well...")])).await;
                    }
                    2 => {
                        Functions::say_3(player, n, &arr!([s("Hello there")])).await;
                        if player.get_cache().has_key(&s("student_orange_c")) {
                            Functions::npcsay(player, n, &arr!([s("How's it going ?")])).await;
                            Functions::say_3(player, n, &arr!([s("There are more exam questions I'm stuck on")])).await;
                            Functions::npcsay(player, n, &arr!([s("Hey, i'll tell you what I've learned, that may help"), s("The elligible people to use the digsite are:"), s("All that have passed the appropriate earth sciences exams")])).await;
                            Functions::say_3(player, n, &arr!([s("Thanks for the information")])).await;
                        } else if player.get_cache().has_key(&s("student_orange_s")) {
                            if player.get_carried_items().has_catalog_id_2(ItemId::ROCK_SAMPLE_ORANGE.id(), &Optional::of(&Some(false))) {
                                self.give_rock(player, n).await;
                            } else {
                                Functions::say_3(player, n, &arr!([s("How's the study going ?")])).await;
                                Functions::npcsay(player, n, &arr!([s("I'm getting there"), s("Have you found my rock sample yet ?")])).await;
                                Functions::say_3(player, n, &arr!([s("No sorry, not yet")])).await;
                                Functions::npcsay(player, n, &arr!([s("Oh dear, I hope it didn't fall into the stream"), s("I might never find it again...")])).await;
                            }
                        } else {
                            Functions::say_3(player, n, &arr!([s("Can you help me with the earth sciences exams at all?")])).await;
                            Functions::npcsay(player, n, &arr!([s("I can't do anything unless I find my rock sample")])).await;
                            Functions::say_3(player, n, &arr!([s("Hey this rings a bell")])).await;
                            Functions::npcsay(player, n, &arr!([s("?")])).await;
                            Functions::say_3(player, n, &arr!([s("So if I find it you'll help me ?")])).await;
                            Functions::npcsay(player, n, &arr!([s("I sure will")])).await;
                            Functions::say_3(player, n, &arr!([s("Any ideas where it may be ?")])).await;
                            Functions::npcsay(player, n, &arr!([s("All I remember is that I was working near the tents when I lost it...")])).await;
                            Functions::say_3(player, n, &arr!([s("Okay I'll see what I can do ")])).await;
                            player.get_cache().store(&s("student_orange_s"), Some(true));
                        }
                    }
                    3 => {
                        Functions::say_3(player, n, &arr!([s("Hello there")])).await;
                        Functions::npcsay(player, n, &arr!([s("How's it going ?")])).await;
                        Functions::say_3(player, n, &arr!([s("There are more exam questions I'm stuck on")])).await;
                        Functions::npcsay(player, n, &arr!([s("Hey, i'll tell you what I've learned, that may help"), s("Correct sample transportation:"), s("Samples taken in rough form, kept only in sealed containers")])).await;
                        Functions::say_3(player, n, &arr!([s("Thanks for the information")])).await;
                        if !player.get_cache().has_key(&s("student_orange_exam2")) {
                            player.get_cache().store(&s("student_orange_exam2"), Some(true));
                        }
                    }
                    4 => {
                        Functions::say_3(player, n, &arr!([s("Hello there")])).await;
                        Functions::npcsay(player, n, &arr!([s("How's it going ?")])).await;
                        Functions::say_3(player, n, &arr!([s("There are more exam questions I'm stuck on")])).await;
                        Functions::npcsay(player, n, &arr!([s("Hey, i'll tell you what I've learned, that may help"), s("The proper technique for handling bones is:"), s("Handle bones very carefully, and keep away from other samples")])).await;
                        Functions::say_3(player, n, &arr!([s("Thanks for the information")])).await;
                        if !player.get_cache().has_key(&s("student_orange_exam3")) {
                            player.get_cache().store(&s("student_orange_exam3"), Some(true));
                        }
                    }
                    5 => {
                        Functions::say_3(player, n, &arr!([s("Hello there")])).await;
                        Functions::npcsay(player, n, &arr!([s("Thanks a lot for finding my rock sample"), s("See you again")])).await;
                    }
                    6 | -1 => {
                        Functions::npcsay(player, n, &arr!([s("Hey it's the great explorer!"), s("Well done for finding the altar")])).await;
                    }
                    _ => {}
                }
            } else if n.get_id() == NpcId::STUDENT_GREEN.id() {
                match player.get_quest_stage(ServerConstantsQuests::DIGSITE) {
                    0 | 1 => {
                        Functions::say_3(player, n, &arr!([s("Hello there")])).await;
                        Functions::npcsay(player, n, &arr!([s("Oh hi, i'm studying hard for an exam")])).await;
                        Functions::say_3(player, n, &arr!([s("What exam is that ?")])).await;
                        Functions::npcsay(player, n, &arr!([s("It's the earth sciences exam")])).await;
                        Functions::say_3(player, n, &arr!([s("Interesting....")])).await;
                    }
                    2 => {
                        Functions::say_3(player, n, &arr!([s("Hello there")])).await;
                        if player.get_cache().has_key(&s("student_green_c")) {
                            Functions::npcsay(player, n, &arr!([s("How's it going ?")])).await;
                            Functions::say_3(player, n, &arr!([s("I need more help with the exam")])).await;
                            Functions::npcsay(player, n, &arr!([s("Well okay, this is what I have learned since I last spoke to you..."), s("The study of earthsciences is:"), s("The study of the earth, It's contents and It's history")])).await;
                            Functions::say_3(player, n, &arr!([s("Okay I'll remember that")])).await;
                        } else if player.get_cache().has_key(&s("student_green_s")) {
                            if player.get_carried_items().has_catalog_id_2(ItemId::ROCK_SAMPLE_GREEN.id(), &Optional::of(&Some(false))) {
                                self.give_rock(player, n).await;
                            } else {
                                Functions::say_3(player, n, &arr!([s("How's the study going ?")])).await;
                                Functions::npcsay(player, n, &arr!([s("Very well thanks"), s("Have you found my rock sample yet ?")])).await;
                                Functions::say_3(player, n, &arr!([s("No sorry, not yet")])).await;
                                Functions::npcsay(player, n, &arr!([s("Oh well..."), s("I am sure it's been picked up"), s("Couldn't you try looking through some pockets ?")])).await;
                            }
                        } else {
                            Functions::say_3(player, n, &arr!([s("Can you help me with the earth sciences exams at all?")])).await;
                            Functions::npcsay(player, n, &arr!([s("Well...maybe I will if you help me with something")])).await;
                            Functions::say_3(player, n, &arr!([s("What's that ?")])).await;
                            Functions::npcsay(player, n, &arr!([s("I have lost my rock sample")])).await;
                            Functions::say_3(player, n, &arr!([s("What does it look like ?")])).await;
                            Functions::npcsay(player, n, &arr!([s("Err....like a rock!")])).await;
                            Functions::say_3(player, n, &arr!([s("Well that's not too helpful"), s("Can you remember where you last had it ?")])).await;
                            Functions::npcsay(player, n, &arr!([s("It was around here for sure"), s("Maybe someone picked it up ?")])).await;
                            Functions::say_3(player, n, &arr!([s("Okay I'll have a look for you")])).await;
                            player.get_cache().store(&s("student_green_s"), Some(true));
                        }
                    }
                    3 => {
                        Functions::say_3(player, n, &arr!([s("Hello there")])).await;
                        Functions::npcsay(player, n, &arr!([s("How's it going ?")])).await;
                        Functions::say_3(player, n, &arr!([s("I need more help with the exam")])).await;
                        Functions::npcsay(player, n, &arr!([s("Well okay, this is what I have learned since I last spoke to you..."), s("Correct rockpick usage:"), s("Always handle with care, strike the rock cleanly on it's cleaving point")])).await;
                        Functions::say_3(player, n, &arr!([s("Okay I'll remember that")])).await;
                        if !player.get_cache().has_key(&s("student_green_exam2")) {
                            player.get_cache().store(&s("student_green_exam2"), Some(true));
                        }
                    }
                    4 => {
                        Functions::say_3(player, n, &arr!([s("Hello there")])).await;
                        Functions::npcsay(player, n, &arr!([s("How's it going ?")])).await;
                        Functions::say_3(player, n, &arr!([s("I need more help with the exam")])).await;
                        Functions::npcsay(player, n, &arr!([s("Well okay, this is what I have learned since I last spoke to you..."), s("Specimen brush use:"), s("Brush carefully and slowly, using short strokes")])).await;
                        Functions::say_3(player, n, &arr!([s("Okay I'll remember that")])).await;
                        if !player.get_cache().has_key(&s("student_green_exam3")) {
                            player.get_cache().store(&s("student_green_exam3"), Some(true));
                        }
                    }
                    5 => {
                        Functions::say_3(player, n, &arr!([s("Hello there")])).await;
                        Functions::npcsay(player, n, &arr!([s("Thanks for your help, I'll pass these exams yet!"), s("See you later")])).await;
                    }
                    6 | -1 => {
                        Functions::npcsay(player, n, &arr!([s("Oh hi again"), s("News of your find has spread fast"), s("You are quite famous around here now")])).await;
                    }
                    _ => {}
                }
            } else if n.get_id() == NpcId::STUDENT_PURPLE.id() {
                match player.get_quest_stage(ServerConstantsQuests::DIGSITE) {
                    0 | 1 => {
                        Functions::say_3(player, n, &arr!([s("Hello there")])).await;
                        Functions::npcsay(player, n, &arr!([s("Hi there, I'm studying for the earth sciences exam")])).await;
                        Functions::say_3(player, n, &arr!([s("Interesting....This exam seems to be a popular one!")])).await;
                    }
                    2 => {
                        Functions::say_3(player, n, &arr!([s("Hello there")])).await;
                        if player.get_cache().has_key(&s("student_purple_c")) {
                            Functions::npcsay(player, n, &arr!([s("How's it going ?")])).await;
                            Functions::say_3(player, n, &arr!([s("I am stuck on some more exam questions")])).await;
                            Functions::npcsay(player, n, &arr!([s("Okay, I'll tell you my latest notes..."), s("The proper health and safety points are:"), s("Gloves and boots to be worn at all times, proper tools must be used")])).await;
                            Functions::say_3(player, n, &arr!([s("Great, thanks for your advice")])).await;
                        } else if player.get_cache().has_key(&s("student_purple_s")) {
                            if player.get_carried_items().has_catalog_id_2(ItemId::ROCK_SAMPLE_PURPLE.id(), &Optional::of(&Some(false))) {
                                self.give_rock(player, n).await;
                            } else {
                                Functions::say_3(player, n, &arr!([s("How's the study going ?")])).await;
                                Functions::npcsay(player, n, &arr!([s("Very well thanks"), s("Have you found my rock sample yet ?")])).await;
                                Functions::say_3(player, n, &arr!([s("No sorry, not yet")])).await;
                                Functions::npcsay(player, n, &arr!([s("I'm sure it's just outside the digsite somewhere...")])).await;
                            }
                        } else {
                            Functions::say_3(player, n, &arr!([s("Can you help me with the exams at all?")])).await;
                            Functions::npcsay(player, n, &arr!([s("I can if you help me...")])).await;
                            Functions::say_3(player, n, &arr!([s("How can I do that")])).await;
                            Functions::npcsay(player, n, &arr!([s("I have lost my rock sample")])).await;
                            Functions::say_3(player, n, &arr!([s("What you as well ?")])).await;
                            Functions::npcsay(player, n, &arr!([s("Err, yes it's gone somewhere")])).await;
                            Functions::say_3(player, n, &arr!([s("Do you know where you dropped it ?")])).await;
                            Functions::npcsay(player, n, &arr!([s("Well, I was doing a lot of walking that day..."), s("Oh yes, that's right..."), s("We were studying ceramics in fact"), s("I found some pottery..."), s("And it seemed to match the design that is on those large urns..."), s("...I was in the process of checking this out"), s("And when we got back to the centre..."), s("My rock sample had gone")])).await;
                            Functions::say_3(player, n, &arr!([s("Leave it to me, I'll find it")])).await;
                            Functions::npcsay(player, n, &arr!([s("Oh great!")])).await;
                            player.get_cache().store(&s("student_purple_s"), Some(true));
                        }
                    }
                    3 => {
                        Functions::say_3(player, n, &arr!([s("Hello there")])).await;
                        Functions::npcsay(player, n, &arr!([s("How's it going ?")])).await;
                        Functions::say_3(player, n, &arr!([s("I am stuck on some more exam questions")])).await;
                        Functions::npcsay(player, n, &arr!([s("Okay, I'll tell you my latest notes..."), s("Finds handling:"), s("Finds must be carefully handled, and gloves worn")])).await;
                        Functions::say_3(player, n, &arr!([s("Great, thanks for your advice")])).await;
                        if !player.get_cache().has_key(&s("student_purple_exam2")) {
                            player.get_cache().store(&s("student_purple_exam2"), Some(true));
                        }
                    }
                    4 => {
                        if player.get_cache().has_key(&s("student_purple_exam3")) {
                            Functions::say_3(player, n, &arr!([s("Hello there")])).await;
                            Functions::npcsay(player, n, &arr!([s("Hi, the opal looks magnificent"), s("Thanks for everything you've done for me")])).await;
                        } else if player.get_cache().has_key(&s("student_purple_opal")) {
                            Functions::say_3(player, n, &arr!([s("Hello there")])).await;
                            Functions::npcsay(player, n, &arr!([s("Oh hi again"), s("Did you bring me the opal ?")])).await;
                            if player.get_carried_items().has_catalog_id_2(ItemId::UNCUT_OPAL.id(), &Optional::of(&Some(false))) {
                                Functions::say_3(player, n, &arr!([s("Would that opal look like this by any chance ?")])).await;
                                player.get_carried_items().remove(&Item::new(ItemId::UNCUT_OPAL.id()));
                                player.get_cache().store(&s("student_purple_exam3"), Some(true));
                                player.get_cache().remove(&s("student_purple_opal"));
                                Functions::npcsay(player, n, &arr!([s("Wow, great you've found one"), s("This will look beautiful set in my necklace"), s("Thanks for that, now I'll tell you what I know..."), s("Sample preparation:"), s("Samples cleaned and carried only in specimen jars")])).await;
                                Functions::say_3(player, n, &arr!([s("Great, thanks for your advice")])).await;
                            } else {
                                Functions::say_3(player, n, &arr!([s("I haven't found one yet")])).await;
                                Functions::npcsay(player, n, &arr!([s("Oh well, tell me when you do")])).await;
                            }
                        } else {
                            Functions::say_3(player, n, &arr!([s("Hello there")])).await;
                            Functions::npcsay(player, n, &arr!([s("What, you want more help ?")])).await;
                            Functions::say_3(player, n, &arr!([s("Err... yes please!")])).await;
                            Functions::npcsay(player, n, &arr!([s("Well.. it's going to cost you...")])).await;
                            Functions::say_3(player, n, &arr!([s("Oh, well how much ?")])).await;
                            Functions::npcsay(player, n, &arr!([s("I'll tell you what I would like..."), s("A precious stone, I don't find many of these"), s("My favourite is an opal, they are beautiful"), s("...Just like me"), s("Tee hee hee !")])).await;
                            Functions::say_3(player, n, &arr!([s("Err... okay I'll see what I can do")])).await;
                            if !player.get_cache().has_key(&s("student_purple_opal")) {
                                player.get_cache().store(&s("student_purple_opal"), Some(true));
                            }
                        }
                    }
                    5 => {
                        Functions::say_3(player, n, &arr!([s("Hello there")])).await;
                        Functions::npcsay(player, n, &arr!([s("Thanks for your help, I'll pass these exams yet!"), s("See you later")])).await;
                    }
                    6 | -1 => {
                        Functions::npcsay(player, n, &arr!([s("Hi there"), s("Thanks again, hey maybe I'll be asking you"), s("For help next time..."), s("It seems you are something of an expert now !")])).await;
                    }
                    _ => {}
                }
            }
        })
    }
    pub fn give_rock<'a>(&'a self, player: &'a Player, npc: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if npc.get_id() == NpcId::STUDENT_ORANGE.id() {
                Functions::say_3(player, npc, &arr!([s("Look what I found")])).await;
                player.get_carried_items().remove(&Item::new(ItemId::ROCK_SAMPLE_ORANGE.id()));
                player.get_cache().store(&s("student_orange_c"), Some(true));
                player.get_cache().remove(&s("student_orange_s"));
                Functions::npcsay(player, npc, &arr!([s("Excellent!"), s("I'm so happy"), s("Let me now help you with your exams..."), s("The elligible people to use the digsite are:"), s("All that have passed the appropriate earth sciences exams")])).await;
                Functions::say_3(player, npc, &arr!([s("Thanks for the information")])).await;
            } else if npc.get_id() == NpcId::STUDENT_GREEN.id() {
                Functions::say_3(player, npc, &arr!([s("Hi, is this your rock sample ?")])).await;
                player.get_carried_items().remove(&Item::new(ItemId::ROCK_SAMPLE_GREEN.id()));
                player.get_cache().store(&s("student_green_c"), Some(true));
                player.get_cache().remove(&s("student_green_s"));
                Functions::npcsay(player, npc, &arr!([s("Oh wow! you've found it!"), s("Thank you so much"), s("I'll be glad to tell you what I know about the exam"), s("The study of earthsciences is:"), s("The study of the earth, It's contents and It's history")])).await;
                Functions::say_3(player, npc, &arr!([s("Okay I'll remember that")])).await;
            } else if npc.get_id() == NpcId::STUDENT_PURPLE.id() {
                Functions::say_3(player, npc, &arr!([s("Guess what I found ?")])).await;
                player.get_carried_items().remove(&Item::new(ItemId::ROCK_SAMPLE_PURPLE.id()));
                player.get_cache().store(&s("student_purple_c"), Some(true));
                player.get_cache().remove(&s("student_purple_s"));
                Functions::npcsay(player, npc, &arr!([s("Hey! my sample!"), s("Thanks ever so much"), s("Let me help you with those questions now"), s("The proper health and safety points are:"), s("Gloves and boots to be worn at all times, proper tools must be used")])).await;
                Functions::say_3(player, npc, &arr!([s("Great, thanks for your advice")])).await;
            }
        })
    }
    pub fn on_use_npc<'a>(&'a self, player: &'a Player, npc: &'a Npc, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            let mut c_id: i32 = 0;
            let mut d_id: i32 = DigsiteStudentsRockDialogue::NONE;
            if item.get_catalog_id() == ItemId::CRACKED_ROCK_SAMPLE.id() {
                d_id = DigsiteStudentsRockDialogue::CRACKED_ROCK;
            } else if npc.get_id() == NpcId::STUDENT_ORANGE.id() {
                c_id = if player.get_quest_stage(ServerConstantsQuests::DIGSITE) >= 3 || player.get_quest_stage(ServerConstantsQuests::DIGSITE) == -1 || player.get_cache().has_key(&s("student_orange_c")) { DigsiteStudentsProgress::GAVE_ROCK } else { if player.get_cache().has_key(&s("student_orange_s")) { DigsiteStudentsProgress::REQUESTED_ROCK } else { DigsiteStudentsProgress::NOT_STARTED } };
                if c_id == DigsiteStudentsProgress::REQUESTED_ROCK {
                    if item.get_catalog_id() == ItemId::ROCK_SAMPLE_ORANGE.id() {
                        self.give_rock(player, npc).await;
                    } else {
                        d_id = DigsiteStudentsRockDialogue::INCORRECT_ROCK;
                    }
                } else if c_id == DigsiteStudentsProgress::NOT_STARTED {
                    if item.get_catalog_id() == ItemId::ROCK_SAMPLE_ORANGE.id() {
                        Functions::mes(&arr!([s("I am not sure why I am giving this rock to the student...")]));
                        Functions::delay_1(3).await;
                    } else {
                        Functions::mes(&arr!([s("Perhaps I should speak to him first")]));
                        Functions::delay_1(3).await;
                    }
                } else {
                    if item.get_catalog_id() == ItemId::ROCK_SAMPLE_ORANGE.id() {
                        d_id = DigsiteStudentsRockDialogue::ALREADY_GAVE;
                    } else {
                        d_id = DigsiteStudentsRockDialogue::INCORRECT_ROCK;
                    }
                }
            } else if npc.get_id() == NpcId::STUDENT_GREEN.id() {
                c_id = if player.get_quest_stage(ServerConstantsQuests::DIGSITE) >= 3 || player.get_quest_stage(ServerConstantsQuests::DIGSITE) == -1 || player.get_cache().has_key(&s("student_green_c")) { DigsiteStudentsProgress::GAVE_ROCK } else { if player.get_cache().has_key(&s("student_green_s")) { DigsiteStudentsProgress::REQUESTED_ROCK } else { DigsiteStudentsProgress::NOT_STARTED } };
                if c_id == DigsiteStudentsProgress::REQUESTED_ROCK {
                    if item.get_catalog_id() == ItemId::ROCK_SAMPLE_GREEN.id() {
                        self.give_rock(player, npc).await;
                    } else {
                        d_id = DigsiteStudentsRockDialogue::INCORRECT_ROCK;
                    }
                } else if c_id == DigsiteStudentsProgress::NOT_STARTED {
                    if item.get_catalog_id() == ItemId::ROCK_SAMPLE_GREEN.id() {
                        Functions::mes(&arr!([s("I am not sure why I am giving this rock to the student...")]));
                        Functions::delay_1(3).await;
                    } else {
                        Functions::mes(&arr!([s("Perhaps I should speak to him first")]));
                        Functions::delay_1(3).await;
                    }
                } else {
                    if item.get_catalog_id() == ItemId::ROCK_SAMPLE_GREEN.id() {
                        d_id = DigsiteStudentsRockDialogue::ALREADY_GAVE;
                    } else {
                        d_id = DigsiteStudentsRockDialogue::INCORRECT_ROCK;
                    }
                }
            } else if npc.get_id() == NpcId::STUDENT_PURPLE.id() {
                c_id = if player.get_quest_stage(ServerConstantsQuests::DIGSITE) >= 3 || player.get_quest_stage(ServerConstantsQuests::DIGSITE) == -1 || player.get_cache().has_key(&s("student_purple_c")) { DigsiteStudentsProgress::GAVE_ROCK } else { if player.get_cache().has_key(&s("student_purple_s")) { DigsiteStudentsProgress::REQUESTED_ROCK } else { DigsiteStudentsProgress::NOT_STARTED } };
                if c_id == DigsiteStudentsProgress::REQUESTED_ROCK {
                    if item.get_catalog_id() == ItemId::ROCK_SAMPLE_PURPLE.id() {
                        self.give_rock(player, npc).await;
                    } else {
                        d_id = DigsiteStudentsRockDialogue::INCORRECT_ROCK;
                    }
                } else if c_id == DigsiteStudentsProgress::NOT_STARTED {
                    if item.get_catalog_id() == ItemId::ROCK_SAMPLE_PURPLE.id() {
                        Functions::mes(&arr!([s("I am not sure why I am giving this rock to the student...")]));
                        Functions::delay_1(3).await;
                    } else {
                        Functions::mes(&arr!([s("Perhaps I should speak to her first")]));
                        Functions::delay_1(3).await;
                    }
                } else {
                    if item.get_catalog_id() == ItemId::ROCK_SAMPLE_PURPLE.id() {
                        d_id = DigsiteStudentsRockDialogue::ALREADY_GAVE;
                    } else {
                        d_id = DigsiteStudentsRockDialogue::INCORRECT_ROCK;
                    }
                }
            }
            if d_id == DigsiteStudentsRockDialogue::ALREADY_GAVE {
                Functions::npcsay(player, npc, &arr!([s("Uh? you've already given me my rock sample back!")])).await;
            } else if d_id == DigsiteStudentsRockDialogue::INCORRECT_ROCK || d_id == DigsiteStudentsRockDialogue::CRACKED_ROCK {
                player.player_server_message(MessageType::QUEST, &s("You give the rock sample to the student"));
                Functions::say_3(player, npc, &arr!([s("Is this your sample ?")])).await;
                if d_id == DigsiteStudentsRockDialogue::INCORRECT_ROCK {
                    Functions::npcsay(player, npc, &arr!([s("Oh dear, no it's not"), s("It looks a bit like this, but not the same...")])).await;
                } else if d_id == DigsiteStudentsRockDialogue::CRACKED_ROCK {
                    if npc.get_id() == NpcId::STUDENT_GREEN.id() {
                        Functions::npcsay(player, npc, &arr!([s("This ? oh no..."), s("mine wasn't in two pieces")])).await;
                    } else if npc.get_id() == NpcId::STUDENT_ORANGE.id() {
                        Functions::npcsay(player, npc, &arr!([s("This broken rock ?"), s("I hope not!")])).await;
                    } else if npc.get_id() == NpcId::STUDENT_PURPLE.id() {
                        Functions::npcsay(player, npc, &arr!([s("This one cracked ?"), s("don't think so.")])).await;
                    }
                }
            }
        })
    }
}

class! {
    pub DigsiteStudentsRockDialogue(DigsiteStudentsRockDialogueFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.digsite.DigsiteStudents$RockDialogue" [] {
        outer: DigsiteStudents,
    }
    methods {
    }
}

impl DigsiteStudentsRockDialogue {
    pub const NONE: i32 = -1;
    pub const ALREADY_GAVE: i32 = 0;
    pub const INCORRECT_ROCK: i32 = 1;
    pub const CRACKED_ROCK: i32 = 2;
    pub fn new(outer: &DigsiteStudents) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.init();
        this
    }
    pub fn init(&self) {
    }
}

class! {
    pub DigsiteStudentsProgress(DigsiteStudentsProgressFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.digsite.DigsiteStudents$Progress" [] {
        outer: DigsiteStudents,
    }
    methods {
    }
}

impl DigsiteStudentsProgress {
    pub const NOT_STARTED: i32 = 0;
    pub const REQUESTED_ROCK: i32 = 1;
    pub const GAVE_ROCK: i32 = 2;
    pub fn new(outer: &DigsiteStudents) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.init();
        this
    }
    pub fn init(&self) {
    }
}
