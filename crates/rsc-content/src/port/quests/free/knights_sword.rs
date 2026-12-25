// Translated from com.openrsc.server.plugins.authentic.quests.free.KnightsSword by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub KnightsSword(KnightsSwordFields): Obj, "com.openrsc.server.plugins.authentic.quests.free.KnightsSword" [QuestInterface, TalkNpcTrigger, OpLocTrigger] {
    }
    methods {
        QUEST_INTERFACE_GET_QUEST_ID: fn(&Obj) -> i32 = |this| KnightsSword::of(this).get_quest_id();
        QUEST_INTERFACE_GET_QUEST_NAME: fn(&Obj) -> Str = |this| KnightsSword::of(this).get_quest_name();
        QUEST_INTERFACE_GET_QUEST_POINTS: fn(&Obj) -> i32 = |this| KnightsSword::of(this).get_quest_points();
        QUEST_INTERFACE_IS_MEMBERS: fn(&Obj) -> bool = |this| KnightsSword::of(this).is_members();
        QUEST_INTERFACE_HANDLE_REWARD: for<'b> fn(&'b Obj, &'b Player) -> Later<'b, ()> = |this, player| KnightsSword::of(this).handle_reward(player);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| KnightsSword::of(this).block_talk_npc(player, n);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| KnightsSword::of(this).on_talk_npc(player, n);
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, player, obj, command| KnightsSword::of(this).block_op_loc(player, obj, command);
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, player, obj, command| KnightsSword::of(this).on_op_loc(player, obj, command);
    }
}

