// Translated from com.openrsc.server.plugins.authentic.quests.members.digsite.DigsiteExpert by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub DigsiteExpert(DigsiteExpertFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.digsite.DigsiteExpert" [QuestInterface, TalkNpcTrigger, UseNpcTrigger] {
    }
    methods {
        QUEST_INTERFACE_GET_QUEST_ID: fn(&Obj) -> i32 = |this| DigsiteExpert::of(this).get_quest_id();
        QUEST_INTERFACE_GET_QUEST_NAME: fn(&Obj) -> Str = |this| DigsiteExpert::of(this).get_quest_name();
        QUEST_INTERFACE_GET_QUEST_POINTS: fn(&Obj) -> i32 = |this| DigsiteExpert::of(this).get_quest_points();
        QUEST_INTERFACE_IS_MEMBERS: fn(&Obj) -> bool = |this| DigsiteExpert::of(this).is_members();
        QUEST_INTERFACE_HANDLE_REWARD: for<'b> fn(&'b Obj, &'b Player) -> Later<'b, ()> = |this, player| DigsiteExpert::of(this).handle_reward(player);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| DigsiteExpert::of(this).block_talk_npc(player, n);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| DigsiteExpert::of(this).on_talk_npc(player, n);
        USE_NPC_TRIGGER_BLOCK_USE_NPC: fn(&Obj, &Player, &Npc, &Item) -> bool = |this, player, n, i| DigsiteExpert::of(this).block_use_npc(player, n, i);
        USE_NPC_TRIGGER_ON_USE_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc, &'b Item) -> Later<'b, ()> = |this, player, n, i| DigsiteExpert::of(this).on_use_npc(player, n, i);
    }
}

