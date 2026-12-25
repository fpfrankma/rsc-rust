// Translated from com.openrsc.server.plugins.authentic.quests.members.legendsquest.obstacles.LegendsQuestDarkMetalGate by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub LegendsQuestDarkMetalGate(LegendsQuestDarkMetalGateFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.legendsquest.obstacles.LegendsQuestDarkMetalGate" [OpLocTrigger, SpellLocTrigger] {
    }
    methods {
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, player, obj, command| LegendsQuestDarkMetalGate::of(this).block_op_loc(player, obj, command);
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, player, obj, command| LegendsQuestDarkMetalGate::of(this).on_op_loc(player, obj, command);
        SPELL_LOC_TRIGGER_ON_SPELL_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b SpellDef) -> Later<'b, ()> = |this, player, obj, spell| LegendsQuestDarkMetalGate::of(this).on_spell_loc(player, obj, spell);
        SPELL_LOC_TRIGGER_BLOCK_SPELL_LOC: fn(&Obj, &Player, &GameObject, &SpellDef) -> bool = |this, player, obj, spell| LegendsQuestDarkMetalGate::of(this).block_spell_loc(player, obj, spell);
    }
}

impl LegendsQuestDarkMetalGate {
    pub const DARK_METAL_GATE: i32 = 1165;
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_op_loc(&self, player: &Player, obj: &GameObject, command: &Str) -> bool {
        return obj.get_id() == LegendsQuestDarkMetalGate::DARK_METAL_GATE;
    }
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == LegendsQuestDarkMetalGate::DARK_METAL_GATE {
                if command.equals_ignore_case(&s("open")) {
                    if player.get_y() <= 3715 {
                        Functions::mes(&arr!([s("You open the gates and walk through..")]));
                        Functions::delay_1(2).await;
                        player.teleport(474, 3720);
                        player.message(&s("You magically appear in another area of the cave system."));
                        return;
                    }
                    Functions::mes(&arr!([s("This gate is fused with rock, it doesn't seem possible to open it.")]));
                    Functions::delay_1(2).await;
                    Functions::mes(&arr!([s("But it does look slightly strange in some way.")]));
                    Functions::delay_1(2).await;
                } else if command.equals_ignore_case(&s("search")) {
                    Functions::mes(&arr!([s("It just looks like a normal gate...")]));
                    Functions::delay_1(5).await;
                    Functions::mes(&arr!([s("At first...")]));
                    Functions::delay().await;
                    Functions::mes(&arr!([s("And then you notice that some of the bars of metal make up letters.")]));
                    Functions::delay_1(2).await;
                    Functions::mes(&arr!([s("After some time you manage to make sense of it...")]));
                    Functions::delay_1(2).await;
                    Functions::mes(&arr!([s("Would you like to read it?")]));
                    Functions::delay_1(2).await;
                    let menu: i32 = Functions::multi(player, &arr!([s("Yes, I'll read it."), s("No, I don't want to read that."), s("Search further...")])).await;
                    if menu == 0 {
                        Functions::mes(&arr!([s("You attempt to read the message in the gate...")]));
                        Functions::delay_1(2).await;
                        ActionSender::send_box(player, &s("Gates of metal will not be kind, % %To those who care not for the way of mind. % %To all men of learning and supernatural powers, % %With book and rune spend the long dark hours. % %If passage further you would endure, % %Give me a taste of your power so pure. % %"), true);
                    } else if menu == 1 {
                        player.message(&s("You decide not to read the message."));
                    } else if menu == 2 {
                        Functions::mes(&arr!([s("You scour the gate for any more clues...")]));
                        Functions::delay_1(2).await;
                        Functions::mes(&arr!([s("Something etched into the wall nearby catches your eye...")]));
                        Functions::delay_1(2).await;
                        Functions::mes(&arr!([s("It looks like a picture of four pillars or constructions.")]));
                        Functions::delay_1(2).await;
                        Functions::mes(&arr!([s("Over the first pillar is a picture of a cloud...")]));
                        Functions::delay_1(2).await;
                        Functions::mes(&arr!([s("Over the second pillar are some etched flickering flames...")]));
                        Functions::delay_1(2).await;
                        Functions::mes(&arr!([s("Over the third pillar is the carved image of a dew drop or a tear...")]));
                        Functions::delay_1(2).await;
                        Functions::mes(&arr!([s("Over the fourth pillar is the likeness of a ploughed field...")]));
                        Functions::delay_1(2).await;
                        Functions::mes(&arr!([s("All of these images are contained within a sphere.")]));
                        Functions::delay_1(2).await;
                        Functions::say_3(player, &null(), &arr!([s("Hmmm, I wonder what they could mean?")])).await;
                    }
                }
            }
        })
    }
    pub fn on_spell_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, spell: &'a SpellDef) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == LegendsQuestDarkMetalGate::DARK_METAL_GATE {
                match spell.get_name().str() {
                    "Charge Fire Orb" | "Charge air Orb" | "Charge Water Orb" | "Charge earth Orb" => {
                        if !SpellHandler::check_and_remove_runes(player, spell) {
                            return;
                        }
                        Functions::mes(&arr!([s("The orb shatters with the power of the magic.")]));
                        Functions::delay_1(2).await;
                        Functions::mes(&arr!([s("The spell works and the gates open.")]));
                        Functions::delay_1(2).await;
                        player.teleport(474, 3714);
                        Functions::mes(&arr!([s("You magically appear in a different part of the cave system.")]));
                        Functions::delay_1(8).await;
                        Functions::mes(&arr!([s("It seems that the gate was a test of magical ability.")]));
                        Functions::delay_1(2).await;
                        Functions::mes(&arr!([s("As soon as you enter this room, you are filled with dread.")]));
                        Functions::delay_1(2).await;
                        Functions::mes(&arr!([s("In the centre of the room is a large gaping hole.")]));
                        Functions::delay_1(2).await;
                        Functions::mes(&arr!([s("It goes down a long way...")]));
                        Functions::delay_1(2).await;
                    }
                    _ => {
                        player.message(&s("Nothing interesting happens"));
                    }
                }
            }
        })
    }
    pub fn block_spell_loc(&self, player: &Player, obj: &GameObject, spell: &SpellDef) -> bool {
        return obj.get_id() == LegendsQuestDarkMetalGate::DARK_METAL_GATE;
    }
}
