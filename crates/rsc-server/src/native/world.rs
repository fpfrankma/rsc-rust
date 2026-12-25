//! Making the world.

use crate::prelude::*;

impl World {
    pub fn new(server: &Server) -> Self {
        let this = Self::create();
        let f = this.f();
        f.server.set(server.clone());
        f.telegrab_enabled.set(true);
        f.members_wild_start.set(48);
        f.members_wild_max.set(56);
        f.god_spells_start.set(1);
        f.god_spells_max.set(5);
        f.event_chest_radius.set(4);
        f.npcs.set(EntityList::new_int(4000));
        f.players.set(EntityList::new_int(EntityList::DEFAULT_CAPACITY));
        f.scenery_locs.set(Map::new());
        f.quests.set(List::copy_on_write());
        f.minigames.set(List::copy_on_write());
        f.shops.set(List::copy_on_write());
        f.player_under_attack_map.set(Map::new());
        f.npc_under_attack_map.set(Map::new());
        f.fishing_trawler.set(Map::new());
        f.global_message_queue.set(List::new());
        f.snapshots.set(List::new());
        f.npc_drops.set(NpcDrops::new(&this));
        f.world_loader.set(WorldLoader::new(&this));
        f.region_manager.set(RegionManager::new(&this));
        f.clan_manager.set(ClanManager::create());
        f.party_manager.set(PartyManager::create());
        f.max_bank_size.set(if server.get_config().f().member_world.get() { 192 } else { 48 });
        this
    }
    pub fn load(&self) {
        self.get_region_manager().load();
        self.get_world_loader().f().world_populator.get().populate_world();
        self.f().npc_drops.get().load();
    }
}
