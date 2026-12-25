// Translated from com.openrsc.server.plugins.authentic.quests.members.undergroundpass.obstacles.UndergroundPassWell by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub UndergroundPassWell(UndergroundPassWellFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.undergroundpass.obstacles.UndergroundPassWell" [OpLocTrigger] {
    }
    methods {
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, player, obj, command| UndergroundPassWell::of(this).block_op_loc(player, obj, command);
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, player, obj, command| UndergroundPassWell::of(this).on_op_loc(player, obj, command);
    }
}

impl UndergroundPassWell {
    pub const WELL: i32 = 814;
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_op_loc(&self, player: &Player, obj: &GameObject, command: &Str) -> bool {
        return obj.get_id() == UndergroundPassWell::WELL;
    }
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == UndergroundPassWell::WELL {
                Functions::mes(&arr!([s("you climb into the well")]));
                Functions::delay_1(3).await;
                if player.get_cache().has_key(&s("orb_of_light1")) && player.get_cache().has_key(&s("orb_of_light2")) && player.get_cache().has_key(&s("orb_of_light3")) && player.get_cache().has_key(&s("orb_of_light4")) || Functions::at_quest_stages(player, ServerConstantsQuests::UNDERGROUND_PASS, &arr!([7, 8, -1])) {
                    Functions::mes(&arr!([s("you feel the grip of icy hands all around you...")]));
                    Functions::delay_1(3).await;
                    player.teleport(722, 3461);
                    Functions::delay().await;
                    Functions::display_teleport_bubble(player, player.get_x(), player.get_y(), true);
                    player.message(&s("..slowly dragging you futher down into the caverns"));
                } else {
                    player.damage(((Functions::get_current_level(player, Skill::HITS().get().id().unwrap()) as f64) * 0.2) as i32);
                    Functions::display_teleport_bubble(player, obj.get_x(), obj.get_y(), false);
                    Functions::mes(&arr!([s("from below an icy blast of air chills you to your bones")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("a mystical force seems to blast you back out of the well")]));
                    Functions::delay_1(3).await;
                    player.message(&s("there must be a positive force near by!"));
                }
            }
        })
    }
}
