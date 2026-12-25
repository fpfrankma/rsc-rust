// Translated from com.openrsc.server.plugins.authentic.quests.members.shilovillage.ShiloVillageNazastarool by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub ShiloVillageNazastarool(ShiloVillageNazastaroolFields): Obj, "com.openrsc.server.plugins.authentic.quests.members.shilovillage.ShiloVillageNazastarool" [OpLocTrigger, KillNpcTrigger, EscapeNpcTrigger, SpellNpcTrigger] {
    }
    methods {
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, player, obj, command| ShiloVillageNazastarool::of(this).block_op_loc(player, obj, command);
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, player, obj, command| ShiloVillageNazastarool::of(this).on_op_loc(player, obj, command);
        KILL_NPC_TRIGGER_BLOCK_KILL_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| ShiloVillageNazastarool::of(this).block_kill_npc(player, n);
        KILL_NPC_TRIGGER_ON_KILL_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| ShiloVillageNazastarool::of(this).on_kill_npc(player, n);
        ESCAPE_NPC_TRIGGER_BLOCK_ESCAPE_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| ShiloVillageNazastarool::of(this).block_escape_npc(player, n);
        ESCAPE_NPC_TRIGGER_ON_ESCAPE_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| ShiloVillageNazastarool::of(this).on_escape_npc(player, n);
        SPELL_NPC_TRIGGER_BLOCK_SPELL_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| ShiloVillageNazastarool::of(this).block_spell_npc(player, n);
        SPELL_NPC_TRIGGER_ON_SPELL_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| ShiloVillageNazastarool::of(this).on_spell_npc(player, n);
    }
}

