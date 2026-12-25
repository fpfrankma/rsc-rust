// Translated from com.openrsc.server.net.rsc.generators.impl.Payload203Generator by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Payload203Generator(Payload203GeneratorFields): Obj, "com.openrsc.server.net.rsc.generators.impl.Payload203Generator" [PayloadGenerator] {
        opcodes: Map<OpcodeOut, Option<i32>>,
    }
    methods {
        PAYLOAD_GENERATOR_FROM_OPCODE_ENUM: fn(&Obj, &Object, &Player) -> PacketBuilder = |this, opcode, player| Payload203Generator::of(this).from_opcode_enum(opcode.cast(), player);
        PAYLOAD_GENERATOR_GENERATE: fn(&Obj, &AbstractStruct, &Player) -> Packet = |this, payload, player| Payload203Generator::of(this).generate(payload, player);
    }
}

impl Payload203Generator {
    #[allow(non_snake_case)]
    pub fn opcodes203() -> &'static Field<Map<OpcodeOut, Option<i32>>> {
        static_field!(Map<OpcodeOut, Option<i32>> = {
    let it = Map::<OpcodeOut, Option<i32>>::new();
    it.put(&OpcodeOut::SEND_LOGOUT_REQUEST_CONFIRM, &Some(4));
    it.put(&OpcodeOut::SEND_QUESTS, &Some(5));
    it.put(&OpcodeOut::SEND_DUEL_OPPONENTS_ITEMS, &Some(6));
    it.put(&OpcodeOut::SEND_TRADE_ACCEPTED, &Some(15));
    it.put(&OpcodeOut::SEND_TRADE_OPEN_CONFIRM, &Some(20));
    it.put(&OpcodeOut::SEND_WORLD_INFO, &Some(25));
    it.put(&OpcodeOut::SEND_DUEL_SETTINGS, &Some(30));
    it.put(&OpcodeOut::SEND_EXPERIENCE, &Some(33));
    it.put(&OpcodeOut::SEND_BUBBLE, &Some(36));
    it.put(&OpcodeOut::SEND_BANK_OPEN, &Some(42));
    it.put(&OpcodeOut::SEND_SCENERY_HANDLER, &Some(48));
    it.put(&OpcodeOut::SEND_PRIVACY_SETTINGS, &Some(51));
    it.put(&OpcodeOut::SEND_SYSTEM_UPDATE, &Some(52));
    it.put(&OpcodeOut::SEND_INVENTORY, &Some(53));
    it.put(&OpcodeOut::SEND_APPEARANCE_SCREEN, &Some(59));
    it.put(&OpcodeOut::SEND_NPC_COORDS, &Some(79));
    it.put(&OpcodeOut::SEND_DEATH, &Some(83));
    it.put(&OpcodeOut::SEND_STOPSLEEP, &Some(84));
    it.put(&OpcodeOut::SEND_BOX2, &Some(89));
    it.put(&OpcodeOut::SEND_INVENTORY_UPDATEITEM, &Some(90));
    it.put(&OpcodeOut::SEND_BOUNDARY_HANDLER, &Some(91));
    it.put(&OpcodeOut::SEND_TRADE_WINDOW, &Some(92));
    it.put(&OpcodeOut::SEND_TRADE_OTHER_ITEMS, &Some(97));
    it.put(&OpcodeOut::SEND_GROUND_ITEM_HANDLER, &Some(99));
    it.put(&OpcodeOut::SEND_SHOP_OPEN, &Some(101));
    it.put(&OpcodeOut::SEND_UPDATE_NPC, &Some(104));
    it.put(&OpcodeOut::SEND_IGNORE_LIST, &Some(109));
    it.put(&OpcodeOut::SEND_FATIGUE, &Some(114));
    it.put(&OpcodeOut::SEND_SLEEPSCREEN, &Some(117));
    it.put(&OpcodeOut::SEND_PRIVATE_MESSAGE, &Some(120));
    it.put(&OpcodeOut::SEND_INVENTORY_REMOVE_ITEM, &Some(123));
    it.put(&OpcodeOut::SEND_TRADE_CLOSE, &Some(128));
    it.put(&OpcodeOut::SEND_SERVER_MESSAGE, &Some(131));
    it.put(&OpcodeOut::SEND_SHOP_CLOSE, &Some(137));
    it.put(&OpcodeOut::SEND_FRIEND_LIST, &Some(71));
    it.put(&OpcodeOut::SEND_FRIEND_UPDATE, &Some(149));
    it.put(&OpcodeOut::SEND_EQUIPMENT_STATS, &Some(153));
    it.put(&OpcodeOut::SEND_STATS, &Some(156));
    it.put(&OpcodeOut::SEND_STAT, &Some(159));
    it.put(&OpcodeOut::SEND_TRADE_OTHER_ACCEPTED, &Some(162));
    it.put(&OpcodeOut::SEND_DUEL_CONFIRMWINDOW, &Some(172));
    it.put(&OpcodeOut::SEND_DUEL_WINDOW, &Some(176));
    it.put(&OpcodeOut::SEND_WELCOME_INFO, &Some(182));
    it.put(&OpcodeOut::SEND_CANT_LOGOUT, &Some(183));
    it.put(&OpcodeOut::SEND_PLAYER_COORDS, &Some(191));
    it.put(&OpcodeOut::SEND_SLEEPWORD_INCORRECT, &Some(194));
    it.put(&OpcodeOut::SEND_BANK_CLOSE, &Some(203));
    it.put(&OpcodeOut::SEND_PLAY_SOUND, &Some(204));
    it.put(&OpcodeOut::SEND_PRAYERS_ACTIVE, &Some(206));
    it.put(&OpcodeOut::SEND_DUEL_ACCEPTED, &Some(210));
    it.put(&OpcodeOut::SEND_REMOVE_WORLD_ENTITY, &Some(211));
    it.put(&OpcodeOut::SEND_BOX, &Some(222));
    it.put(&OpcodeOut::SEND_DUEL_CLOSE, &Some(225));
    it.put(&OpcodeOut::SEND_UPDATE_PLAYERS, &Some(234));
    it.put(&OpcodeOut::SEND_GAME_SETTINGS, &Some(240));
    it.put(&OpcodeOut::SEND_SLEEP_FATIGUE, &Some(244));
    it.put(&OpcodeOut::SEND_OPTIONS_MENU_OPEN, &Some(245));
    it.put(&OpcodeOut::SEND_BANK_UPDATE, &Some(249));
    it.put(&OpcodeOut::SEND_OPTIONS_MENU_CLOSE, &Some(252));
    it.put(&OpcodeOut::SEND_DUEL_OTHER_ACCEPTED, &Some(253));
    it
})
    }
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        self.f().opcodes.set(Payload203Generator::opcodes203().get());
    }
    pub fn new_1(opcodes: &Map<OpcodeOut, Option<i32>>) -> Self {
        let this = Self::create();
        this.init_1(opcodes);
        this
    }
    pub fn init_1(&self, opcodes: &Map<OpcodeOut, Option<i32>>) {
        self.f().opcodes.set(opcodes.clone());
    }
    pub fn from_opcode_enum(&self, opcode: OpcodeOut, player: &Player) -> PacketBuilder {
        let mut builder: PacketBuilder = null();
        let opcode_num: Option<i32> = self.f().opcodes.get().get_or_default(&opcode, &null::<Option<i32>>());
        if !opcode_num.is_null() {
            builder = PacketBuilder::new().set_id(opcode_num.unwrap());
        }
        return builder.clone();
    }
    pub fn generate(&self, payload: &AbstractStruct, player: &Player) -> Packet {
        let builder: PacketBuilder = self.from_opcode_enum(payload.get_opcode().cast::<OpcodeOut>(), player);
        let possibly_valid: bool = true;
        if !builder.is_null() && possibly_valid {
            match payload.get_opcode().cast::<OpcodeOut>().checked() {
                OpcodeOut::SEND_LOGOUT_REQUEST_CONFIRM | OpcodeOut::SEND_CANT_LOGOUT | OpcodeOut::SEND_APPEARANCE_SCREEN | OpcodeOut::SEND_DEATH | OpcodeOut::SEND_SLEEPWORD_INCORRECT | OpcodeOut::SEND_STOPSLEEP | OpcodeOut::SEND_TRADE_CLOSE | OpcodeOut::SEND_DUEL_CLOSE | OpcodeOut::SEND_BANK_CLOSE | OpcodeOut::SEND_SHOP_CLOSE | OpcodeOut::SEND_OPTIONS_MENU_CLOSE => {
                }
                OpcodeOut::SEND_BOX | OpcodeOut::SEND_BOX2 => {
                    let mb: MessageBoxStruct = payload.cast::<MessageBoxStruct>();
                    let mut message: Str = mb.f().message.get();
                    if message.length() > 4975 {
                        message = message.substring(0, 4975);
                    }
                    builder.write_non_terminated_string(&message);
                }
                OpcodeOut::SEND_OPTIONS_MENU_OPEN => {
                    let mo: OutgoingMenuOptionStruct = payload.cast::<OutgoingMenuOptionStruct>();
                    let num_options: i32 = i32::min(mo.f().num_options.get(), 5);
                    builder.write_byte((num_options as i8) as i32);
                    {
                        let mut i: i32 = 0;
                        while i < 5 && i < num_options {
                            builder.write_byte(mo.f().option_texts.get().at(i).length());
                            builder.write_non_terminated_string(&mo.f().option_texts.get().at(i));
                            i += 1;
                        }
                    }
                }
                OpcodeOut::SEND_SYSTEM_UPDATE => {
                    let su: SystemUpdateStruct = payload.cast::<SystemUpdateStruct>();
                    builder.write_short(((su.f().seconds.get() as f64) / 32.0 * 50.0) as i32);
                }
                OpcodeOut::SEND_STATS => {
                    let si: StatInfoStruct = payload.cast::<StatInfoStruct>();
                    builder.write_byte((si.f().current_attack.get() as i8) as i32);
                    builder.write_byte((si.f().current_defense.get() as i8) as i32);
                    builder.write_byte((si.f().current_strength.get() as i8) as i32);
                    builder.write_byte((si.f().current_hits.get() as i8) as i32);
                    builder.write_byte((si.f().current_ranged.get() as i8) as i32);
                    builder.write_byte((si.get_current_prayer() as i8) as i32);
                    builder.write_byte((si.get_current_magic() as i8) as i32);
                    builder.write_byte((si.f().current_cooking.get() as i8) as i32);
                    builder.write_byte((si.f().current_woodcutting.get() as i8) as i32);
                    builder.write_byte((si.f().current_fletching.get() as i8) as i32);
                    builder.write_byte((si.f().current_fishing.get() as i8) as i32);
                    builder.write_byte((si.f().current_firemaking.get() as i8) as i32);
                    builder.write_byte((si.f().current_crafting.get() as i8) as i32);
                    builder.write_byte((si.f().current_smithing.get() as i8) as i32);
                    builder.write_byte((si.f().current_mining.get() as i8) as i32);
                    builder.write_byte((si.f().current_herblaw.get() as i8) as i32);
                    builder.write_byte((si.f().current_agility.get() as i8) as i32);
                    builder.write_byte((si.f().current_thieving.get() as i8) as i32);
                    builder.write_byte((si.f().max_attack.get() as i8) as i32);
                    builder.write_byte((si.f().max_defense.get() as i8) as i32);
                    builder.write_byte((si.f().max_strength.get() as i8) as i32);
                    builder.write_byte((si.f().max_hits.get() as i8) as i32);
                    builder.write_byte((si.f().max_ranged.get() as i8) as i32);
                    builder.write_byte((si.get_max_prayer() as i8) as i32);
                    builder.write_byte((si.get_max_magic() as i8) as i32);
                    builder.write_byte((si.f().max_cooking.get() as i8) as i32);
                    builder.write_byte((si.f().max_woodcutting.get() as i8) as i32);
                    builder.write_byte((si.f().max_fletching.get() as i8) as i32);
                    builder.write_byte((si.f().max_fishing.get() as i8) as i32);
                    builder.write_byte((si.f().max_firemaking.get() as i8) as i32);
                    builder.write_byte((si.f().max_crafting.get() as i8) as i32);
                    builder.write_byte((si.f().max_smithing.get() as i8) as i32);
                    builder.write_byte((si.f().max_mining.get() as i8) as i32);
                    builder.write_byte((si.f().max_herblaw.get() as i8) as i32);
                    builder.write_byte((si.f().max_agility.get() as i8) as i32);
                    builder.write_byte((si.f().max_thieving.get() as i8) as i32);
                    builder.write_int(si.f().experience_attack.get());
                    builder.write_int(si.f().experience_defense.get());
                    builder.write_int(si.f().experience_strength.get());
                    builder.write_int(si.f().experience_hits.get());
                    builder.write_int(si.f().experience_ranged.get());
                    builder.write_int(si.get_experience_prayer());
                    builder.write_int(si.get_experience_magic());
                    builder.write_int(si.f().experience_cooking.get());
                    builder.write_int(si.f().experience_woodcutting.get());
                    builder.write_int(si.f().experience_fletching.get());
                    builder.write_int(si.f().experience_fishing.get());
                    builder.write_int(si.f().experience_firemaking.get());
                    builder.write_int(si.f().experience_crafting.get());
                    builder.write_int(si.f().experience_smithing.get());
                    builder.write_int(si.f().experience_mining.get());
                    builder.write_int(si.f().experience_herblaw.get());
                    builder.write_int(si.f().experience_agility.get());
                    builder.write_int(si.f().experience_thieving.get());
                    builder.write_byte((si.f().quest_points.get() as i8) as i32);
                }
                OpcodeOut::SEND_STAT => {
                    let statup: StatUpdateStruct = payload.cast::<StatUpdateStruct>();
                    builder.write_byte((statup.f().stat_id.get() as i8) as i32);
                    builder.write_byte((statup.f().current_level.get() as i8) as i32);
                    builder.write_byte((statup.f().max_level.get() as i8) as i32);
                    builder.write_int(statup.f().experience.get());
                }
                OpcodeOut::SEND_EXPERIENCE => {
                    let ex: ExperienceStruct = payload.cast::<ExperienceStruct>();
                    builder.write_byte((ex.f().stat_id.get() as i8) as i32);
                    builder.write_int(ex.f().experience.get());
                }
                OpcodeOut::SEND_EQUIPMENT_STATS => {
                    let es: EquipmentStatsStruct = payload.cast::<EquipmentStatsStruct>();
                    builder.write_byte((es.f().armour_points.get() as i8) as i32);
                    builder.write_byte((es.f().weapon_aim_points.get() as i8) as i32);
                    builder.write_byte((es.f().weapon_power_points.get() as i8) as i32);
                    builder.write_byte((es.f().magic_points.get() as i8) as i32);
                    builder.write_byte((es.f().prayer_points.get() as i8) as i32);
                }
                OpcodeOut::SEND_QUESTS => {
                    let qi: QuestInfoStruct = payload.cast::<QuestInfoStruct>();
                    for i in 0..50 {
                        builder.write_byte((qi.f().quest_completed.get().at(i) as i8) as i32);
                    }
                }
                OpcodeOut::SEND_PRAYERS_ACTIVE => {
                    let ps: PrayersActiveStruct = payload.cast::<PrayersActiveStruct>();
                    for active in ps.f().prayer_active.get().each() {
                        builder.write_byte((active as i8) as i32);
                    }
                }
                OpcodeOut::SEND_FATIGUE | OpcodeOut::SEND_SLEEP_FATIGUE => {
                    let fs: FatigueStruct = payload.cast::<FatigueStruct>();
                    builder.write_short(fs.f().server_fatigue.get() / (150000 / 750));
                }
                OpcodeOut::SEND_PLAY_SOUND => {
                    let pls: PlaySoundStruct = payload.cast::<PlaySoundStruct>();
                    builder.write_non_terminated_string(&pls.f().sound_name.get());
                }
                OpcodeOut::SEND_BUBBLE => {
                    let tb: TeleBubbleStruct = payload.cast::<TeleBubbleStruct>();
                    builder.write_byte((tb.f().is_grab.get() as i8) as i32);
                    builder.write_byte((tb.f().local_point.get().get_x() as i8) as i32);
                    builder.write_byte((tb.f().local_point.get().get_y() as i8) as i32);
                }
                OpcodeOut::SEND_GAME_SETTINGS => {
                    let gs: GameSettingsStruct = payload.cast::<GameSettingsStruct>();
                    builder.write_byte((gs.f().camera_mode_auto.get() as i8) as i32);
                    builder.write_byte((gs.f().mouse_button_one.get() as i8) as i32);
                    builder.write_byte((gs.f().sound_disabled.get() as i8) as i32);
                }
                OpcodeOut::SEND_PRIVACY_SETTINGS => {
                    let prs: OutgoingPrivacySettingsStruct = payload.cast::<OutgoingPrivacySettingsStruct>();
                    builder.write_byte((prs.f().block_chat.get() as i8) as i32);
                    builder.write_byte((prs.f().block_private.get() as i8) as i32);
                    builder.write_byte((prs.f().block_trade.get() as i8) as i32);
                    builder.write_byte((prs.f().block_duel.get() as i8) as i32);
                }
                OpcodeOut::SEND_TRADE_WINDOW => {
                    let tsw: TradeShowWindowStruct = payload.cast::<TradeShowWindowStruct>();
                    builder.write_short(tsw.f().server_index.get());
                }
                OpcodeOut::SEND_TRADE_ACCEPTED | OpcodeOut::SEND_TRADE_OTHER_ACCEPTED => {
                    let ta: TradeAcceptStruct = payload.cast::<TradeAcceptStruct>();
                    builder.write_byte((ta.f().accepted.get() as i8) as i32);
                }
                OpcodeOut::SEND_TRADE_OPEN_CONFIRM => {
                    let tc: TradeConfirmStruct = payload.cast::<TradeConfirmStruct>();
                    let mut traded_item_size: i32 = tc.f().opponent_trade_count.get();
                    {
                        let mut i: i32 = 0;
                        while i < traded_item_size {
                            if tc.f().opponent_catalog_i_ds.get().at(i) > ItemId::maxAuthentic {
                                throw(Throwable::new("GameNetworkException", &s("Traded item id is greater than supported in generator").obj().text()));
                            }
                            i += 1;
                        }
                    }
                    builder.write_long(DataConversions::username_to_hash(&tc.f().target_player.get()));
                    builder.write_byte((traded_item_size as i8) as i32);
                    {
                        let mut i: i32 = 0;
                        while i < traded_item_size {
                            builder.write_short(tc.f().opponent_catalog_i_ds.get().at(i));
                            builder.write_int(tc.f().opponent_amounts.get().at(i));
                            i += 1;
                        }
                    }
                    traded_item_size = tc.f().my_count.get();
                    builder.write_byte((traded_item_size as i8) as i32);
                    {
                        let mut i: i32 = 0;
                        while i < traded_item_size {
                            builder.write_short(tc.f().my_catalog_i_ds.get().at(i));
                            builder.write_int(tc.f().my_amounts.get().at(i));
                            i += 1;
                        }
                    }
                }
                OpcodeOut::SEND_TRADE_OTHER_ITEMS => {
                    let tt: TradeTransactionStruct = payload.cast::<TradeTransactionStruct>();
                    let trade_count: i32 = tt.f().opponent_trade_count.get();
                    builder.write_byte((trade_count as i8) as i32);
                    for i in 0..trade_count {
                        builder.write_short(tt.f().opponent_catalog_i_ds.get().at(i));
                        builder.write_int(tt.f().opponent_amounts.get().at(i));
                    }
                }
                OpcodeOut::SEND_DUEL_WINDOW => {
                    let dsw: DuelShowWindowStruct = payload.cast::<DuelShowWindowStruct>();
                    builder.write_short(dsw.f().server_index.get());
                }
                OpcodeOut::SEND_DUEL_OPPONENTS_ITEMS => {
                    let ds: DuelStakeStruct = payload.cast::<DuelStakeStruct>();
                    let others_size: i32 = ds.f().count.get();
                    builder.write_byte((others_size as i8) as i32);
                    for i in 0..others_size {
                        builder.write_short(ds.f().catalog_i_ds.get().at(i));
                        builder.write_int(ds.f().amounts.get().at(i));
                    }
                }
                OpcodeOut::SEND_DUEL_SETTINGS => {
                    let dss: DuelSettingsStruct = payload.cast::<DuelSettingsStruct>();
                    builder.write_byte((dss.f().disallow_retreat.get() as i8) as i32);
                    builder.write_byte((dss.f().disallow_magic.get() as i8) as i32);
                    builder.write_byte((dss.f().disallow_prayer.get() as i8) as i32);
                    builder.write_byte((dss.f().disallow_weapons.get() as i8) as i32);
                }
                OpcodeOut::SEND_DUEL_ACCEPTED | OpcodeOut::SEND_DUEL_OTHER_ACCEPTED => {
                    let da: DuelAcceptStruct = payload.cast::<DuelAcceptStruct>();
                    builder.write_byte((da.f().accepted.get() as i8) as i32);
                }
                OpcodeOut::SEND_DUEL_CONFIRMWINDOW => {
                    let dc: DuelConfirmStruct = payload.cast::<DuelConfirmStruct>();
                    builder.write_long(DataConversions::username_to_hash(&dc.f().target_player.get()));
                    let mut staked_item_size: i32 = dc.f().opponent_duel_count.get();
                    builder.write_byte((staked_item_size as i8) as i32);
                    {
                        let mut i: i32 = 0;
                        while i < staked_item_size {
                            builder.write_short(dc.f().opponent_catalog_i_ds.get().at(i));
                            builder.write_int(dc.f().opponent_amounts.get().at(i));
                            i += 1;
                        }
                    }
                    staked_item_size = dc.f().my_count.get();
                    builder.write_byte((staked_item_size as i8) as i32);
                    {
                        let mut i: i32 = 0;
                        while i < staked_item_size {
                            builder.write_short(dc.f().my_catalog_i_ds.get().at(i));
                            builder.write_int(dc.f().my_amounts.get().at(i));
                            i += 1;
                        }
                    }
                    builder.write_byte((dc.f().disallow_retreat.get() as i8) as i32);
                    builder.write_byte((dc.f().disallow_magic.get() as i8) as i32);
                    builder.write_byte((dc.f().disallow_prayer.get() as i8) as i32);
                    builder.write_byte((dc.f().disallow_weapons.get() as i8) as i32);
                }
                OpcodeOut::SEND_SLEEPSCREEN => {
                    let ss: SleepScreenStruct = payload.cast::<SleepScreenStruct>();
                    builder.write_bytes(&ss.f().image.get());
                }
                OpcodeOut::SEND_FRIEND_LIST => {
                    let fl: FriendListStruct = payload.cast::<FriendListStruct>();
                    let friend_size: i32 = fl.f().list_size.get();
                    builder.write_byte((friend_size as i8) as i32);
                    for i in 0..friend_size {
                        builder.write_long(DataConversions::username_to_hash(&fl.f().name.get().at(i)));
                        if fl.f().world_number.get().at(i) != 0 && fl.f().world_number.get().at(i) != 255 {
                            builder.write_byte(((fl.f().world_number.get().at(i) + 9) as i8) as i32);
                        } else {
                            builder.write_byte((fl.f().world_number.get().at(i) as i8) as i32);
                        }
                    }
                }
                OpcodeOut::SEND_FRIEND_UPDATE => {
                    let fr: FriendUpdateStruct = payload.cast::<FriendUpdateStruct>();
                    builder.write_long(DataConversions::username_to_hash(&fr.f().name.get()));
                    if fr.f().world_number.get() != 0 && fr.f().world_number.get() != 255 {
                        builder.write_byte(((fr.f().world_number.get() + 9) as i8) as i32);
                    } else {
                        builder.write_byte((fr.f().world_number.get() as i8) as i32);
                    }
                }
                OpcodeOut::SEND_IGNORE_LIST => {
                    let il: IgnoreListStruct = payload.cast::<IgnoreListStruct>();
                    let ignore_size: i32 = il.f().list_size.get();
                    builder.write_byte((ignore_size as i8) as i32);
                    for i in 0..ignore_size {
                        builder.write_long(DataConversions::username_to_hash(&il.f().name.get().at(i)));
                    }
                }
                OpcodeOut::SEND_INVENTORY => {
                    let is: InventoryStruct = payload.cast::<InventoryStruct>();
                    let inventory_size: i32 = is.f().inventory_size.get();
                    builder.write_byte((inventory_size as i8) as i32);
                    for i in 0..inventory_size {
                        builder.write_short(is.f().wielded.get().at(i) << 15 | is.f().catalog_i_ds.get().at(i));
                        if is.f().amount.get().at(i) > 0 {
                            builder.write_unsigned_byte_int(is.f().amount.get().at(i));
                        }
                    }
                }
                OpcodeOut::SEND_INVENTORY_REMOVE_ITEM => {
                    let iupr: InventoryUpdateStruct = payload.cast::<InventoryUpdateStruct>();
                    builder.write_byte((iupr.f().slot.get() as i8) as i32);
                }
                OpcodeOut::SEND_INVENTORY_UPDATEITEM => {
                    let iup: InventoryUpdateStruct = payload.cast::<InventoryUpdateStruct>();
                    builder.write_byte((iup.f().slot.get() as i8) as i32);
                    let is_item_null: bool = iup.f().catalog_id.get() == 0 && iup.f().amount.get() == 0;
                    if !is_item_null {
                        builder.write_short(iup.f().catalog_id.get() + (if iup.f().wielded.get() == 1 { 32768 } else { 0 }));
                        if iup.f().amount.get() > 0 {
                            builder.write_unsigned_byte_int(iup.f().amount.get());
                        }
                    } else {
                        builder.write_short(0);
                        builder.write_short(0);
                        builder.write_int(0);
                    }
                }
                OpcodeOut::SEND_BANK_OPEN => {
                    let b: OutgoingBankStruct = payload.cast::<OutgoingBankStruct>();
                    let stored_size: i32 = b.f().items_stored_size.get();
                    let max_bank_size: i32 = b.f().max_bank_size.get();
                    builder.write_byte(if stored_size > 255 { (-1_i8) as i32 } else { stored_size & 255 });
                    builder.write_byte(if max_bank_size > 255 { (-1_i8) as i32 } else { max_bank_size & 255 });
                    for i in 0..stored_size {
                        builder.write_short(b.f().catalog_i_ds.get().at(i));
                        builder.write_unsigned_byte_int(b.f().amount.get().at(i));
                    }
                }
                OpcodeOut::SEND_BANK_UPDATE => {
                    let bu: BankUpdateStruct = payload.cast::<BankUpdateStruct>();
                    builder.write_byte((bu.f().slot.get() as i8) as i32);
                    builder.write_short(bu.f().catalog_id.get());
                    builder.write_unsigned_byte_int(bu.f().amount.get());
                }
                OpcodeOut::SEND_SHOP_OPEN => {
                    let s_: OutgoingShopStruct = payload.cast::<OutgoingShopStruct>();
                    let shop_size: i32 = s_.f().items_stock_size.get();
                    builder.write_byte((shop_size as i8) as i32);
                    builder.write_byte((s_.f().is_general_store.get() as i8) as i32);
                    builder.write_byte((s_.f().sell_modifier.get() as i8) as i32);
                    builder.write_byte((s_.f().buy_modifier.get() as i8) as i32);
                    for i in 0..shop_size {
                        builder.write_short(s_.f().catalog_i_ds.get().at(i));
                        builder.write_short(s_.f().amount.get().at(i));
                        builder.write_byte(MathUtil::bounded_number(s_.f().base_amount.get().at(i) - s_.f().amount.get().at(i), -127, 127));
                    }
                }
                OpcodeOut::SEND_SERVER_MESSAGE => {
                    let m: MessageStruct = payload.cast::<MessageStruct>();
                    builder.write_non_terminated_string(&m.f().message.get());
                }
                OpcodeOut::SEND_PRIVATE_MESSAGE => {
                    let pm: PrivateMessageStruct = payload.cast::<PrivateMessageStruct>();
                    builder.write_long(DataConversions::username_to_hash(&pm.f().player_name.get()));
                    builder.write_int(pm.f().total_sent_messages.get());
                    builder.write_bytes(&StringUtil::compress_message(&pm.f().message.get()));
                }
                OpcodeOut::SEND_WELCOME_INFO => {
                    let sw: WelcomeInfoStruct = payload.cast::<WelcomeInfoStruct>();
                    let ip_string: Str = sw.f().last_ip.get();
                    if !ip_string.contains(&s(":")) {
                        let ip_split: Array<Str> = ip_string.split(&s("\\."));
                        if ip_split.len() == 4 {
                            for i in 0..4 {
                                builder.write_byte(Integer::parse_int(&ip_split.at(i)) & 255);
                            }
                        } else {
                            for i in 0..4 {
                                builder.write_byte(0);
                            }
                        }
                    } else {
                        builder.write_byte(6);
                        let ipv6components: Array<Str> = ip_string.split(&s(":"));
                        let write_me: Array<i8> = Array::<i8>::new(3);
                        let mut byte_idx: i32 = write_me.len() - 1;
                        {
                            let mut i: i32 = ipv6components.len() - 1;
                            while i > 0 && byte_idx > 0 {
                                let result9: Result<Flow<Packet>, Throwable> = attempt(|| {
                                    write_me.set({ let was = byte_idx; byte_idx -= 1; was }, (Integer::parse_int_radix(&ipv6components.at(i), 16) & 255) as i8);
                                    Flow::Next
                                });
                                match result9 {
                                    Ok(Flow::Next) => {}
                                    Ok(_) => unreachable!(),
                                    Err(thrown) => {
                                        if thrown.is_a("NumberFormatException") {
                                            let nfe = thrown;
                                        } else { throw(thrown) }
                                    }
                                }
                                i -= 1;
                            }
                        }
                        {
                            let mut i: i32 = 0;
                            while i < write_me.len() {
                                builder.write_byte(write_me.at(i) as i32);
                                i += 1;
                            }
                        }
                    }
                    builder.write_short(sw.f().days_since_login.get());
                    let days_since_recovery_change: i32 = sw.f().days_since_recovery_change.get();
                    if days_since_recovery_change == -1 {
                        builder.write_byte((-56_i8) as i32);
                    } else if days_since_recovery_change < 14 {
                        builder.write_byte((days_since_recovery_change as i8) as i32);
                    } else {
                        builder.write_byte((-55_i8) as i32);
                    }
                    builder.write_short(sw.f().unread_messages.get() + 1);
                }
                OpcodeOut::SEND_WORLD_INFO => {
                    let wi: WorldInfoStruct = payload.cast::<WorldInfoStruct>();
                    builder.write_short(wi.f().server_index.get());
                    builder.write_short(wi.f().plane_width.get());
                    builder.write_short(wi.f().plane_height.get());
                    builder.write_short(wi.f().plane_floor.get());
                    builder.write_short(wi.f().distance_between_floors.get());
                }
                OpcodeOut::SEND_NPC_COORDS | OpcodeOut::SEND_PLAYER_COORDS => {
                    let mu: MobsUpdateStruct = payload.cast::<MobsUpdateStruct>();
                    builder.start_bit_access();
                    for entry in mu.f().mobs.get().each() {
                        builder.write_bits(entry.get_key().unwrap(), entry.get_value().unwrap());
                    }
                    builder.finish_bit_access();
                }
                OpcodeOut::SEND_UPDATE_NPC | OpcodeOut::SEND_UPDATE_PLAYERS => {
                    let au: AppearanceUpdateStruct = payload.cast::<AppearanceUpdateStruct>();
                    for entry in au.f().info.get().each() {
                        if entry.is::<Option<i8>>() {
                            builder.write_byte(entry.cast::<Option<i8>>().unwrap() as i32);
                        } else if entry.is::<Option<i16>>() {
                            builder.write_short(entry.cast::<Option<i16>>().unwrap() as i32);
                        } else if entry.is::<Option<i32>>() {
                            builder.write_int(entry.cast::<Option<i32>>().unwrap());
                        } else if entry.is::<Option<i64>>() {
                            builder.write_long(entry.cast::<Option<i64>>().unwrap());
                        } else if entry.is::<Option<u16>>() {
                            let value: i32 = entry.cast::<Option<u16>>().unwrap() as i32;
                            builder.write_appearance_byte((value as i8) as i32, 204);
                        } else if entry.is::<Str>() {
                            builder.write_non_terminated_string(&entry.cast::<Str>());
                        } else if entry.is::<RSCString>() {
                            let byte_me: Array<i8> = StringUtil::compress_message(&entry.known().text());
                            builder.write_byte(byte_me.len());
                            builder.write_bytes_3(&byte_me, 0, byte_me.len());
                        }
                    }
                }
                OpcodeOut::SEND_SCENERY_HANDLER => {
                    let go: GameObjectsUpdateStruct = payload.cast::<GameObjectsUpdateStruct>();
                    for object_loc in go.f().objects.get().each() {
                        builder.write_short(object_loc.get_id());
                        builder.write_byte((object_loc.get_x() as i8) as i32);
                        builder.write_byte((object_loc.get_y() as i8) as i32);
                    }
                }
                OpcodeOut::SEND_BOUNDARY_HANDLER => {
                    let go1: GameObjectsUpdateStruct = payload.cast::<GameObjectsUpdateStruct>();
                    for object_loc in go1.f().objects.get().each() {
                        builder.write_short(object_loc.get_id());
                        builder.write_byte((object_loc.get_x() as i8) as i32);
                        builder.write_byte((object_loc.get_y() as i8) as i32);
                        builder.write_byte((object_loc.get_direction() as i8) as i32);
                    }
                }
                OpcodeOut::SEND_GROUND_ITEM_HANDLER => {
                    let gri: GroundItemsUpdateStruct = payload.cast::<GroundItemsUpdateStruct>();
                    for it in gri.f().objects.get().each() {
                        if it.f().respawn_time.get() == -1 {
                            builder.write_byte((-1_i8) as i32);
                        } else {
                            builder.write_short(it.get_id());
                        }
                        builder.write_byte((it.get_x() as i8) as i32);
                        builder.write_byte((it.get_y() as i8) as i32);
                    }
                }
                OpcodeOut::SEND_REMOVE_WORLD_ENTITY => {
                    let cl: ClearLocationsStruct = payload.cast::<ClearLocationsStruct>();
                    for point in cl.f().points.get().each() {
                        builder.write_short(point.get_x());
                        builder.write_short(point.get_y());
                    }
                }
                _ => {}
            }
        }
        return if !builder.is_null() { builder.to_packet() } else { null() };
    }
}
