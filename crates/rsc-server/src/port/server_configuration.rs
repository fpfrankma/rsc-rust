//! The settings, as far as the code still reads them. Written by tools/translate.

use crate::prelude::*;

class! {
    pub ServerConfiguration(ServerConfigurationFields): Obj, "com.openrsc.server.ServerConfiguration" [] {
        aggro_range: i32,
        allow_bearded_ladies: bool,
        auto_save: i32,
        baby_mode_level_threshold: i32,
        bad_syntax_prefix: Str,
        based_map_data: i32,
        batch_progression: bool,
        can_offer_untradeables: bool,
        can_retrieve_post_quest_items: bool,
        can_use_cracker_on_self: bool,
        char_name_can_equal_global: bool,
        client_version: i32,
        coin_bank: bool,
        combat_exp_rate: f64,
        combat_level_non_melee_mask: i32,
        config_dir: Str,
        custom_improvements: bool,
        db_table_prefix: Str,
        divided_good_evil: bool,
        dwarven_ring_bonus: i32,
        dwarven_ring_uses: i32,
        equip_quest_items_without_quests: bool,
        experience_limit: i32,
        fermented_wine: bool,
        game_tick: i32,
        gather_tool_on_scenery: bool,
        global_message_cooldown: i32,
        global_message_reading_total_level_req: i32,
        global_message_total_level_req: i32,
        idle_timer: i32,
        influence_instead_qp: bool,
        lacks_gold_smithing: bool,
        lacks_prayers: bool,
        locked_post_quest_regions_accessible: bool,
        loose_shallow_water_check: bool,
        looted_chests_stuck: bool,
        max_connections_per_ip: i32,
        max_connections_per_second: i32,
        max_logins_per_second: i32,
        max_logins_per_server_per_tick: i32,
        max_packets_per_second: i32,
        max_password_guesses_per_five_minutes: i32,
        max_players: i32,
        max_players_per_ip: i32,
        max_pvp_melee_attack_distance: i32,
        max_ticks_until_full_walking_speed: i32,
        max_walking_speed: i32,
        member_world: bool,
        message_prefix: Str,
        milliseconds_between_casts: i32,
        more_shafts_per_better_log: bool,
        network_flood_ip_ban_minutes: i32,
        no_confirm_trades: bool,
        no_level_requirement_wield: bool,
        npc_aggro_dont_check_level: bool,
        npc_blocking: i32,
        npc_kill_messages: bool,
        npc_kill_messages_filter: bool,
        npc_kill_messages_np_cs: Str,
        npc_respawn_multiplier: f64,
        packet_limit: i32,
        pidless_catching: bool,
        player_blocking: i32,
        player_level_limit: i32,
        pvm_catching_distance: i32,
        pvp_catching_distance: i32,
        pvp_reattack_timer: i32,
        ranged_gives_xp_hit: bool,
        rapid_cast_spells: bool,
        respawn_location_x: i32,
        respawn_location_y: i32,
        restrict_item_id: i32,
        ring_of_forging_uses: i32,
        ring_of_recoil_limit: i32,
        server_name: Str,
        show_tutorial_skip_option: bool,
        shuffle_pid_order_interval: i32,
        skilling_exp_rate: f64,
        skull_boost: f64,
        spell_range_distance: i32,
        strict_check_all: bool,
        strict_pdart_check: bool,
        strict_pknife_check: bool,
        strict_pspear_check: bool,
        timed_event_interval: i32,
        tolerate_bank_pins: bool,
        uses_pk_mode: bool,
        uses_retro_stock_sensitivity: bool,
        view_distance: i32,
        want_bank_notes: bool,
        want_bugged_claws_xp: bool,
        want_chain_legs: bool,
        want_combat_odyssey: bool,
        want_custom_leather: bool,
        want_custom_quests: bool,
        want_custom_sprites: bool,
        want_custom_walk_speed: bool,
        want_equipment_tab: bool,
        want_fatigue: bool,
        want_fixed_broken_mechanics: bool,
        want_global_friend: bool,
        want_global_rules_agreement: bool,
        want_harvesting: bool,
        want_openpk_points: bool,
        want_pets: bool,
        want_runecraft: bool,
        want_woodcutting_guild: bool,
        wilderness_boost: f64,
        world_number: i32,
    }
    methods {
    }
}