impl DigsiteExpert {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn get_quest_id(&self) -> i32 {
        return ServerConstantsQuests::DIGSITE;
    }
    pub fn get_quest_name(&self) -> Str {
        return s("Digsite (members)");
    }
    pub fn get_quest_points(&self) -> i32 {
        return Quest::DIGSITE().get().reward().get_quest_points();
    }
    pub fn is_members(&self) -> bool {
        return true;
    }
    pub fn handle_reward<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            player.message(&s("Congratulations, you have finished the digsite quest"));
            let reward: QuestReward = Quest::DIGSITE().get().reward();
            Functions::inc_qp(player, Some(reward.get_quest_points()), true);
            for xp_reward in reward.get_xp_rewards().each() {
                Functions::inc_stat(player, xp_reward.get_skill().id(), Some(xp_reward.get_base_xp()), Some(xp_reward.get_var_xp()));
            }
            player.get_cache().remove(&s("winch_rope_2"));
            player.get_cache().remove(&s("winch_rope_1"));
            player.get_cache().remove(&s("digsite_winshaft"));
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::ARCHAEOLOGICAL_EXPERT.id();
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::ARCHAEOLOGICAL_EXPERT.id() {
                match player.get_quest_stage(ServerConstantsQuests::DIGSITE) {
                    -1 => {
                        Functions::npcsay(player, n, &arr!([s("Hello again"), s("I am now studying this mysterious altar and its inhabitants"), s("The markings are strange, but it refers to a god I have never"), s("heard of before named Zaros. It must be some pagan superstition."), s("That was a great find, who knows what other secrets"), s("Lie buried beneath the surface of our land...")])).await;
                    }
                    0 | 1 | 2 | 3 | 4 | 5 | 6 => {
                        Functions::say_3(player, n, &arr!([s("Hello, who are you ?")])).await;
                        Functions::npcsay(player, n, &arr!([s("Good day to you"), s("My name is Terry balando"), s("I am an expert on digsite finds"), s("I am employed by the museum in varrock"), s("To oversee all finds in this digsite"), s("Anything you find must be reported to me")])).await;
                        Functions::say_3(player, n, &arr!([s("Oh, okay if I find anything of interest I will bring it here")])).await;
                        Functions::npcsay(player, n, &arr!([s("Very good"), s("Can I help you at all ?")])).await;
                        let menu: i32 = Functions::multi_4(player, n, false, &arr!([s("I have something I need checking out"), s("No thanks"), s("Can you tell me anything about the digsite?")])).await;
                        if menu == 0 {
                            Functions::say_3(player, n, &arr!([s("I have something I need checking out")])).await;
                            Functions::npcsay(player, n, &arr!([s("Okay, give it to me and I'll have a look for you")])).await;
                        } else if menu == 1 {
                            Functions::say_3(player, n, &arr!([s("No thanks")])).await;
                            Functions::npcsay(player, n, &arr!([s("Good, let me know if you find anything unusual")])).await;
                        } else if menu == 2 {
                            Functions::say_3(player, n, &arr!([s("Can you tell me anything about the digsite ?")])).await;
                            Functions::npcsay(player, n, &arr!([s("Yes indeed, I am currently studying the lives of the settlers"), s("During the end of the third age, this used to be a great city"), s("It's inhabitants were humans, supporters of the god Saradomin"), s("It's not recorded what happened to the community here"), s("I suspect nobody has lived here for over a millenium!")])).await;
                        }
                    }
                    _ => {}
                }
            }
        })
    }
    pub fn block_use_npc(&self, player: &Player, n: &Npc, i: &Item) -> bool {
        return n.get_id() == NpcId::ARCHAEOLOGICAL_EXPERT.id();
    }
    pub fn on_use_npc<'a>(&'a self, player: &'a Player, n: &'a Npc, i: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::ARCHAEOLOGICAL_EXPERT.id() {
                match ItemId::get_by_id(Some(i.get_catalog_id())).checked() {
                    ItemId::GOLD_NUGGETS => {
                        Functions::say_3(player, n, &arr!([s("I have these gold nuggets")])).await;
                        if Functions::ifheld_3(player, ItemId::GOLD_NUGGETS.id(), 3) {
                            player.message(&s("You give the nuggets to the expert"));
                            player.get_carried_items().remove(&Item::new_int_int(ItemId::GOLD_NUGGETS.id(), 3));
                            Functions::give(player, ItemId::GOLD.id(), 1);
                            Functions::npcsay(player, n, &arr!([s("Good, that's 3, I can exchange them for normal gold now"), s("You can get this refined and make a profit!")])).await;
                            Functions::say_3(player, n, &arr!([s("Excellent!")])).await;
                        } else {
                            Functions::npcsay(player, n, &arr!([s("I can't do much with these nuggets yet"), s("Come back when you have 3, and I will exchange them for you")])).await;
                            Functions::say_3(player, n, &arr!([s("Okay I will, thanks")])).await;
                        }
                    }
                    ItemId::PANNING_TRAY_FULL => {
                        player.message(&s("You give the panning tray to the expert"));
                        Functions::npcsay(player, n, &arr!([s("Have you searched this tray yet ?")])).await;
                        Functions::say_3(player, n, &arr!([s("Not that I remember")])).await;
                        Functions::npcsay(player, n, &arr!([s("It may contain something, I don't want to get my hands dirty")])).await;
                        player.player_server_message(MessageType::QUEST, &s("The expert hands the tray back to you"));
                    }
                    ItemId::PANNING_TRAY_GOLD_NUGGET => {
                        player.message(&s("You give the panning tray to the expert"));
                        Functions::npcsay(player, n, &arr!([s("Did you realize there is something in this tray ?")])).await;
                        Functions::say_3(player, n, &arr!([s("Err, not really")])).await;
                        Functions::npcsay(player, n, &arr!([s("Check it out thoroughly first")])).await;
                        player.player_server_message(MessageType::QUEST, &s("The expert hands you back the tray"));
                    }
                    ItemId::PANNING_TRAY => {
                        player.message(&s("You give the panning tray to the expert"));
                        Functions::npcsay(player, n, &arr!([s("I have no need for panning trays")])).await;
                    }
                    ItemId::CRACKED_ROCK_SAMPLE => {
                        Functions::say_3(player, n, &arr!([s("I found this rock...")])).await;
                        Functions::npcsay(player, n, &arr!([s("What a shame it's cracked, this looks like it would have been a good sample")])).await;
                    }
                    ItemId::TALISMAN_OF_ZAROS => {
                        Functions::say_3(player, n, &arr!([s("What about this ?")])).await;
                        Functions::npcsay(player, n, &arr!([s("Unusual..."), s("This object doesn't appear right..."), s("Hmmmm.....")])).await;
                        Functions::delay_1(3).await;
                        Functions::npcsay(player, n, &arr!([s("I wonder...Let me check my guide..."), s("Could it be ? surely not..."), s("From the markings on it it seems to be"), s("a ceremonial ornament to a god named..."), s("Zaros? I have never heard of him before"), s("This is a great discovery, we know very little"), s("of the pagan gods that people worshipped"), s("in the olden days. There is some strange writing"), s("embossed upon it - it says"), s("'Zaros will return and wreak his vengeance"), s("upon Zamorak the pretender' - I wonder what"), s("it means by that? Some silly superstition probably."), s("Still, I wonder what this is doing around here..."), s("I'll tell you what, as you have found this"), s("I will allow you to use the private dig shaft"), s("You obviously have a keen eye..."), s("Take this letter and give it to one of the workmen"), s("And they will allow you to use it")])).await;
                        player.message(&s("The expert hands you a letter"));
                        player.get_carried_items().remove(&Item::new(ItemId::TALISMAN_OF_ZAROS.id()));
                        player.get_carried_items().get_inventory().add(&Item::new(ItemId::DIGSITE_SCROLL.id()));
                    }
                    ItemId::UNIDENTIFIED_LIQUID => {
                        Functions::say_3(player, n, &arr!([s("Do you know what this is ?")])).await;
                        Functions::npcsay(player, n, &arr!([s("Where did you get this ?")])).await;
                        Functions::say_3(player, n, &arr!([s("From one of the barrels at the digsite")])).await;
                        Functions::npcsay(player, n, &arr!([s("This is a dangerous liquid called nitroglycerin"), s("Be careful how you handle it")])).await;
                        player.get_carried_items().remove(&Item::new(ItemId::UNIDENTIFIED_LIQUID.id()));
                        player.get_carried_items().get_inventory().add(&Item::new(ItemId::NITROGLYCERIN.id()));
                    }
                    ItemId::NITROGLYCERIN => {
                        Functions::say_3(player, n, &arr!([s("Can you tell me any more about this ?")])).await;
                        Functions::npcsay(player, n, &arr!([s("nitroglycerin...this is a dangerous substance"), s("This is normally mixed with other chemicals"), s("To produce a potent compound..."), s("Be sure not to drop it!"), s("That stuff is highly volatile...")])).await;
                    }
                    ItemId::UNIDENTIFIED_POWDER => {
                        Functions::say_3(player, n, &arr!([s("Do you know what this powder is ?")])).await;
                        Functions::npcsay(player, n, &arr!([s("Really you do find the most unusual items"), s("I know what this is..."), s("It's called ammonium nitrate - A strong chemical"), s("Why you want this i'll never know...")])).await;
                        player.get_carried_items().remove(&Item::new(ItemId::UNIDENTIFIED_POWDER.id()));
                        player.get_carried_items().get_inventory().add(&Item::new(ItemId::AMMONIUM_NITRATE.id()));
                    }
                    ItemId::MIXED_CHEMICALS_1 => {
                        Functions::say_3(player, n, &arr!([s("Hey, look at this")])).await;
                        Functions::npcsay(player, n, &arr!([s("Hmmm, that looks dangerous..."), s("Handle it carefully and don't drop it!")])).await;
                    }
                    ItemId::EXPLOSIVE_COMPOUND => {
                        Functions::say_3(player, n, &arr!([s("What do you think about this ?")])).await;
                        Functions::npcsay(player, n, &arr!([s("What have you concocted now ?"), s("Just be careful when playing with chemicals...")])).await;
                    }
                    ItemId::MIXED_CHEMICALS_2 => {
                        Functions::say_3(player, n, &arr!([s("See what I have done with the compound now")])).await;
                        Functions::npcsay(player, n, &arr!([s("Seriously, I think you have a death wish!"), s("What on earth are you going to do with that stuff ?")])).await;
                        Functions::say_3(player, n, &arr!([s("I'll find a use for it")])).await;
                    }
                    ItemId::STONE_TABLET => {
                        if player.get_quest_stage(ServerConstantsQuests::DIGSITE) == -1 {
                            Functions::npcsay(player, n, &arr!([s("I don't need another tablet"), s("One is enough thank you!")])).await;
                            return;
                        }
                        if player.get_quest_stage(ServerConstantsQuests::DIGSITE) == 6 {
                            Functions::say_3(player, n, &arr!([s("I found this in a hidden cavern beneath the digsite")])).await;
                            player.get_carried_items().remove(&Item::new(ItemId::STONE_TABLET.id()));
                            Functions::npcsay(player, n, &arr!([s("Incredible!")])).await;
                            Functions::say_3(player, n, &arr!([s("There is an altar down there"), s("The place is crawling with skeletons!")])).await;
                            Functions::npcsay(player, n, &arr!([s("Yuck!"), s("This is an amazing discovery!"), s("All this while we were convinced..."), s("That no other race had lived here"), s("It seems the followers of Saradomin"), s("Have tried to cover up the evidence of the zaros altar"), s("This whole city must have been built over it!"), s("Thanks for your help"), s("Your sharp eyes have spotted what many have missed..."), s("Here, take this as your reward")])).await;
                            player.message(&s("The expert gives you 2 gold bars as payment"));
                            Functions::give(player, ItemId::GOLD_BAR.id(), 2);
                            player.send_quest_complete(ServerConstantsQuests::DIGSITE).await;
                        }
                    }
                    ItemId::BELT_BUCKLE => {
                        Functions::say_3(player, n, &arr!([s("Have a look at this unusual item")])).await;
                        Functions::npcsay(player, n, &arr!([s("Let me see.."), s("This is a belt buckle"), s("I should imagine it came from a guard")])).await;
                    }
                    ItemId::BONES => {
                        Functions::say_3(player, n, &arr!([s("Have a look at these bones")])).await;
                        Functions::npcsay(player, n, &arr!([s("Ah yes, a fine bone example"), s("No noticeable fractures, and in good condition"), s("There are common cow bones however"), s("They have no archaeological value")])).await;
                    }
                    ItemId::BROKEN_ARROW => {
                        Functions::say_3(player, n, &arr!([s("Have a look at this arrow")])).await;
                        Functions::npcsay(player, n, &arr!([s("No doubt this arrow was shot by a strong warrior"), s("It's split in half!"), s("It is not a valuable object though...")])).await;
                    }
                    ItemId::BROKEN_GLASS_DIGSITE_LVL_2 => {
                        Functions::say_3(player, n, &arr!([s("Have a look at this glass")])).await;
                        Functions::npcsay(player, n, &arr!([s("Hey you should be careful of that"), s("It might cut your fingers, throw it away!")])).await;
                    }
                    ItemId::BROKEN_STAFF => {
                        Functions::say_3(player, n, &arr!([s("Have a look at this staff")])).await;
                        Functions::npcsay(player, n, &arr!([s("Look at this...interesting"), s("This appers to belong to a cleric of some kind"), s("Certainly not a follower of saradomin however..."), s("I wonder if there was another civilization before the saradominists ?")])).await;
                    }
                    ItemId::BUTTONS => {
                        Functions::say_3(player, n, &arr!([s("I found these buttons")])).await;
                        Functions::npcsay(player, n, &arr!([s("Let's have a look"), s("Ah, I think these are from the nobility"), s("Perhaps a royal servant ?"), s("Not valuable but an unusual find for this area")])).await;
                    }
                    ItemId::CERAMIC_REMAINS => {
                        Functions::say_3(player, n, &arr!([s("I found some potery pieces")])).await;
                        Functions::npcsay(player, n, &arr!([s("Yes many parts are discovered"), s("The inhabitants of these parts were great potters...")])).await;
                        Functions::say_3(player, n, &arr!([s("You mean they were good at using potions ?")])).await;
                        Functions::npcsay(player, n, &arr!([s("No no silly - they are were known for their skill with clay")])).await;
                    }
                    ItemId::DAMAGED_ARMOUR_1 => {
                        Functions::say_3(player, n, &arr!([s("I found some old armour")])).await;
                        Functions::npcsay(player, n, &arr!([s("Hmm...unusual"), s("This armour dosen't seem to match with the other finds"), s("Keep looking, this could be evidence of an older civilization!")])).await;
                    }
                    ItemId::DAMAGED_ARMOUR_2 => {
                        Functions::say_3(player, n, &arr!([s("I found some armour")])).await;
                        Functions::npcsay(player, n, &arr!([s("It looks like the wearer of this fought a mighty battle")])).await;
                    }
                    ItemId::NEEDLE => {
                        Functions::say_3(player, n, &arr!([s("I found a needle")])).await;
                        Functions::npcsay(player, n, &arr!([s("Hmm yes, I wondered why this race were so well dressed!"), s("It looks like they had a mastery of needlework")])).await;
                    }
                    ItemId::OLD_BOOT => {
                        Functions::say_3(player, n, &arr!([s("Have a look at this")])).await;
                        Functions::npcsay(player, n, &arr!([s("Ah yes, an old boot"), s("Not really an ancient artifact is it?")])).await;
                    }
                    ItemId::OLD_TOOTH => {
                        Functions::say_3(player, n, &arr!([s("Hey look at this")])).await;
                        Functions::npcsay(player, n, &arr!([s("Oh, an old tooth"), s("..It looks like it has come from a mighty being")])).await;
                    }
                    ItemId::DIGSITE_SCROLL => {
                        Functions::npcsay(player, n, &arr!([s("There's no point in giving me this back!")])).await;
                    }
                    ItemId::ROCK_SAMPLE_GREEN | ItemId::ROCK_SAMPLE_ORANGE | ItemId::ROCK_SAMPLE_PURPLE => {
                        Functions::say_3(player, n, &arr!([s("Have a look at this rock")])).await;
                        if i.get_catalog_id() == ItemId::ROCK_SAMPLE_ORANGE.id() {
                            Functions::npcsay(player, n, &arr!([s("This rock has been picked at"), s("It looks like it could belong to someone...")])).await;
                        } else if i.get_catalog_id() == ItemId::ROCK_SAMPLE_GREEN.id() {
                            Functions::npcsay(player, n, &arr!([s("This has been partly prepared"), s("It looks like it may belong to someone...")])).await;
                        } else if i.get_catalog_id() == ItemId::ROCK_SAMPLE_PURPLE.id() {
                            Functions::npcsay(player, n, &arr!([s("This rock is not naturally formed"), s("It looks like it might belong to someone...")])).await;
                        }
                    }
                    ItemId::ROTTEN_APPLES => {
                        Functions::say_3(player, n, &arr!([s("I found these...")])).await;
                        Functions::npcsay(player, n, &arr!([s("Ew! throw them away this instant!")])).await;
                    }
                    ItemId::RUSTY_SWORD => {
                        Functions::say_3(player, n, &arr!([s("I found an old sword")])).await;
                        Functions::npcsay(player, n, &arr!([s("Oh, its very rusty isn't it ?"), s("I'm not sure this sword belongs here"), s("It looks very out of place...")])).await;
                    }
                    ItemId::VASE => {
                        Functions::say_3(player, n, &arr!([s("I found a vase")])).await;
                        Functions::npcsay(player, n, &arr!([s("Ah yes these are commonly found in these parts"), s("Not a valuable item")])).await;
                    }
                    _ => {
                        player.message(&s("Nothing interesting happens"));
                    }
                }
            }
        })
    }
}