impl KnightsSword {
    pub const VYVINS_CUPBOARD_OPEN: i32 = 175;
    pub const VYVINS_CUPBOARD_CLOSED: i32 = 174;
    pub const CUPBOARD_Y: i32 = 2454;
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn get_quest_id(&self) -> i32 {
        return ServerConstantsQuests::THE_KNIGHTS_SWORD;
    }
    pub fn get_quest_name(&self) -> Str {
        return s("The Knight's sword");
    }
    pub fn get_quest_points(&self) -> i32 {
        return Quest::THE_KNIGHTS_SWORD().get().reward().get_quest_points();
    }
    pub fn is_members(&self) -> bool {
        return false;
    }
    pub fn handle_reward<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            player.message(&s("Well done you have completed the knight's sword quest"));
            let reward: QuestReward = Quest::THE_KNIGHTS_SWORD().get().reward();
            for xp_reward in reward.get_xp_rewards().each() {
                Functions::inc_stat(player, xp_reward.get_skill().id(), Some(xp_reward.get_base_xp()), Some(xp_reward.get_var_xp()));
            }
            Functions::inc_qp(player, Some(reward.get_quest_points()), true);
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::THURGO.id() || n.get_id() == NpcId::SQUIRE.id() || n.get_id() == NpcId::SIR_VYVIN.id();
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::THURGO.id() {
                self.dwarf_dialogue(player, n).await;
            } else if n.get_id() == NpcId::SQUIRE.id() {
                self.squire_dialogue(player, n, -1).await;
            } else if n.get_id() == NpcId::SIR_VYVIN.id() {
                self.vyvin_dialogue(player, n).await;
            }
        })
    }
    pub fn vyvin_dialogue<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::say_3(player, n, &arr!([s("Hello")])).await;
            Functions::npcsay(player, n, &arr!([s("Greetings traveller")])).await;
            let options: List<Str> = List::<Str>::new();
            options.add(&s("Do you have anything to trade?"));
            options.add(&s("Why are there so many knights in this city?"));
            let option: i32 = Functions::multi_3(player, n, &options.to_array()).await;
            if option == 0 {
                Functions::npcsay(player, n, &arr!([s("No I'm sorry")])).await;
            } else if option == 1 {
                Functions::npcsay(player, n, &arr!([s("We are the White Knights of Falador"), s("We are the most powerfull order of knights in the land"), s("We are helping the king Vallance rule the kingdom"), s("As he is getting old and tired")])).await;
            } else {
            }
        })
    }
    pub fn dwarf_dialogue<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            let choices: List<Str> = List::<Str>::new();
            let goodbye_nice_day: Str = s("Have a nice day");
            let goodbye_nevermind: Str = s("Nevermind");
            match player.get_quest_stage_questinterface(&self.up()) {
                -1 => {
                    Functions::say_3(player, n, &arr!([s("Thanks for your help in getting the sword for me")])).await;
                    Functions::npcsay(player, n, &arr!([s("No worries mate")])).await;
                    if self.can_buy_cape(player) {
                        self.skillcape(player, n, &goodbye_nice_day).await;
                    }
                }
                0 => {
                    if !self.can_buy_cape(player) {
                        player.message(&s("Thurgo doesn't appear to be interested in talking"));
                    } else {
                        Functions::npcsay(player, n, &arr!([s("Eh?")])).await;
                        self.skillcape(player, n, &goodbye_nevermind).await;
                    }
                }
                1 => {
                    Functions::say_3(player, n, &arr!([s("Hello are you are an Imcando Dwarf?")])).await;
                    Functions::npcsay(player, n, &arr!([s("Yeah what about it?")])).await;
                    if self.can_buy_cape(player) {
                        self.skillcape(player, n, &goodbye_nevermind).await;
                    }
                }
                2 => {
                    if !player.get_carried_items().has_catalog_id_2(ItemId::REDBERRY_PIE.id(), &Optional::of(&Some(false))) {
                        Functions::say_3(player, n, &arr!([s("Hello are you are an Imcando Dwarf?")])).await;
                        Functions::npcsay(player, n, &arr!([s("Yeah what about it?")])).await;
                        if self.can_buy_cape(player) {
                            self.skillcape(player, n, &goodbye_nevermind).await;
                        }
                    } else {
                        choices.add(&s("Hello are you an Imcando Dwarf?"));
                        choices.add(&s("Would you like some redberry pie?"));
                        if self.can_buy_cape(player) {
                            choices.add(&s("What's that cape you've got on?"));
                        }
                        let mut option: i32 = Functions::multi_4(player, n, false, &choices.to_array()).await;
                        if option == 0 {
                            Functions::say_3(player, n, &arr!([s("Hello are you an Imcando Dwarf?")])).await;
                            Functions::npcsay(player, n, &arr!([s("Yeah what about it?")])).await;
                            option = Functions::multi_4(player, n, false, &arr!([s("Would you like some redberry  Pie?"), s("Can you make me a special sword?")])).await;
                            if option == 0 {
                                Functions::say_3(player, n, &arr!([s("Would you like some redberry Pie?")])).await;
                                self.give_pie(player, n).await;
                            } else if option == 1 {
                                Functions::say_3(player, n, &arr!([s("Can you make me a special sword?")])).await;
                                Functions::npcsay(player, n, &arr!([s("no I don't do that anymore"), s("I'm getting old")])).await;
                            }
                        } else if option == 1 {
                            Functions::say_3(player, n, &arr!([s("Would you like some redberry Pie?")])).await;
                            self.give_pie(player, n).await;
                        } else if option == 2 {
                            Functions::say_3(player, n, &arr!([s("What's that cape you've got on?")])).await;
                            self.skillcape(player, n, &s("yes")).await;
                        }
                    }
                }
                3 => {
                    Functions::say_3(player, n, &arr!([s("Can you make me a special sword?")])).await;
                    Functions::npcsay(player, n, &arr!([s("Well after you've brought me such a great pie"), s("I guess I should give it a go"), s("What sort of sword is it?")])).await;
                    Functions::say_3(player, n, &arr!([s("I need you to make a sword for one of Falador's knights"), s("He had one which was passed down through five generations"), s("But his squire has lost it"), s("So we need an identical one to replace it")])).await;
                    Functions::npcsay(player, n, &arr!([s("A Knight's sword eh?"), s("Well I'd need to know exactly how it looked"), s("Before I could make a new one"), s("All the Faladian knights used to have swords with different designs"), s("could you bring me a picture or something?")])).await;
                    Functions::say_3(player, n, &arr!([s("I'll see if I can find one"), s("I'll go and ask his squire")])).await;
                    player.update_quest_stage_questinterface_int(&self.up(), 4);
                }
                4 => {
                    if player.get_carried_items().has_catalog_id_2(ItemId::PORTRAIT.id(), &Optional::of(&Some(false))) {
                        Functions::say_3(player, n, &arr!([s("I have found a picture of the sword I would like you to make")])).await;
                        player.message(&s("You give the portrait to Thurgo"));
                        player.get_carried_items().remove(&Item::new(ItemId::PORTRAIT.id()));
                        Functions::mes(&arr!([s("Thurgo studies the portrait")]));
                        Functions::delay_1(3).await;
                        player.update_quest_stage_questinterface_int(&self.up(), 5);
                        Functions::npcsay(player, n, &arr!([s("Ok you'll need to get me some stuff for me to make this"), s("I'll need two Iron bars to make the sword to start with"), s("I'll also need an ore called blurite"), s("It's useless for making actual weapons for fighting with"), s("But I'll need some as decoration for the hilt"), s("It is a fairly rare sort of ore"), s("The only place I know where to get it"), s("Is under this cliff here"), s("But it is guarded by a very powerful ice giant"), s("Most the rocks in that clif are pretty useless"), s("Don't contain much of anything"), s("But there's definitly some blurite in there"), s("You'll need a little bit of mining experience"), s("TO be able to find it")])).await;
                        Functions::say_3(player, n, &arr!([s("Ok I'll go and find them")])).await;
                    } else {
                        Functions::npcsay(player, n, &arr!([s("Have you got a picture of the sword for me yet?")])).await;
                        Functions::say_3(player, n, &arr!([s("Sorry not yet")])).await;
                        if self.can_buy_cape(player) {
                            self.skillcape(player, n, &s("I'll go get it")).await;
                        }
                    }
                }
                5 | 6 => {
                    if player.get_carried_items().has_catalog_id_2(ItemId::FALADIAN_KNIGHTS_SWORD.id(), &Optional::of(&Some(false))) {
                        Functions::say_3(player, n, &arr!([s("Thanks for your help in getting the sword for me")])).await;
                        Functions::npcsay(player, n, &arr!([s("No worries mate")])).await;
                        if self.can_buy_cape(player) {
                            self.skillcape(player, n, &goodbye_nice_day).await;
                        }
                        return;
                    }
                    if Functions::ifheld_3(player, ItemId::IRON_BAR.id(), 2) && player.get_carried_items().has_catalog_id_2(ItemId::BLURITE_ORE.id(), &Optional::of(&Some(false))) {
                        Functions::npcsay(player, n, &arr!([s("How are you doing finding sword materials?")])).await;
                        Functions::say_3(player, n, &arr!([s("I have them all")])).await;
                        Functions::mes(&arr!([s("You give some blurite ore and two iron bars to Thurgo")]));
                        Functions::delay_1(3).await;
                        player.get_carried_items().remove(&Item::new(ItemId::IRON_BAR.id()));
                        player.get_carried_items().remove(&Item::new(ItemId::IRON_BAR.id()));
                        player.get_carried_items().remove(&Item::new(ItemId::BLURITE_ORE.id()));
                        Functions::mes(&arr!([s("Thurgo starts making a sword")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("Thurgo hammers away")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("Thurgo hammers some more")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("Thurgo hands you a sword")]));
                        Functions::delay_1(3).await;
                        Functions::give(player, ItemId::FALADIAN_KNIGHTS_SWORD.id(), 1);
                        Functions::say_3(player, n, &arr!([s("Thank you very much")])).await;
                        Functions::npcsay(player, n, &arr!([s("Just remember to call in with more pie some time")])).await;
                        player.update_quest_stage_questinterface_int(&self.up(), 6);
                    } else {
                        Functions::npcsay(player, n, &arr!([s("How are you doing finding sword materials?")])).await;
                        Functions::say_3(player, n, &arr!([s("I haven't found everything yet")])).await;
                        Functions::npcsay(player, n, &arr!([s("Well come back when you do"), s("Remember I need blurite ore and two iron bars")])).await;
                        if self.can_buy_cape(player) {
                            self.skillcape(player, n, &s("Alright, I'll be back")).await;
                        }
                    }
                }
                _ => {}
            }
        })
    }
    pub fn can_buy_cape(&self, player: &Player) -> bool {
        return false;
    }
    pub fn skillcape<'a>(&'a self, player: &'a Player, n: &'a Npc, goodbye: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if goodbye.equals_ignore_case(&s("yes")) || Functions::multi_3(player, n, &arr!([s("What's that cape you've got on?"), goodbye.clone()])).await == 0 {
                Functions::npcsay(player, n, &arr!([s("This is the Smithing cape"), s("Trusted only with masters of metalworking"), s("Like me"), s("I see that you have also mastered smithing"), s("I will sell you a Smithing cape for 99,000 coins")])).await;
                if Functions::multi_3(player, n, &arr!([s("Sounds fair"), s("No way")])).await == 0 {
                    if player.get_carried_items().get_inventory().count_id(ItemId::COINS.id()) >= 99000 {
                        Functions::mes(&arr!([s("Thurgo takes your coins")]));
                        Functions::delay_1(3).await;
                        if player.get_carried_items().remove(&Item::new_int_int(ItemId::COINS.id(), 99000)) > -1 {
                            Functions::mes(&arr!([s("And hands you a Smithing cape")]));
                            Functions::delay_1(3).await;
                            Functions::give(player, ItemId::SMITHING_CAPE.id(), 1);
                            Functions::npcsay(player, n, &arr!([s("Don't lose this"), s("This cape will allow you save some coal while smelting")])).await;
                        }
                    } else {
                        Functions::npcsay(player, n, &arr!([s("Sorry mate, you don't have enough coins")])).await;
                    }
                }
            }
        })
    }
    pub fn give_pie<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::mes(&arr!([s("Thurgo's eyes light up")]));
            Functions::delay_1(3).await;
            Functions::npcsay(player, n, &arr!([s("I'd never say no to a redberry pie")])).await;
            Functions::npcsay(player, n, &arr!([s("It's great stuff")])).await;
            if !player.get_carried_items().has_catalog_id_2(ItemId::REDBERRY_PIE.id(), &Optional::of(&Some(false))) {
                Functions::say_3(player, n, &arr!([s("Well that's too bad, because I don't have any")])).await;
                Functions::mes(&arr!([s("Thurgo does not look impressed")]));
                Functions::delay_1(3).await;
            } else {
                Functions::mes(&arr!([s("You hand over the pie")]));
                Functions::delay_1(3).await;
                player.get_carried_items().remove(&Item::new(ItemId::REDBERRY_PIE.id()));
                player.update_quest_stage_questinterface_int(&self.up(), 3);
                Functions::mes(&arr!([s("Thurgo eats the pie")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("Thurgo pats his stomach")]));
                Functions::delay_1(3).await;
                Functions::npcsay(player, n, &arr!([s("By Guthix that was good pie"), s("Anyone who makes pie like that has gotta be alright")])).await;
            }
        })
    }
    pub fn squire_dialogue<'a>(&'a self, player: &'a Player, n: &'a Npc, c_id: i32) -> Later<'a, ()> {
        Box::pin(async move {
            if c_id == -1 {
                match player.get_quest_stage_questinterface(&self.up()) {
                    -1 => {
                        Functions::npcsay(player, n, &arr!([s("Hello friend"), s("thanks for your help before"), s("Vyvin never even realised it was a different sword")])).await;
                    }
                    0 => {
                        Functions::npcsay(player, n, &arr!([s("Hello I am the squire to Sir Vyvin")])).await;
                        let mut option: i32 = Functions::multi_3(player, n, &arr!([s("And how is life as a squire?"), s("Wouldn't you prefer to be a squire for me?")])).await;
                        if option == 0 {
                            Functions::npcsay(player, n, &arr!([s("Well Sir Vyvin is a good guy to work for"), s("However I'm in a spot of trouble today"), s("I've gone and lost Sir Vyvin's sword")])).await;
                            option = Functions::multi_3(player, n, &arr!([s("Do you know where you lost it?"), s("I can make a new sword if you like"), s("Is he angry?")])).await;
                            if option == 0 {
                                Functions::npcsay(player, n, &arr!([s("Well now if I knew that"), s("It wouldn't be lost,now would it?")])).await;
                                self.squire_dialogue(player, n, KnightsSwordSquire::MAIN).await;
                            } else if option == 1 {
                                self.squire_dialogue(player, n, KnightsSwordSquire::NEW_SWORD).await;
                            } else if option == 2 {
                                self.squire_dialogue(player, n, KnightsSwordSquire::ANGRY).await;
                            }
                        } else if option == 1 {
                            Functions::npcsay(player, n, &arr!([s("No, sorry I'm loyal to Vyvin")])).await;
                        }
                    }
                    1 | 2 | 3 => {
                        Functions::npcsay(player, n, &arr!([s("So how are you doing getting a sword?")])).await;
                        Functions::say_3(player, n, &arr!([s("I'm still looking for Imcando dwarves")])).await;
                    }
                    4 => {
                        Functions::npcsay(player, n, &arr!([s("So how are you doing getting a sword?")])).await;
                        Functions::say_3(player, n, &arr!([s("I've found an Imcando dwarf"), s("But he needs a picture of the sword before he can make it")])).await;
                        Functions::npcsay(player, n, &arr!([s("A picture eh?"), s("The only one I can think of is in a small portrait of Sir Vyvin's father"), s("Sir Vyvin keeps it in a cupboard in his room I think")])).await;
                    }
                    5 | 6 => {
                        if player.get_carried_items().has_catalog_id_2(ItemId::FALADIAN_KNIGHTS_SWORD.id(), &Optional::of(&Some(false))) {
                            Functions::say_3(player, n, &arr!([s("I have retrieved your sword for you")])).await;
                            Functions::npcsay(player, n, &arr!([s("Thankyou, Thankyou"), s("I was seriously worried I'd have to own up to Sir Vyvin")])).await;
                            player.message(&s("You give the sword to the squire"));
                            player.get_carried_items().remove(&Item::new(ItemId::FALADIAN_KNIGHTS_SWORD.id()));
                            player.send_quest_complete(self.get_quest_id()).await;
                        } else {
                            Functions::npcsay(player, n, &arr!([s("So how are you doing getting a sword?")])).await;
                            Functions::say_3(player, n, &arr!([s("I've found a dwarf who will make the sword"), s("I've just got to find the materials for it now")])).await;
                        }
                    }
                    _ => {}
                }
            }
            match c_id {
                KnightsSwordSquire::MAIN => {
                    let option: i32 = Functions::multi_4(player, n, false, &arr!([s("Well do you know the vague area you lost it?"), s("I can make a new sword if you like"), s("Well the kingdom is fairly abundant with swords"), s("Is he angry?")])).await;
                    if option == 0 {
                        Functions::say_3(player, n, &arr!([s("Well do you know the vague area you lost it in?")])).await;
                        self.squire_dialogue(player, n, KnightsSwordSquire::LOST_IT).await;
                    } else if option == 1 {
                        Functions::say_3(player, n, &arr!([s("I can make a new sword if you like")])).await;
                        self.squire_dialogue(player, n, KnightsSwordSquire::NEW_SWORD).await;
                    } else if option == 2 {
                        Functions::say_3(player, n, &arr!([s("Well the kingdom is fairly abundant with swords")])).await;
                        self.squire_dialogue(player, n, KnightsSwordSquire::ABUNDANT).await;
                    } else if option == 3 {
                        Functions::say_3(player, n, &arr!([s("Is he angry?")])).await;
                        self.squire_dialogue(player, n, KnightsSwordSquire::ANGRY).await;
                    }
                }
                KnightsSwordSquire::LOST_IT => {
                    Functions::npcsay(player, n, &arr!([s("No I was carrying it for him all the way from where he had it stored in Lumbridge"), s("It must have slipped from my pack during the trip"), s("And you know what people are like these days"), s("Someone will have just picked it up and kept it for themselves")])).await;
                    let option1: i32 = Functions::multi_3(player, n, &arr!([s("I can make a new sword if you like"), s("Well the kingdom is fairly abundant with swords"), s("Well I hope you find it soon")])).await;
                    if option1 == 0 {
                        self.squire_dialogue(player, n, KnightsSwordSquire::NEW_SWORD).await;
                    } else if option1 == 1 {
                        self.squire_dialogue(player, n, KnightsSwordSquire::ABUNDANT).await;
                    } else if option1 == 2 {
                        self.squire_dialogue(player, n, KnightsSwordSquire::FIND_IT).await;
                    }
                }
                KnightsSwordSquire::NEW_SWORD => {
                    Functions::npcsay(player, n, &arr!([s("Thanks for the offer"), s("I'd be surprised if you could though")])).await;
                    self.squire_dialogue(player, n, KnightsSwordSquire::DWARF_CHAT).await;
                }
                KnightsSwordSquire::ABUNDANT => {
                    Functions::npcsay(player, n, &arr!([s("Yes you can get bronze swords anywhere"), s("But this isn't any old sword")])).await;
                    self.squire_dialogue(player, n, KnightsSwordSquire::DWARF_CHAT).await;
                }
                KnightsSwordSquire::ANGRY => {
                    Functions::npcsay(player, n, &arr!([s("He doesn't know yet"), s("I was hoping I could think of something to do"), s("Before he does find out"), s("But I find myself at a loss")])).await;
                    self.squire_dialogue(player, n, KnightsSwordSquire::MAIN).await;
                }
                KnightsSwordSquire::FIND_IT => {
                    Functions::npcsay(player, n, &arr!([s("Yes me too"), s("I'm not looking forward to telling Vyvin I've lost it"), s("He's going to want it for the parade next week as well")])).await;
                }
                KnightsSwordSquire::DWARF_CHAT => {
                    Functions::npcsay(player, n, &arr!([s("The thing is,this sword is a family heirloom"), s("It has been passed down through Vyvin's family for five generations"), s("It was originally made by the Imcando Dwarves"), s("Who were a particularly skilled tribe of dwarven smiths"), s("I doubt anyone could make it in the style they do")])).await;
                    let option11: i32 = Functions::multi_3(player, n, &arr!([s("So would these dwarves make another one?"), s("Well I hope you find it soon")])).await;
                    if option11 == 0 {
                        Functions::npcsay(player, n, &arr!([s("I'm not a hundred percent sure the Imcando tribe exists anymore"), s("I should think Reldo the palace librarian in Varrock will know"), s("He has done a lot of research on the races of Runescape"), s("I don't suppose you could try and track down the Imcando dwarves for me?"), s("I've got so much work to do")])).await;
                        let option2: i32 = Functions::multi_3(player, n, &arr!([s("Ok I'll give it a go"), s("No I've got lots of mining work to do")])).await;
                        if option2 == 0 {
                            Functions::npcsay(player, n, &arr!([s("Thankyou very much"), s("As I say the best place to start should be with Reldo")])).await;
                            player.update_quest_stage_questinterface_int(&self.up(), 1);
                        }
                    } else if option11 == 1 {
                        self.squire_dialogue(player, n, KnightsSwordSquire::FIND_IT).await;
                    }
                }
                _ => {}
            }
        })
    }
    pub fn block_op_loc(&self, player: &Player, obj: &GameObject, command: &Str) -> bool {
        return (obj.get_id() == KnightsSword::VYVINS_CUPBOARD_OPEN || obj.get_id() == KnightsSword::VYVINS_CUPBOARD_CLOSED) && obj.get_y() == KnightsSword::CUPBOARD_Y && obj.get_x() == 318;
    }
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            let n: Npc = player.get_world().get_npc_5(NpcId::SIR_VYVIN.id(), 316, 320, 2454, 2459);
            if (obj.get_id() == KnightsSword::VYVINS_CUPBOARD_OPEN || obj.get_id() == KnightsSword::VYVINS_CUPBOARD_CLOSED) && obj.get_y() == KnightsSword::CUPBOARD_Y && obj.get_x() == 318 {
                if command.equals_ignore_case(&s("open")) {
                    Functions::open_cupboard(obj, player, KnightsSword::VYVINS_CUPBOARD_OPEN);
                } else if command.equals_ignore_case(&s("close")) {
                    Functions::close_cupboard(obj, player, KnightsSword::VYVINS_CUPBOARD_CLOSED);
                } else {
                    if !n.is_null() {
                        if !n.is_busy() {
                            Functions::npcsay(player, &n, &arr!([s("Hey what are you doing?"), s("That's my cupboard")])).await;
                            Functions::mes(&arr!([s("Maybe you need to get someone to distract Sir Vyvin for you")]));
                            Functions::delay_1(3).await;
                        } else {
                            if player.get_carried_items().has_catalog_id_2(ItemId::PORTRAIT.id(), &Optional::of(&Some(false))) || player.get_quest_stage_questinterface(&self.up()) < 4 {
                                player.message(&s("There is just a load of junk in here"));
                                return;
                            }
                            player.message(&s("You find a small portrait in here which you take"));
                            Functions::give(player, ItemId::PORTRAIT.id(), 1);
                        }
                    }
                }
            }
        })
    }
}

class! {
    pub KnightsSwordSquire(KnightsSwordSquireFields): Obj, "com.openrsc.server.plugins.authentic.quests.free.KnightsSword$Squire" [] {
        outer: KnightsSword,
    }
    methods {
    }
}

impl KnightsSwordSquire {
    pub const ANGRY: i32 = 6;
    pub const DWARF_CHAT: i32 = 5;
    pub const ABUNDANT: i32 = 4;
    pub const FIND_IT: i32 = 3;
    pub const NEW_SWORD: i32 = 2;
    pub const LOST_IT: i32 = 1;
    pub const MAIN: i32 = 0;
    pub fn new(outer: &KnightsSword) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.init();
        this
    }
    pub fn init(&self) {
    }
}
