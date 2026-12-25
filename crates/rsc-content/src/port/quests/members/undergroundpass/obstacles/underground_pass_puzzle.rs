// Translated from com.openrsc.server.plugins.authentic.quests.members.undergroundpass.obstacles.UndergroundPassPuzzle by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub UndergroundPassPuzzle(UndergroundPassPuzzleFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.undergroundpass.obstacles.UndergroundPassPuzzle" [OpLocTrigger] {
    }
    methods {
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, player, obj, command| UndergroundPassPuzzle::of(this).block_op_loc(player, obj, command);
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, player, obj, command| UndergroundPassPuzzle::of(this).on_op_loc(player, obj, command);
    }
}

impl UndergroundPassPuzzle {
    #[allow(non_snake_case)]
    pub fn WALK_HERE_ROCK_EAST() -> &'static Field<i32> {
        static_field!(i32 = 792)
    }
    #[allow(non_snake_case)]
    pub fn WALK_HERE_ROCK_WEST() -> &'static Field<i32> {
        static_field!(i32 = 793)
    }
    #[allow(non_snake_case)]
    pub fn FAIL_GRILL() -> &'static Field<i32> {
        static_field!(i32 = 782)
    }
    #[allow(non_snake_case)]
    pub fn LEVER() -> &'static Field<i32> {
        static_field!(i32 = 801)
    }
    #[allow(non_snake_case)]
    pub fn CAGE() -> &'static Field<i32> {
        static_field!(i32 = 802)
    }
    #[allow(non_snake_case)]
    pub fn WORKING_GRILLS() -> &'static Field<Array<i32>> {
        static_field!(Array<i32> = arr!([777, 785, 786, 787, 788, 789, 790, 791]))
    }
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_op_loc(&self, player: &Player, obj: &GameObject, command: &Str) -> bool {
        return Functions::in_array(obj.get_id(), &UndergroundPassPuzzle::WORKING_GRILLS().get()) || obj.get_id() == UndergroundPassPuzzle::FAIL_GRILL().get() || obj.get_id() == UndergroundPassPuzzle::WALK_HERE_ROCK_EAST().get() || obj.get_id() == UndergroundPassPuzzle::WALK_HERE_ROCK_WEST().get() || obj.get_id() == UndergroundPassPuzzle::LEVER().get();
    }
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if Functions::in_array(obj.get_id(), &UndergroundPassPuzzle::WORKING_GRILLS().get()) {
                self.move_forward(player, obj);
            } else if obj.get_id() == UndergroundPassPuzzle::FAIL_GRILL().get() {
                self.trap(player, obj).await;
            } else if obj.get_id() == UndergroundPassPuzzle::WALK_HERE_ROCK_EAST().get() {
                player.teleport(679, 3447);
            } else if obj.get_id() == UndergroundPassPuzzle::WALK_HERE_ROCK_WEST().get() {
                player.teleport(690, 3452);
            } else if obj.get_id() == UndergroundPassPuzzle::LEVER().get() {
                Functions::mes(&arr!([s("you pull on the lever")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("you hear a loud mechanical churning")]));
                Functions::delay_1(3).await;
                let cage_closed: GameObject = GameObject::new_5(&player.get_world(), &Point::location(690, 3449), UndergroundPassPuzzle::CAGE().get(), 6, 0);
                let cage_open: GameObject = GameObject::new_5(&player.get_world(), &Point::location(690, 3449), UndergroundPassPuzzle::CAGE().get() + 1, 6, 0);
                player.get_world().register_game_object(&cage_open);
                player.get_world().delayed_spawn_object(&cage_closed.get_loc(), 5000);
                player.message(&s("as the huge railing raises to the cave roof"));
                player.message(&s("the cage lowers behind you"));
                player.teleport(690, 3451);
            }
        })
    }
    pub fn trap<'a>(&'a self, player: &'a Player, obj: &'a GameObject) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::mes(&arr!([s("you step onto the metal grill")]));
            Functions::delay_1(3).await;
            player.message(&s("it's a trap"));
            player.teleport(711, 3464);
            Functions::delay_1(3).await;
            Functions::mes(&arr!([s("you fall onto a pit of spikes")]));
            Functions::delay_1(3).await;
            player.teleport(679, 3448);
            player.damage(((Functions::get_current_level(player, Skill::HITS().get().id().unwrap()) as f64) * 0.2) as i32);
            player.message(&s("you crawl out of the pit"));
            player.get_world().replace_game_object(obj, &GameObject::new_5(&obj.get_world(), &obj.get_location(), 778, obj.get_direction(), obj.get_type()));
            player.get_world().delayed_spawn_object(&obj.get_loc(), 1000);
            Functions::delay_1(3).await;
            player.message(&s("and off the metal grill"));
        })
    }
    pub fn move_forward(&self, player: &Player, obj: &GameObject) {
        player.message(&s("you step onto the metal grill"));
        player.message(&s("you tread carefully as you move forward"));
        if obj.get_id() == 777 {
            player.teleport(681, 3446);
        } else if obj.get_id() == 785 {
            player.teleport(683, 3446);
        } else if obj.get_id() == 786 {
            player.teleport(683, 3448);
        } else if obj.get_id() == 787 {
            player.teleport(685, 3448);
        } else if obj.get_id() == 788 {
            player.teleport(687, 3448);
        } else if obj.get_id() == 789 {
            player.teleport(687, 3450);
        } else if obj.get_id() == 790 {
            player.teleport(687, 3452);
        } else if obj.get_id() == 791 {
            player.teleport(689, 3452);
        }
    }
}
