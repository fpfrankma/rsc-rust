// Translated from com.openrsc.server.plugins.authentic.quests.members.grandtree.GnomeGlider by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub GnomeGlider(GnomeGliderFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.grandtree.GnomeGlider" [TalkNpcTrigger, OpLocTrigger] {
    }
    methods {
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, n, obj, command| GnomeGlider::of(this).block_op_loc(n, obj, command);
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, player, obj, command| GnomeGlider::of(this).on_op_loc(player, obj, command);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| GnomeGlider::of(this).block_talk_npc(player, n);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| GnomeGlider::of(this).on_talk_npc(player, n);
    }
}

impl GnomeGlider {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_op_loc(&self, n: &Player, obj: &GameObject, command: &Str) -> bool {
        return obj.get_id() == 618;
    }
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::mes(&arr!([s("only the gnomes can fly these")]));
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return DataConversions::in_array(&arr!([NpcId::GNOME_PILOT_GRANDTREE.id(), NpcId::GNOME_PILOT_KARAMJA_BROKEN.id(), NpcId::GNOME_PILOT_KARAMJA.id(), NpcId::GNOME_PILOT_VARROCK.id(), NpcId::GNOME_PILOT_ALKHARID.id(), NpcId::GNOME_PILOT_WHITEMOUNTAIN.id()]), n.get_id());
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::GNOME_PILOT_VARROCK.id() {
                Functions::say_3(player, n, &arr!([s("hello again")])).await;
                Functions::npcsay(player, n, &arr!([s("well hello adventurer"), s("as you can see we crashed on impact"), s("i don't think it'll fly again"), s("sorry but you'll have to walk")])).await;
            } else if n.get_id() == NpcId::GNOME_PILOT_KARAMJA.id() || n.get_id() == NpcId::GNOME_PILOT_ALKHARID.id() || n.get_id() == NpcId::GNOME_PILOT_WHITEMOUNTAIN.id() {
                if player.get_quest_stage(ServerConstantsQuests::GRAND_TREE) == -1 {
                    Functions::say_3(player, n, &arr!([s("hello again")])).await;
                    Functions::npcsay(player, n, &arr!([s("well hello adventurer")])).await;
                    Functions::npcsay(player, n, &arr!([s("would you like to go to the tree gnome stronghold?")])).await;
                    let travel_back_menu: i32 = Functions::multi_3(player, n, &arr!([s("ok then"), s("no thanks")])).await;
                    if travel_back_menu == 0 {
                        Functions::npcsay(player, n, &arr!([s("ok, hold on tight")])).await;
                        Functions::mes(&arr!([s("you both hold onto the wooden beam")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("you take a few steps backand rush forwards")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("the glider just lifts of the ground")]));
                        Functions::delay_1(3).await;
                        player.teleport(221, 3567);
                        Functions::say_3(player, n, &arr!([s("whhaaaaaaaaaagghhh")])).await;
                        player.teleport(414, 2995);
                    }
                    return;
                }
                Functions::say_3(player, n, &arr!([s("hello")])).await;
                Functions::npcsay(player, n, &arr!([s("hello traveller")])).await;
            } else if n.get_id() == NpcId::GNOME_PILOT_GRANDTREE.id() {
                Functions::say_3(player, n, &arr!([s("hello")])).await;
                if player.get_quest_stage(ServerConstantsQuests::GRAND_TREE) == -1 {
                    Functions::npcsay(player, n, &arr!([s("well hello again traveller")])).await;
                    Functions::npcsay(player, n, &arr!([s("can i take you somewhere?")])).await;
                    Functions::npcsay(player, n, &arr!([s("i can fly like the birds")])).await;
                    let menu: i32 = Functions::multi_4(player, n, false, &arr!([s("karamja"), s("varrock"), s("Al kharid"), s("white wolf mountain"), s("I'll stay here thanks")])).await;
                    if menu == 0 {
                        Functions::say_3(player, n, &arr!([s("take me to karamja")])).await;
                        Functions::npcsay(player, n, &arr!([s("ok, your the boss, jump on"), s("hold on tight, it'll be a rough ride")])).await;
                        Functions::mes(&arr!([s("you hold on tight to the glider's wooden beam")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("the pilot leans back and then pushes the glider forward")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("you float softly off the grand tree")]));
                        Functions::delay_1(3).await;
                        player.teleport(221, 3567);
                        Functions::say_3(player, n, &arr!([s("whhaaaaaaaaaagghhh")])).await;
                        player.teleport(389, 753);
                        Functions::say_3(player, n, &arr!([s("ouch")])).await;
                    } else if menu == 1 {
                        Functions::say_3(player, n, &arr!([s("take me to Varrock")])).await;
                        Functions::npcsay(player, n, &arr!([s("ok, your the boss, jump on"), s("hold on tight, it'll be a rough ride")])).await;
                        Functions::mes(&arr!([s("you hold on tight to the glider's wooden beam")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("the pilot leans back and then pushes the glider forward")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("you float softly off the grand tree")]));
                        Functions::delay_1(3).await;
                        player.teleport(221, 3567);
                        Functions::say_3(player, n, &arr!([s("whhaaaaaaaaaagghhh")])).await;
                        player.teleport(58, 504);
                        Functions::say_3(player, n, &arr!([s("ouch")])).await;
                    } else if menu == 2 {
                        Functions::say_3(player, n, &arr!([s("take me to Al kharid")])).await;
                        Functions::npcsay(player, n, &arr!([s("ok, your the boss, jump on"), s("hold on tight, it'll be a rough ride")])).await;
                        Functions::mes(&arr!([s("you hold on tight to the glider's wooden beam")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("the pilot leans back and then pushes the glider forward")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("you float softly off the grand tree")]));
                        Functions::delay_1(3).await;
                        player.teleport(221, 3567);
                        Functions::say_3(player, n, &arr!([s("whhaaaaaaaaaagghhh")])).await;
                        player.teleport(88, 664);
                        Functions::say_3(player, n, &arr!([s("ouch")])).await;
                    } else if menu == 3 {
                        Functions::say_3(player, n, &arr!([s("take me to White wolf mountain")])).await;
                        Functions::npcsay(player, n, &arr!([s("ok, your the boss, jump on"), s("hold on tight, it'll be a rough ride")])).await;
                        Functions::mes(&arr!([s("you hold on tight to the glider's wooden beam")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("the pilot leans back and then pushes the glider forward")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("you float softly off the grand tree")]));
                        Functions::delay_1(3).await;
                        player.teleport(221, 3567);
                        Functions::say_3(player, n, &arr!([s("whhaaaaaaaaaagghhh")])).await;
                        player.teleport(400, 461);
                        Functions::say_3(player, n, &arr!([s("ouch")])).await;
                    } else if menu == 4 {
                        Functions::say_3(player, n, &arr!([s("i'll stay here thanks")])).await;
                        Functions::npcsay(player, n, &arr!([s("no worries, let me know if you change your mind")])).await;
                    }
                    return;
                } else if player.get_quest_stage(ServerConstantsQuests::GRAND_TREE) >= 8 && player.get_quest_stage(ServerConstantsQuests::GRAND_TREE) <= 9 {
                    Functions::npcsay(player, n, &arr!([s("hi, the king said that you need to leave")])).await;
                    Functions::say_3(player, n, &arr!([s("yes, apparently humans are invading")])).await;
                    Functions::npcsay(player, n, &arr!([s("i find that hard to believe"), s("i have lots of human friends")])).await;
                    Functions::say_3(player, n, &arr!([s("it seems a bit strange to me")])).await;
                    Functions::npcsay(player, n, &arr!([s("well, would you like me to take you somewhere?")])).await;
                    let menu: i32 = Functions::multi_3(player, n, &arr!([s("actually yes, take me to karamja"), s("no thanks i'm going to hang around")])).await;
                    if menu == 0 {
                        Functions::npcsay(player, n, &arr!([s("ok, your the boss, jump on"), s("hold on tight, it'll be a rough ride")])).await;
                        Functions::mes(&arr!([s("you hold on tight to the glider's wooden beam")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("the pilot leans back and then pushes the glider forward")]));
                        Functions::delay_1(3).await;
                        Functions::mes(&arr!([s("you float softly off the grand tree")]));
                        Functions::delay_1(3).await;
                        player.teleport(221, 3567);
                        Functions::say_3(player, n, &arr!([s("whhaaaaaaaaaagghhh")])).await;
                        player.teleport(425, 764);
                        Functions::say_3(player, n, &arr!([s("ouch")])).await;
                        let gnome_pilot: Npc = Functions::ifnearvisnpc(player, NpcId::GNOME_PILOT_KARAMJA_BROKEN.id(), 5);
                        if !gnome_pilot.is_null() {
                            Functions::npcsay(player, &gnome_pilot, &arr!([s("ouch")])).await;
                            player.message(&s("you crash in south karamja"));
                            Functions::npcsay(player, &gnome_pilot, &arr!([s("sorry about that, are you ok")])).await;
                            Functions::say_3(player, &gnome_pilot, &arr!([s("i seem to be fine, can't say the same for your glider")])).await;
                            Functions::npcsay(player, &gnome_pilot, &arr!([s("i don't think i can fix this"), s("looks like we'll be heading back by foot"), s("i hope you find what you came for adventurer")])).await;
                            Functions::say_3(player, &gnome_pilot, &arr!([s("me too, take care little man")])).await;
                            Functions::npcsay(player, &gnome_pilot, &arr!([s("traveller watch out")])).await;
                        }
                        let jogre: Npc = Functions::ifnearvisnpc(player, NpcId::JOGRE.id(), 15);
                        if !jogre.is_null() {
                            Functions::npcsay(player, &jogre, &arr!([s("grrrrr")])).await;
                            jogre.set_chasing(player);
                        }
                    } else if menu == 1 {
                        Functions::npcsay(player, n, &arr!([s("ok, i'll be here if you need me")])).await;
                    }
                    return;
                }
                Functions::npcsay(player, n, &arr!([s("hello traveller")])).await;
            } else if n.get_id() == NpcId::GNOME_PILOT_KARAMJA_BROKEN.id() {
                player.message(&s("The Gnome pilot does not appear interested in talking"));
            }
        })
    }
}
