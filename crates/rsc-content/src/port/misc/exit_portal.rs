// Translated from com.openrsc.server.plugins.authentic.misc.ExitPortal by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub ExitPortal(ExitPortalFields): Obj, "com.openrsc.server.plugins.authentic.misc.ExitPortal" [OpLocTrigger] {
        level1_portals: List<Point>,
        level2_portals: List<Point>,
        level3_portals: List<Point>,
    }
    methods {
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, player, obj, command| ExitPortal::of(this).block_op_loc(player, obj, command);
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, player, obj, command| ExitPortal::of(this).on_op_loc(player, obj, command);
    }
}

impl ExitPortal {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        self.init_portals();
    }
    pub fn init_portals(&self) {
        self.f().level1_portals.set(List::<Point>::new());
        self.f().level2_portals.set(List::<Point>::new());
        self.f().level3_portals.set(List::<Point>::new());
        self.f().level1_portals.get().add(&Point::new(825, 67));
        self.f().level1_portals.get().add(&Point::new(836, 76));
        self.f().level1_portals.get().add(&Point::new(843, 79));
        self.f().level1_portals.get().add(&Point::new(849, 83));
        self.f().level1_portals.get().add(&Point::new(859, 79));
        self.f().level2_portals.get().add_all(&self.f().level1_portals.get());
        self.f().level2_portals.get().add(&Point::new(835, 71));
        self.f().level2_portals.get().add(&Point::new(839, 75));
        self.f().level2_portals.get().add(&Point::new(851, 60));
        self.f().level3_portals.get().add_all(&self.f().level2_portals.get());
        self.f().level3_portals.get().add(&Point::new(842, 55));
        self.f().level3_portals.get().add(&Point::new(830, 57));
        self.f().level3_portals.get().add(&Point::new(829, 64));
        self.f().level3_portals.get().add(&Point::new(823, 51));
    }
    pub fn block_op_loc(&self, player: &Player, obj: &GameObject, command: &Str) -> bool {
        return obj.get_game_object_def().get_object_model().equals_ignore_case(&s("portal"));
    }
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if command.equals_ignore_case(&s("exit")) {
                match obj.get_id() {
                    1214 => {
                        player.teleport_3(305, 594, false);
                    }
                    1215 => {
                        player.teleport_3(298, 441, false);
                    }
                    1216 => {
                        player.teleport_3(148, 683, false);
                    }
                    1217 => {
                        player.teleport_3(63, 467, false);
                    }
                    1218 => {
                        player.teleport_3(53, 634, false);
                    }
                    1219 => {
                        player.teleport_3(260, 502, false);
                    }
                    1220 => {
                        player.teleport_3(104, 3566, false);
                    }
                    1221 => {
                        player.teleport_3(236, 376, false);
                    }
                    1222 => {
                        player.teleport_3(393, 803, false);
                    }
                    1223 => {
                        player.teleport_3(410, 537, false);
                    }
                    1224 => {
                        player.teleport_3(0, 0, false);
                    }
                    1225 => {
                        player.teleport_3(0, 0, false);
                    }
                    1226 => {
                        {
                            if player.get_cache().has_key(&s("essence_entrance")) {
                                if player.get_cache().get_int(&s("essence_entrance")) == 0 {
                                    player.teleport_3(101, 523, false);
                                } else {
                                    player.teleport_3(222, 3517, false);
                                }
                                player.get_cache().remove(&s("essence_entrance"));
                            } else {
                                player.teleport_3(101, 523, false);
                            }
                        }
                    }
                    _ => {}
                }
            } else if command.equals_ignore_case(&s("take")) {
                let mut rand: i32 = 0;
                match obj.get_id() {
                    1228 => {
                        player.teleport_3(835, 71, false);
                    }
                    1229 => {
                        player.teleport_3(825, 76, false);
                    }
                    1230 => {
                        player.teleport_3(842, 55, false);
                    }
                    1231 => {
                        player.teleport_3(819, 51, false);
                    }
                    1232 => {
                        player.teleport_3(859, 51, false);
                    }
                    1233 => {
                        rand = DataConversions::random(1, self.f().level1_portals.get().size()) - 1;
                        player.teleport(self.f().level1_portals.get().get(rand).get_x(), self.f().level1_portals.get().get(rand).get_y());
                    }
                    1234 => {
                        rand = DataConversions::random(1, self.f().level2_portals.get().size()) - 1;
                        player.teleport(self.f().level2_portals.get().get(rand).get_x(), self.f().level2_portals.get().get(rand).get_y());
                    }
                    1235 => {
                        rand = DataConversions::random(1, self.f().level3_portals.get().size()) - 1;
                        player.teleport(self.f().level3_portals.get().get(rand).get_x(), self.f().level3_portals.get().get(rand).get_y());
                    }
                    1236 => {
                    }
                    _ => {}
                }
            }
        })
    }
}
