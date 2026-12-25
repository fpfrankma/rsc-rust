// Translated from com.openrsc.server.plugins.authentic.defaults.Default by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub DefaultsDefault(DefaultsDefaultFields): Obj, "com.openrsc.server.plugins.authentic.defaults.Default" [DefaultHandler, CatGrowthTrigger, CommandTrigger, DropObjTrigger, OpInvTrigger, UseObjTrigger, UseInvTrigger, RemoveObjTrigger, UseNpcTrigger, UseLocTrigger, UsePlayerTrigger, UseBoundTrigger, WearObjTrigger, OpNpcTrigger, OpLocTrigger, TakeObjTrigger, AttackPlayerTrigger, TimedEventTrigger, AttackNpcTrigger, PlayerDeathTrigger, KillNpcTrigger, PlayerLoginTrigger, PlayerLogoutTrigger, SpellInvTrigger, SpellPlayerTrigger, SpellNpcTrigger, SpellLocTrigger, EscapeNpcTrigger, PlayerKilledPlayerTrigger, PlayerRangePlayerTrigger, PlayerRangeNpcTrigger, StartupTrigger, TalkNpcTrigger, OpBoundTrigger, WineFermentTrigger] {
    }
    methods {
        USE_NPC_TRIGGER_ON_USE_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc, &'b Item) -> Later<'b, ()> = |this, player, npc, item| DefaultsDefault::of(this).on_use_npc(player, npc, item);
        USE_NPC_TRIGGER_BLOCK_USE_NPC: fn(&Obj, &Player, &Npc, &Item) -> bool = |this, player, npc, item| DefaultsDefault::of(this).block_use_npc(player, npc, item);
        USE_LOC_TRIGGER_ON_USE_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Item) -> Later<'b, ()> = |this, owner, object, item| DefaultsDefault::of(this).on_use_loc(owner, object, item);
        USE_LOC_TRIGGER_BLOCK_USE_LOC: fn(&Obj, &Player, &GameObject, &Item) -> bool = |this, player, obj, item| DefaultsDefault::of(this).block_use_loc(player, obj, item);
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, player, obj, command| DefaultsDefault::of(this).on_op_loc(player, obj, command);
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, player, obj, command| DefaultsDefault::of(this).block_op_loc(player, obj, command);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| DefaultsDefault::of(this).on_talk_npc(player, n);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| DefaultsDefault::of(this).block_talk_npc(player, n);
        USE_BOUND_TRIGGER_ON_USE_BOUND: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Item) -> Later<'b, ()> = |this, owner, object, item| DefaultsDefault::of(this).on_use_bound(owner, object, item);
        USE_BOUND_TRIGGER_BLOCK_USE_BOUND: fn(&Obj, &Player, &GameObject, &Item) -> bool = |this, player, obj, item| DefaultsDefault::of(this).block_use_bound(player, obj, item);
        OP_BOUND_TRIGGER_ON_OP_BOUND: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, Option<i32>) -> Later<'b, ()> = |this, player, obj, click| DefaultsDefault::of(this).on_op_bound(player, obj, click);
        OP_BOUND_TRIGGER_BLOCK_OP_BOUND: fn(&Obj, &Player, &GameObject, Option<i32>) -> bool = |this, player, obj, click| DefaultsDefault::of(this).block_op_bound(player, obj, click);
        CAT_GROWTH_TRIGGER_ON_CAT_GROWTH: for<'b> fn(&'b Obj, &'b Player) -> Later<'b, ()> = |this, player| DefaultsDefault::of(this).on_cat_growth(player);
        CAT_GROWTH_TRIGGER_BLOCK_CAT_GROWTH: fn(&Obj, &Player) -> bool = |this, player| DefaultsDefault::of(this).block_cat_growth(player);
        WINE_FERMENT_TRIGGER_ON_WINE_FERMENT: for<'b> fn(&'b Obj, &'b Player) -> Later<'b, ()> = |this, player| DefaultsDefault::of(this).on_wine_ferment(player);
        WINE_FERMENT_TRIGGER_BLOCK_WINE_FERMENT: fn(&Obj, &Player) -> bool = |this, player| DefaultsDefault::of(this).block_wine_ferment(player);
        COMMAND_TRIGGER_ON_COMMAND: for<'b> fn(&'b Obj, &'b Player, &'b Str, &'b Array<Str>) -> Later<'b, ()> = |this, player, cmd, args| DefaultsDefault::of(this).on_command(player, cmd, args);
        COMMAND_TRIGGER_BLOCK_COMMAND: fn(&Obj, &Player, &Str, &Array<Str>) -> bool = |this, player, cmd, args| DefaultsDefault::of(this).block_command(player, cmd, args);
        DROP_OBJ_TRIGGER_ON_DROP_OBJ: for<'b> fn(&'b Obj, &'b Player, Option<i32>, &'b Item, Option<bool>) -> Later<'b, ()> = |this, player, inv_index, item, from_inventory| DefaultsDefault::of(this).on_drop_obj(player, inv_index, item, from_inventory);
        DROP_OBJ_TRIGGER_BLOCK_DROP_OBJ: fn(&Obj, &Player, Option<i32>, &Item, Option<bool>) -> bool = |this, player, inv_index, item, from_inventory| DefaultsDefault::of(this).block_drop_obj(player, inv_index, item, from_inventory);
        OP_INV_TRIGGER_ON_OP_INV: for<'b> fn(&'b Obj, &'b Player, Option<i32>, &'b Item, &'b Str) -> Later<'b, ()> = |this, player, inv_index, item, command| DefaultsDefault::of(this).on_op_inv(player, inv_index, item, command);
        OP_INV_TRIGGER_BLOCK_OP_INV: fn(&Obj, &Player, Option<i32>, &Item, &Str) -> bool = |this, player, inv_index, item, command| DefaultsDefault::of(this).block_op_inv(player, inv_index, item, command);
        USE_OBJ_TRIGGER_ON_USE_OBJ: for<'b> fn(&'b Obj, &'b Player, &'b GroundItem, &'b Item) -> Later<'b, ()> = |this, player, item, my_item| DefaultsDefault::of(this).on_use_obj(player, item, my_item);
        USE_OBJ_TRIGGER_BLOCK_USE_OBJ: fn(&Obj, &Player, &GroundItem, &Item) -> bool = |this, player, item, my_item| DefaultsDefault::of(this).block_use_obj(player, item, my_item);
        USE_INV_TRIGGER_ON_USE_INV: for<'b> fn(&'b Obj, &'b Player, Option<i32>, &'b Item, &'b Item) -> Later<'b, ()> = |this, player, inv_index, item1, item2| DefaultsDefault::of(this).on_use_inv(player, inv_index, item1, item2);
        USE_INV_TRIGGER_BLOCK_USE_INV: fn(&Obj, &Player, Option<i32>, &Item, &Item) -> bool = |this, player, inv_index, item1, item2| DefaultsDefault::of(this).block_use_inv(player, inv_index, item1, item2);
        USE_PLAYER_TRIGGER_ON_USE_PLAYER: for<'b> fn(&'b Obj, &'b Player, &'b Player, &'b Item) -> Later<'b, ()> = |this, player, other_player, item| DefaultsDefault::of(this).on_use_player(player, other_player, item);
        USE_PLAYER_TRIGGER_BLOCK_USE_PLAYER: fn(&Obj, &Player, &Player, &Item) -> bool = |this, player, other_player, item| DefaultsDefault::of(this).block_use_player(player, other_player, item);
        OP_NPC_TRIGGER_ON_OP_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc, &'b Str) -> Later<'b, ()> = |this, player, n, command| DefaultsDefault::of(this).on_op_npc(player, n, command);
        OP_NPC_TRIGGER_BLOCK_OP_NPC: fn(&Obj, &Player, &Npc, &Str) -> bool = |this, player, n, command| DefaultsDefault::of(this).block_op_npc(player, n, command);
        TAKE_OBJ_TRIGGER_ON_TAKE_OBJ: for<'b> fn(&'b Obj, &'b Player, &'b GroundItem) -> Later<'b, ()> = |this, player, i| DefaultsDefault::of(this).on_take_obj(player, i);
        TAKE_OBJ_TRIGGER_BLOCK_TAKE_OBJ: fn(&Obj, &Player, &GroundItem) -> bool = |this, player, i| DefaultsDefault::of(this).block_take_obj(player, i);
        ATTACK_PLAYER_TRIGGER_ON_ATTACK_PLAYER: for<'b> fn(&'b Obj, &'b Player, &'b Player) -> Later<'b, ()> = |this, player, affected_mob| DefaultsDefault::of(this).on_attack_player(player, affected_mob);
        ATTACK_PLAYER_TRIGGER_BLOCK_ATTACK_PLAYER: fn(&Obj, &Player, &Player) -> bool = |this, player, affected_mob| DefaultsDefault::of(this).block_attack_player(player, affected_mob);
        ATTACK_NPC_TRIGGER_ON_ATTACK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, affectedmob| DefaultsDefault::of(this).on_attack_npc(player, affectedmob);
        ATTACK_NPC_TRIGGER_BLOCK_ATTACK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, affectedmob| DefaultsDefault::of(this).block_attack_npc(player, affectedmob);
        PLAYER_DEATH_TRIGGER_ON_PLAYER_DEATH: for<'b> fn(&'b Obj, &'b Player) -> Later<'b, ()> = |this, player| DefaultsDefault::of(this).on_player_death(player);
        PLAYER_DEATH_TRIGGER_BLOCK_PLAYER_DEATH: fn(&Obj, &Player) -> bool = |this, player| DefaultsDefault::of(this).block_player_death(player);
        KILL_NPC_TRIGGER_ON_KILL_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| DefaultsDefault::of(this).on_kill_npc(player, n);
        KILL_NPC_TRIGGER_BLOCK_KILL_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| DefaultsDefault::of(this).block_kill_npc(player, n);
        PLAYER_KILLED_PLAYER_TRIGGER_ON_PLAYER_KILLED_PLAYER: for<'b> fn(&'b Obj, &'b Player, &'b Player) -> Later<'b, ()> = |this, killer, killed| DefaultsDefault::of(this).on_player_killed_player(killer, killed);
        PLAYER_KILLED_PLAYER_TRIGGER_BLOCK_PLAYER_KILLED_PLAYER: fn(&Obj, &Player, &Player) -> bool = |this, killer, killed| DefaultsDefault::of(this).block_player_killed_player(killer, killed);
        PLAYER_LOGIN_TRIGGER_ON_PLAYER_LOGIN: for<'b> fn(&'b Obj, &'b Player) -> Later<'b, ()> = |this, player| DefaultsDefault::of(this).on_player_login(player);
        PLAYER_LOGIN_TRIGGER_BLOCK_PLAYER_LOGIN: fn(&Obj, &Player) -> bool = |this, player| DefaultsDefault::of(this).block_player_login(player);
        PLAYER_LOGOUT_TRIGGER_ON_PLAYER_LOGOUT: for<'b> fn(&'b Obj, &'b Player) -> Later<'b, ()> = |this, player| DefaultsDefault::of(this).on_player_logout(player);
        PLAYER_LOGOUT_TRIGGER_BLOCK_PLAYER_LOGOUT: fn(&Obj, &Player) -> bool = |this, player| DefaultsDefault::of(this).block_player_logout(player);
        SPELL_INV_TRIGGER_ON_SPELL_INV: for<'b> fn(&'b Obj, &'b Player, Option<i32>, Option<i32>, Spells) -> Later<'b, ()> = |this, player, inv_index, item_id, spell_enum| DefaultsDefault::of(this).on_spell_inv(player, inv_index, item_id, spell_enum);
        SPELL_INV_TRIGGER_BLOCK_SPELL_INV: fn(&Obj, &Player, Option<i32>, Option<i32>, Spells) -> bool = |this, player, inv_index, item_id, spell_enum| DefaultsDefault::of(this).block_spell_inv(player, inv_index, item_id, spell_enum);
        SPELL_PLAYER_TRIGGER_ON_SPELL_PLAYER: for<'b> fn(&'b Obj, &'b Player, &'b Player, Spells) -> Later<'b, ()> = |this, player, affected_player, spell_enum| DefaultsDefault::of(this).on_spell_player(player, affected_player, spell_enum);
        SPELL_PLAYER_TRIGGER_BLOCK_SPELL_PLAYER: fn(&Obj, &Player, &Player, Spells) -> bool = |this, player, affected_player, spell_enum| DefaultsDefault::of(this).block_spell_player(player, affected_player, spell_enum);
        SPELL_NPC_TRIGGER_ON_SPELL_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| DefaultsDefault::of(this).on_spell_npc(player, n);
        SPELL_NPC_TRIGGER_BLOCK_SPELL_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| DefaultsDefault::of(this).block_spell_npc(player, n);
        SPELL_LOC_TRIGGER_ON_SPELL_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b SpellDef) -> Later<'b, ()> = |this, player, obj, spell| DefaultsDefault::of(this).on_spell_loc(player, obj, spell);
        SPELL_LOC_TRIGGER_BLOCK_SPELL_LOC: fn(&Obj, &Player, &GameObject, &SpellDef) -> bool = |this, player, obj, spell| DefaultsDefault::of(this).block_spell_loc(player, obj, spell);
        ESCAPE_NPC_TRIGGER_ON_ESCAPE_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| DefaultsDefault::of(this).on_escape_npc(player, n);
        ESCAPE_NPC_TRIGGER_BLOCK_ESCAPE_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| DefaultsDefault::of(this).block_escape_npc(player, n);
        PLAYER_RANGE_PLAYER_TRIGGER_ON_PLAYER_RANGE_PLAYER: for<'b> fn(&'b Obj, &'b Player, &'b Player) -> Later<'b, ()> = |this, player, affected_mob| DefaultsDefault::of(this).on_player_range_player(player, affected_mob);
        PLAYER_RANGE_PLAYER_TRIGGER_BLOCK_PLAYER_RANGE_PLAYER: fn(&Obj, &Player, &Player) -> bool = |this, player, affected_mob| DefaultsDefault::of(this).block_player_range_player(player, affected_mob);
        PLAYER_RANGE_NPC_TRIGGER_ON_PLAYER_RANGE_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| DefaultsDefault::of(this).on_player_range_npc(player, n);
        PLAYER_RANGE_NPC_TRIGGER_BLOCK_PLAYER_RANGE_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| DefaultsDefault::of(this).block_player_range_npc(player, n);
        STARTUP_TRIGGER_ON_STARTUP: for<'b> fn(&'b Obj) -> Later<'b, ()> = |this| DefaultsDefault::of(this).on_startup();
        STARTUP_TRIGGER_BLOCK_STARTUP: fn(&Obj) -> bool = |this| DefaultsDefault::of(this).block_startup();
        REMOVE_OBJ_TRIGGER_ON_REMOVE_OBJ: for<'b> fn(&'b Obj, &'b Player, Option<i32>, &'b UnequipRequest) -> Later<'b, ()> = |this, player, inv_index, request| DefaultsDefault::of(this).on_remove_obj(player, inv_index, request);
        REMOVE_OBJ_TRIGGER_BLOCK_REMOVE_OBJ: fn(&Obj, &Player, Option<i32>, &UnequipRequest) -> bool = |this, player, inv_index, request| DefaultsDefault::of(this).block_remove_obj(player, inv_index, request);
        WEAR_OBJ_TRIGGER_ON_WEAR_OBJ: for<'b> fn(&'b Obj, &'b Player, Option<i32>, &'b EquipRequest) -> Later<'b, ()> = |this, player, inv_index, request| DefaultsDefault::of(this).on_wear_obj(player, inv_index, request);
        WEAR_OBJ_TRIGGER_BLOCK_WEAR_OBJ: fn(&Obj, &Player, Option<i32>, &EquipRequest) -> bool = |this, player, inv_index, request| DefaultsDefault::of(this).block_wear_obj(player, inv_index, request);
        TIMED_EVENT_TRIGGER_ON_TIMED_EVENT: for<'b> fn(&'b Obj, &'b Player) -> Later<'b, ()> = |this, player| DefaultsDefault::of(this).on_timed_event(player);
        TIMED_EVENT_TRIGGER_BLOCK_TIMED_EVENT: fn(&Obj, &Player) -> bool = |this, player| DefaultsDefault::of(this).block_timed_event(player);
    }
}