impl ShiloVillageNazastarool {
    pub const TOMB_DOLMEN_Nazastarool: i32 = 724;
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_op_loc(&self, player: &Player, obj: &GameObject, command: &Str) -> bool {
        return obj.get_id() == ShiloVillageNazastarool::TOMB_DOLMEN_Nazastarool;
    }
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == ShiloVillageNazastarool::TOMB_DOLMEN_Nazastarool {
                if player.get_cache().has_key(&s("dolmen_zombie")) && player.get_cache().has_key(&s("dolmen_skeleton")) && player.get_cache().has_key(&s("dolmen_ghost")) {
                    if !player.get_carried_items().get_equipment().has_equipped(ItemId::BEADS_OF_THE_DEAD.id()) {
                        self.choke(player).await;
                    }
                    if player.get_carried_items().has_catalog_id_2(ItemId::RASHILIYA_CORPSE.id(), &Optional::of(&Some(false))) {
                        player.message(&s("You find nothing new on the Dolmen."));
                        return;
                    }
                    Functions::mes(&arr!([s("You search the Dolmen...")]));
                    Functions::delay_1(3).await;
                    Functions::mes(&arr!([s("and find the mumified remains of a human female corpse.")]));
                    Functions::delay_1(3).await;
                    player.message(&s("Do you want to take the corpse?"));
                    let menu: i32 = Functions::multi(player, &arr!([s("Yes, I'll take the remains."), s("No, I'll leave them where they are.")])).await;
                    if menu == 0 {
                        player.message(&s("You carefully place the remains in your inventory."));
                        Functions::give(player, ItemId::RASHILIYA_CORPSE.id(), 1);
                        if !player.get_cache().has_key(&s("rashiliya_corpse")) {
                            player.get_cache().store(&s("rashiliya_corpse"), Some(true));
                        }
                    } else if menu == 1 {
                        player.message(&s("You decide to leave the remains where they are."));
                    }
                    return;
                }
                if !player.get_carried_items().get_equipment().has_equipped(ItemId::BEADS_OF_THE_DEAD.id()) {
                    self.choke(player).await;
                }
                player.message(&s("You touch the Dolmen, and the ground starts to shake."));
                Functions::delay_1(2).await;
                player.message(&s("You hear an unearthly voice booming and "));
                Functions::delay_1(2).await;
                player.message(&s("you step away from the Dolmen in anticipation..."));
                Functions::delay_1(2).await;
                player.teleport(380, 3625);
                if !player.get_carried_items().get_equipment().has_equipped(ItemId::BEADS_OF_THE_DEAD.id()) {
                    self.choke(player).await;
                }
                if !player.get_cache().has_key(&s("dolmen_zombie")) {
                    self.spawn_and_move_away(player, NpcId::NAZASTAROOL_ZOMBIE.id()).await;
                    return;
                }
                if !player.get_cache().has_key(&s("dolmen_skeleton")) {
                    self.spawn_and_move_away(player, NpcId::NAZASTAROOL_SKELETON.id()).await;
                    return;
                }
                if !player.get_cache().has_key(&s("dolmen_ghost")) {
                    self.spawn_and_move_away(player, NpcId::NAZASTAROOL_GHOST.id()).await;
                    return;
                }
            }
        })
    }
    pub fn choke<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::mes(&arr!([s("@red@You feel invisible hands starting to choke you...")]));
            Functions::delay_1(3).await;
            player.damage(Functions::get_current_level(player, Skill::HITS().get().id().unwrap()) / 2);
        })
    }
    pub fn run_from_nazastarool<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            player.teleport(379, 3626);
            n.teleport(378, 3622);
            if n.get_id() == NpcId::NAZASTAROOL_ZOMBIE.id() {
                Functions::npcsay(player, n, &arr!([s("Leave then, and let Rashiliyia rest in peace!"), s("Do not return here or your life will be forfeit!")])).await;
            } else if n.get_id() == NpcId::NAZASTAROOL_SKELETON.id() {
                Functions::npcsay(player, n, &arr!([s("Leave now mortal, sweet Rashiliyia will rest!"), s("Your life will be forfeit if you return!")])).await;
            } else if n.get_id() == NpcId::NAZASTAROOL_GHOST.id() {
                Functions::npcsay(player, n, &arr!([s("Run infidel and never polute the tomb of Rashiliyia again!"), s("A grisly death is what you will meet should you return.")])).await;
            }
            n.remove();
        })
    }
    pub fn spawn_and_move_away<'a>(&'a self, player: &'a Player, npc_id: i32) -> Later<'a, ()> {
        Box::pin(async move {
            let npc: Npc = Functions::addnpc_world_int_int_int_int(&player.get_world(), npc_id, 380, 3625, 60000 * 5);
            Functions::delay_1(2).await;
            npc.teleport(381, 3625);
            if npc.get_id() == NpcId::NAZASTAROOL_ZOMBIE.id() {
                self.zombie_shout(player, &npc).await;
            } else if npc.get_id() == NpcId::NAZASTAROOL_SKELETON.id() {
                self.skeleton_shout(player, &npc).await;
            } else if npc.get_id() == NpcId::NAZASTAROOL_GHOST.id() {
                self.ghost_shout(player, &npc).await;
            }
            npc.start_combat(player);
        })
    }
    pub fn zombie_shout<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::npcsay(player, n, &arr!([s("Who dares disturb Rashiliyias' rest?"), s("I am Nazastarool!"), s("Prepare to die!")])).await;
        })
    }
    pub fn skeleton_shout<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::npcsay(player, n, &arr!([s("Quake in fear, for I am reborn!"), s("Your death will be swift.")])).await;
        })
    }
    pub fn ghost_shout<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::npcsay(player, n, &arr!([s("Nazastarool returns with vengeance!"), s("Soon you will serve Rashiliyia!")])).await;
        })
    }
    pub fn block_kill_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::NAZASTAROOL_ZOMBIE.id() || n.get_id() == NpcId::NAZASTAROOL_SKELETON.id() || n.get_id() == NpcId::NAZASTAROOL_GHOST.id();
    }
    pub fn on_kill_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::NAZASTAROOL_ZOMBIE.id() {
                n.remove();
                if !player.get_cache().has_key(&s("dolmen_zombie")) {
                    player.get_cache().store(&s("dolmen_zombie"), Some(true));
                }
                player.message(&s("You defeat Nazastarool and the corpse falls to  "));
                Functions::delay_1(2).await;
                player.message(&s("the ground. The bones start to move again and   "));
                Functions::delay_1(2).await;
                player.message(&s("soon they reform into a grisly giant skeleton.  "));
                Functions::delay_1(2).await;
                self.spawn_and_move_away(player, NpcId::NAZASTAROOL_SKELETON.id()).await;
            }
            if n.get_id() == NpcId::NAZASTAROOL_SKELETON.id() {
                n.remove();
                if !player.get_cache().has_key(&s("dolmen_skeleton")) {
                    player.get_cache().store(&s("dolmen_skeleton"), Some(true));
                }
                player.message(&s("You defeat the Nazastarool Skeleton as the corpse falls to "));
                Functions::delay_1(2).await;
                player.message(&s("the ground. An ethereal form starts taking shape above the "));
                Functions::delay_1(2).await;
                player.message(&s("bones and you soon face the vengeful ghost of Nazastarool "));
                Functions::delay_1(2).await;
                self.spawn_and_move_away(player, NpcId::NAZASTAROOL_GHOST.id()).await;
            }
            if n.get_id() == NpcId::NAZASTAROOL_GHOST.id() {
                n.remove();
                if !player.get_cache().has_key(&s("dolmen_ghost")) {
                    player.get_cache().store(&s("dolmen_ghost"), Some(true));
                }
                player.message(&s("@yel@Nazastarool: May you perish in the fires of Zamoraks furnace!"));
                Functions::delay_1(2).await;
                player.message(&s("@yel@Nazastarool: May Rashiliyias Curse be upon you!"));
                Functions::delay_1(2).await;
                player.message(&s("You see something appear on the Dolmen"));
            }
        })
    }
    pub fn block_escape_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::NAZASTAROOL_ZOMBIE.id() || n.get_id() == NpcId::NAZASTAROOL_SKELETON.id() || n.get_id() == NpcId::NAZASTAROOL_GHOST.id();
    }
    pub fn on_escape_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::NAZASTAROOL_ZOMBIE.id() || n.get_id() == NpcId::NAZASTAROOL_SKELETON.id() || n.get_id() == NpcId::NAZASTAROOL_GHOST.id() {
                self.run_from_nazastarool(player, n).await;
            }
        })
    }
    pub fn block_spell_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::NAZASTAROOL_ZOMBIE.id() || n.get_id() == NpcId::NAZASTAROOL_SKELETON.id() || n.get_id() == NpcId::NAZASTAROOL_GHOST.id();
    }
    pub fn on_spell_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == NpcId::NAZASTAROOL_ZOMBIE.id() || n.get_id() == NpcId::NAZASTAROOL_SKELETON.id() || n.get_id() == NpcId::NAZASTAROOL_GHOST.id() {
                if !player.get_carried_items().get_equipment().has_equipped(ItemId::BEADS_OF_THE_DEAD.id()) {
                    self.choke(player).await;
                }
                n.get_skills().set_level(Skill::HITS().get().id().unwrap(), n.get_skills().get_max_stat(Skill::HITS().get().id().unwrap()));
            }
        })
    }
}