impl ServerConfiguration {
    pub fn new() -> Self {
        let this = Self::create();
        this.f().aggro_range.set(1);
        this.f().allow_bearded_ladies.set(false);
        this.f().auto_save.set(120000);
        this.f().baby_mode_level_threshold.set(0);
        this.f().bad_syntax_prefix.set(s("@gre@System message:@whi@  Invalid Syntax: ::"));
        this.f().based_map_data.set(64);
        this.f().batch_progression.set(false);
        this.f().can_offer_untradeables.set(false);
        this.f().can_retrieve_post_quest_items.set(false);
        this.f().can_use_cracker_on_self.set(false);
        this.f().char_name_can_equal_global.set(false);
        this.f().client_version.set(10010);
        this.f().coin_bank.set(false);
        this.f().combat_exp_rate.set(1.0);
        this.f().combat_level_non_melee_mask.set(7);
        this.f().config_dir.set(s("conf\\server"));
        this.f().custom_improvements.set(false);
        this.f().db_table_prefix.set(s(""));
        this.f().divided_good_evil.set(false);
        this.f().dwarven_ring_bonus.set(3);
        this.f().dwarven_ring_uses.set(29);
        this.f().equip_quest_items_without_quests.set(false);
        this.f().experience_limit.set(-1);
        this.f().fermented_wine.set(false);
        this.f().game_tick.set(640);
        this.f().gather_tool_on_scenery.set(false);
        this.f().global_message_cooldown.set(15000);
        this.f().global_message_reading_total_level_req.set(0);
        this.f().global_message_total_level_req.set(150);
        this.f().idle_timer.set(300000);
        this.f().influence_instead_qp.set(false);
        this.f().lacks_gold_smithing.set(false);
        this.f().lacks_prayers.set(false);
        this.f().locked_post_quest_regions_accessible.set(false);
        this.f().loose_shallow_water_check.set(false);
        this.f().looted_chests_stuck.set(false);
        this.f().max_connections_per_ip.set(20);
        this.f().max_connections_per_second.set(20);
        this.f().max_logins_per_second.set(2);
        this.f().max_logins_per_server_per_tick.set(5);
        this.f().max_packets_per_second.set(100);
        this.f().max_password_guesses_per_five_minutes.set(10);
        this.f().max_players.set(2000);
        this.f().max_players_per_ip.set(3);
        this.f().max_pvp_melee_attack_distance.set(3);
        this.f().max_ticks_until_full_walking_speed.set(0);
        this.f().max_walking_speed.set(1);
        this.f().member_world.set(true);
        this.f().message_prefix.set(s("@gre@System message:@whi@ "));
        this.f().milliseconds_between_casts.set(1900);
        this.f().more_shafts_per_better_log.set(false);
        this.f().network_flood_ip_ban_minutes.set(5);
        this.f().no_confirm_trades.set(false);
        this.f().no_level_requirement_wield.set(false);
        this.f().npc_aggro_dont_check_level.set(false);
        this.f().npc_blocking.set(2);
        this.f().npc_kill_messages.set(true);
        this.f().npc_kill_messages_filter.set(true);
        this.f().npc_kill_messages_np_cs.set(s("King Black Dragon,Salarin the twisted"));
        this.f().npc_respawn_multiplier.set(1.0);
        this.f().packet_limit.set(100);
        this.f().pidless_catching.set(true);
        this.f().player_blocking.set(1);
        this.f().player_level_limit.set(99);
        this.f().pvm_catching_distance.set(1);
        this.f().pvp_catching_distance.set(1);
        this.f().pvp_reattack_timer.set(5);
        this.f().ranged_gives_xp_hit.set(false);
        this.f().rapid_cast_spells.set(false);
        this.f().respawn_location_x.set(120);
        this.f().respawn_location_y.set(648);
        this.f().restrict_item_id.set(1289);
        this.f().ring_of_forging_uses.set(75);
        this.f().ring_of_recoil_limit.set(40);
        this.f().server_name.set(s("RSC Preservation"));
        this.f().show_tutorial_skip_option.set(true);
        this.f().shuffle_pid_order_interval.set(500);
        this.f().skilling_exp_rate.set(1.0);
        this.f().skull_boost.set(0.0);
        this.f().spell_range_distance.set(4);
        this.f().strict_check_all.set(false);
        this.f().strict_pdart_check.set(false);
        this.f().strict_pknife_check.set(false);
        this.f().strict_pspear_check.set(false);
        this.f().timed_event_interval.set(30000);
        this.f().tolerate_bank_pins.set(true);
        this.f().uses_pk_mode.set(false);
        this.f().uses_retro_stock_sensitivity.set(false);
        this.f().view_distance.set(2);
        this.f().want_bank_notes.set(false);
        this.f().want_bugged_claws_xp.set(true);
        this.f().want_chain_legs.set(false);
        this.f().want_combat_odyssey.set(false);
        this.f().want_custom_leather.set(false);
        this.f().want_custom_quests.set(false);
        this.f().want_custom_sprites.set(false);
        this.f().want_custom_walk_speed.set(false);
        this.f().want_equipment_tab.set(false);
        this.f().want_fatigue.set(true);
        this.f().want_fixed_broken_mechanics.set(true);
        this.f().want_global_friend.set(true);
        this.f().want_global_rules_agreement.set(true);
        this.f().want_harvesting.set(false);
        this.f().want_openpk_points.set(false);
        this.f().want_pets.set(false);
        this.f().want_runecraft.set(false);
        this.f().want_woodcutting_guild.set(false);
        this.f().wilderness_boost.set(0.0);
        this.f().world_number.set(1);
        this
    }
}