impl DefaultsDefault {
    #[allow(non_snake_case)]
    pub fn doors() -> &'static Field<DoorAction> {
        static_field!(DoorAction = DoorAction::new())
    }
    #[allow(non_snake_case)]
    pub fn ladders() -> &'static Field<Ladders> {
        static_field!(Ladders = Ladders::new())
    }
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn on_use_npc<'a>(&'a self, player: &'a Player, npc: &'a Npc, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            player.message(&s("Nothing interesting happens"));
        })
    }
    pub fn block_use_npc(&self, player: &Player, npc: &Npc, item: &Item) -> bool {
        return false;
    }
    pub fn on_use_loc<'a>(&'a self, owner: &'a Player, object: &'a GameObject, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if DefaultsDefault::doors().get().block_inv_use_on_wall_object(object, item, owner) {
                DefaultsDefault::doors().get().on_inv_use_on_wall_object(object, item, owner).await;
            } else {
                owner.message(&s("Nothing interesting happens"));
            }
        })
    }
    pub fn block_use_loc(&self, player: &Player, obj: &GameObject, item: &Item) -> bool {
        return false;
    }
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if DefaultsDefault::doors().get().block_object_action(obj, command, player) {
                DefaultsDefault::doors().get().on_object_action(obj, command, player).await;
            } else if DefaultsDefault::ladders().get().block_object_action(obj, command, player) {
                DefaultsDefault::ladders().get().on_object_action(obj, command, player).await;
            } else {
                player.message(&s("Nothing interesting happens"));
            }
        })
    }
    pub fn block_op_loc(&self, player: &Player, obj: &GameObject, command: &Str) -> bool {
        return false;
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            player.message(&cat!("The ", n.get_def().get_name(), " does not appear interested in talking"));
        })
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return false;
    }
    pub fn on_use_bound<'a>(&'a self, owner: &'a Player, object: &'a GameObject, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if DefaultsDefault::doors().get().block_inv_use_on_wall_object(object, item, owner) {
                DefaultsDefault::doors().get().on_inv_use_on_wall_object(object, item, owner).await;
            } else {
                owner.message(&s("Nothing interesting happens"));
            }
        })
    }
    pub fn block_use_bound(&self, player: &Player, obj: &GameObject, item: &Item) -> bool {
        return false;
    }
    pub fn on_op_bound<'a>(&'a self, player: &'a Player, obj: &'a GameObject, click: Option<i32>) -> Later<'a, ()> {
        Box::pin(async move {
            if DefaultsDefault::doors().get().block_wall_object_action(obj, click, player) {
                DefaultsDefault::doors().get().on_wall_object_action(obj, click, player).await;
            } else {
                player.message(&s("Nothing interesting happens"));
            }
        })
    }
    pub fn block_op_bound(&self, player: &Player, obj: &GameObject, click: Option<i32>) -> bool {
        return false;
    }
    pub fn on_cat_growth<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
        })
    }
    pub fn block_cat_growth(&self, player: &Player) -> bool {
        return false;
    }
    pub fn on_wine_ferment<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
        })
    }
    pub fn block_wine_ferment(&self, player: &Player) -> bool {
        return false;
    }
    pub fn on_command<'a>(&'a self, player: &'a Player, cmd: &'a Str, args: &'a Array<Str>) -> Later<'a, ()> {
        Box::pin(async move {
        })
    }
    pub fn block_command(&self, player: &Player, cmd: &Str, args: &Array<Str>) -> bool {
        return false;
    }
    pub fn on_drop_obj<'a>(&'a self, player: &'a Player, inv_index: Option<i32>, item: &'a Item, from_inventory: Option<bool>) -> Later<'a, ()> {
        Box::pin(async move {
            let amount_to_drop: i32 = item.get_amount();
            DropObject::batch_drop(player, item, from_inventory, amount_to_drop, amount_to_drop, inv_index.unwrap()).await;
        })
    }
    pub fn block_drop_obj(&self, player: &Player, inv_index: Option<i32>, item: &Item, from_inventory: Option<bool>) -> bool {
        return false;
    }
    pub fn on_op_inv<'a>(&'a self, player: &'a Player, inv_index: Option<i32>, item: &'a Item, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            player.message(&s("Nothing interesting happens"));
        })
    }
    pub fn block_op_inv(&self, player: &Player, inv_index: Option<i32>, item: &Item, command: &Str) -> bool {
        return false;
    }
    pub fn on_use_obj<'a>(&'a self, player: &'a Player, item: &'a GroundItem, my_item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            player.message(&s("Nothing interesting happens"));
        })
    }
    pub fn block_use_obj(&self, player: &Player, item: &GroundItem, my_item: &Item) -> bool {
        return false;
    }
    pub fn on_use_inv<'a>(&'a self, player: &'a Player, inv_index: Option<i32>, item1: &'a Item, item2: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            player.message(&s("Nothing interesting happens"));
        })
    }
    pub fn block_use_inv(&self, player: &Player, inv_index: Option<i32>, item1: &Item, item2: &Item) -> bool {
        return false;
    }
    pub fn on_use_player<'a>(&'a self, player: &'a Player, other_player: &'a Player, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            player.message(&s("Nothing interesting happens"));
        })
    }
    pub fn block_use_player(&self, player: &Player, other_player: &Player, item: &Item) -> bool {
        return false;
    }
    pub fn on_op_npc<'a>(&'a self, player: &'a Player, n: &'a Npc, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
        })
    }
    pub fn block_op_npc(&self, player: &Player, n: &Npc, command: &Str) -> bool {
        return false;
    }
    pub fn on_take_obj<'a>(&'a self, player: &'a Player, i: &'a GroundItem) -> Later<'a, ()> {
        Box::pin(async move {
            player.set_last_tile_clicked(&null());
            player.ground_item_take(i);
        })
    }
    pub fn block_take_obj(&self, player: &Player, i: &GroundItem) -> bool {
        return false;
    }
    pub fn on_attack_player<'a>(&'a self, player: &'a Player, affected_mob: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            if affected_mob.get_location().in_bounds(220, 107, 224, 111) {
                player.message(&s("Here kolodion protects all from your attack"));
                player.face(affected_mob);
                return;
            }
            if AttackPlayer::attack_prevented(player, affected_mob) {
                return;
            }
            player.start_combat(affected_mob);
        })
    }
    pub fn block_attack_player(&self, player: &Player, affected_mob: &Player) -> bool {
        return false;
    }
    pub fn on_attack_npc<'a>(&'a self, player: &'a Player, affectedmob: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            player.set_last_tile_clicked(&null());
            player.start_combat(affectedmob);
        })
    }
    pub fn block_attack_npc(&self, player: &Player, affectedmob: &Npc) -> bool {
        return false;
    }
    pub fn on_player_death<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
        })
    }
    pub fn block_player_death(&self, player: &Player) -> bool {
        return false;
    }
    pub fn on_kill_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
        })
    }
    pub fn block_kill_npc(&self, player: &Player, n: &Npc) -> bool {
        return false;
    }
    pub fn on_player_killed_player<'a>(&'a self, killer: &'a Player, killed: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
        })
    }
    pub fn block_player_killed_player(&self, killer: &Player, killed: &Player) -> bool {
        return false;
    }
    pub fn on_player_login<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
        })
    }
    pub fn block_player_login(&self, player: &Player) -> bool {
        return false;
    }
    pub fn on_player_logout<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
        })
    }
    pub fn block_player_logout(&self, player: &Player) -> bool {
        return false;
    }
    pub fn on_spell_inv<'a>(&'a self, player: &'a Player, inv_index: Option<i32>, item_id: Option<i32>, spell_enum: Spells) -> Later<'a, ()> {
        Box::pin(async move {
        })
    }
    pub fn block_spell_inv(&self, player: &Player, inv_index: Option<i32>, item_id: Option<i32>, spell_enum: Spells) -> bool {
        return false;
    }
    pub fn on_spell_player<'a>(&'a self, player: &'a Player, affected_player: &'a Player, spell_enum: Spells) -> Later<'a, ()> {
        Box::pin(async move {
        })
    }
    pub fn block_spell_player(&self, player: &Player, affected_player: &Player, spell_enum: Spells) -> bool {
        return false;
    }
    pub fn on_spell_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
        })
    }
    pub fn block_spell_npc(&self, player: &Player, n: &Npc) -> bool {
        return false;
    }
    pub fn on_spell_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, spell: &'a SpellDef) -> Later<'a, ()> {
        Box::pin(async move {
        })
    }
    pub fn block_spell_loc(&self, player: &Player, obj: &GameObject, spell: &SpellDef) -> bool {
        return false;
    }
    pub fn on_escape_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
        })
    }
    pub fn block_escape_npc(&self, player: &Player, n: &Npc) -> bool {
        return false;
    }
    pub fn on_player_range_player<'a>(&'a self, player: &'a Player, affected_mob: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
        })
    }
    pub fn block_player_range_player(&self, player: &Player, affected_mob: &Player) -> bool {
        return false;
    }
    pub fn on_player_range_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
        })
    }
    pub fn block_player_range_npc(&self, player: &Player, n: &Npc) -> bool {
        return false;
    }
    pub fn on_startup<'a>(&'a self) -> Later<'a, ()> {
        Box::pin(async move {
        })
    }
    pub fn block_startup(&self) -> bool {
        return false;
    }
    pub fn on_remove_obj<'a>(&'a self, player: &'a Player, inv_index: Option<i32>, request: &'a UnequipRequest) -> Later<'a, ()> {
        Box::pin(async move {
            request.f().player.get().get_carried_items().get_equipment().unequip_item(request);
        })
    }
    pub fn block_remove_obj(&self, player: &Player, inv_index: Option<i32>, request: &UnequipRequest) -> bool {
        return false;
    }
    pub fn on_wear_obj<'a>(&'a self, player: &'a Player, inv_index: Option<i32>, request: &'a EquipRequest) -> Later<'a, ()> {
        Box::pin(async move {
            request.f().player.get().get_carried_items().get_equipment().equip_item(request);
        })
    }
    pub fn block_wear_obj(&self, player: &Player, inv_index: Option<i32>, request: &EquipRequest) -> bool {
        return false;
    }
    pub fn on_timed_event<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
        })
    }
    pub fn block_timed_event(&self, player: &Player) -> bool {
        return false;
    }
}
