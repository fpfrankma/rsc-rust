// Translated from com.openrsc.server.net.rsc.parsers.impl.Payload203Parser by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Payload203Parser(Payload203ParserFields): Obj, "com.openrsc.server.net.rsc.parsers.impl.Payload203Parser" [PayloadParser] {
        opcodes: Map<Option<i32>, OpcodeIn>,
    }
    methods {
        PAYLOAD_PARSER_TO_OPCODE_ENUM: fn(&Obj, &Packet, &Player) -> Object = |this, packet, player| Payload203Parser::of(this).to_opcode_enum(packet, player).obj();
        PAYLOAD_PARSER_PARSE: fn(&Obj, &Packet, &Player) -> AbstractStruct = |this, packet, player| Payload203Parser::of(this).parse(packet, player);
    }
}

impl Payload203Parser {
    #[allow(non_snake_case)]
    pub fn opcodes203() -> &'static Field<Map<Option<i32>, OpcodeIn>> {
        Self::class_init();
        static_field!(Map<Option<i32>, OpcodeIn> = Map::<Option<i32>, OpcodeIn>::new())
    }
    fn class_init() {
        once! {
            Payload203Parser::opcodes203().get().put(&Some(67), &OpcodeIn::HEARTBEAT);
            Payload203Parser::opcodes203().get().put(&Some(16), &OpcodeIn::WALK_TO_ENTITY);
            Payload203Parser::opcodes203().get().put(&Some(187), &OpcodeIn::WALK_TO_POINT);
            Payload203Parser::opcodes203().get().put(&Some(31), &OpcodeIn::CONFIRM_LOGOUT);
            Payload203Parser::opcodes203().get().put(&Some(102), &OpcodeIn::LOGOUT);
            Payload203Parser::opcodes203().get().put(&Some(59), &OpcodeIn::BLINK);
            Payload203Parser::opcodes203().get().put(&Some(29), &OpcodeIn::COMBAT_STYLE_CHANGED);
            Payload203Parser::opcodes203().get().put(&Some(116), &OpcodeIn::QUESTION_DIALOG_ANSWER);
            Payload203Parser::opcodes203().get().put(&Some(235), &OpcodeIn::PLAYER_APPEARANCE_CHANGE);
            Payload203Parser::opcodes203().get().put(&Some(132), &OpcodeIn::SOCIAL_ADD_IGNORE);
            Payload203Parser::opcodes203().get().put(&Some(195), &OpcodeIn::SOCIAL_ADD_FRIEND);
            Payload203Parser::opcodes203().get().put(&Some(218), &OpcodeIn::SOCIAL_SEND_PRIVATE_MESSAGE);
            Payload203Parser::opcodes203().get().put(&Some(167), &OpcodeIn::SOCIAL_REMOVE_FRIEND);
            Payload203Parser::opcodes203().get().put(&Some(241), &OpcodeIn::SOCIAL_REMOVE_IGNORE);
            Payload203Parser::opcodes203().get().put(&Some(176), &OpcodeIn::DUEL_FIRST_ACCEPTED);
            Payload203Parser::opcodes203().get().put(&Some(33), &OpcodeIn::DUEL_OFFER_ITEM);
            Payload203Parser::opcodes203().get().put(&Some(77), &OpcodeIn::DUEL_SECOND_ACCEPTED);
            Payload203Parser::opcodes203().get().put(&Some(14), &OpcodeIn::INTERACT_WITH_BOUNDARY);
            Payload203Parser::opcodes203().get().put(&Some(127), &OpcodeIn::INTERACT_WITH_BOUNDARY2);
            Payload203Parser::opcodes203().get().put(&Some(180), &OpcodeIn::CAST_ON_BOUNDARY);
            Payload203Parser::opcodes203().get().put(&Some(161), &OpcodeIn::USE_WITH_BOUNDARY);
            Payload203Parser::opcodes203().get().put(&Some(153), &OpcodeIn::NPC_TALK_TO);
            Payload203Parser::opcodes203().get().put(&Some(202), &OpcodeIn::NPC_COMMAND);
            Payload203Parser::opcodes203().get().put(&Some(190), &OpcodeIn::NPC_ATTACK);
            Payload203Parser::opcodes203().get().put(&Some(50), &OpcodeIn::CAST_ON_NPC);
            Payload203Parser::opcodes203().get().put(&Some(135), &OpcodeIn::NPC_USE_ITEM);
            Payload203Parser::opcodes203().get().put(&Some(229), &OpcodeIn::PLAYER_CAST_PVP);
            Payload203Parser::opcodes203().get().put(&Some(113), &OpcodeIn::PLAYER_USE_ITEM);
            Payload203Parser::opcodes203().get().put(&Some(171), &OpcodeIn::PLAYER_ATTACK);
            Payload203Parser::opcodes203().get().put(&Some(103), &OpcodeIn::PLAYER_DUEL);
            Payload203Parser::opcodes203().get().put(&Some(142), &OpcodeIn::PLAYER_INIT_TRADE_REQUEST);
            Payload203Parser::opcodes203().get().put(&Some(165), &OpcodeIn::PLAYER_FOLLOW);
            Payload203Parser::opcodes203().get().put(&Some(249), &OpcodeIn::CAST_ON_GROUND_ITEM);
            Payload203Parser::opcodes203().get().put(&Some(53), &OpcodeIn::GROUND_ITEM_USE_ITEM);
            Payload203Parser::opcodes203().get().put(&Some(91), &OpcodeIn::ITEM_USE_ITEM);
            Payload203Parser::opcodes203().get().put(&Some(170), &OpcodeIn::ITEM_UNEQUIP_FROM_INVENTORY);
            Payload203Parser::opcodes203().get().put(&Some(169), &OpcodeIn::ITEM_EQUIP_FROM_INVENTORY);
            Payload203Parser::opcodes203().get().put(&Some(90), &OpcodeIn::ITEM_COMMAND);
            Payload203Parser::opcodes203().get().put(&Some(246), &OpcodeIn::ITEM_DROP);
            Payload203Parser::opcodes203().get().put(&Some(137), &OpcodeIn::CAST_ON_SELF);
            Payload203Parser::opcodes203().get().put(&Some(158), &OpcodeIn::CAST_ON_LAND);
            Payload203Parser::opcodes203().get().put(&Some(136), &OpcodeIn::OBJECT_COMMAND);
            Payload203Parser::opcodes203().get().put(&Some(79), &OpcodeIn::OBJECT_COMMAND2);
            Payload203Parser::opcodes203().get().put(&Some(99), &OpcodeIn::CAST_ON_SCENERY);
            Payload203Parser::opcodes203().get().put(&Some(115), &OpcodeIn::USE_ITEM_ON_SCENERY);
            Payload203Parser::opcodes203().get().put(&Some(166), &OpcodeIn::SHOP_CLOSE);
            Payload203Parser::opcodes203().get().put(&Some(236), &OpcodeIn::SHOP_BUY);
            Payload203Parser::opcodes203().get().put(&Some(221), &OpcodeIn::SHOP_SELL);
            Payload203Parser::opcodes203().get().put(&Some(55), &OpcodeIn::PLAYER_ACCEPTED_INIT_TRADE_REQUEST);
            Payload203Parser::opcodes203().get().put(&Some(230), &OpcodeIn::PLAYER_DECLINED_TRADE);
            Payload203Parser::opcodes203().get().put(&Some(46), &OpcodeIn::PLAYER_ADDED_ITEMS_TO_TRADE_OFFER);
            Payload203Parser::opcodes203().get().put(&Some(104), &OpcodeIn::PLAYER_ACCEPTED_TRADE);
            Payload203Parser::opcodes203().get().put(&Some(60), &OpcodeIn::PRAYER_ACTIVATED);
            Payload203Parser::opcodes203().get().put(&Some(254), &OpcodeIn::PRAYER_DEACTIVATED);
            Payload203Parser::opcodes203().get().put(&Some(111), &OpcodeIn::GAME_SETTINGS_CHANGED);
            Payload203Parser::opcodes203().get().put(&Some(216), &OpcodeIn::CHAT_MESSAGE);
            Payload203Parser::opcodes203().get().put(&Some(38), &OpcodeIn::COMMAND);
            Payload203Parser::opcodes203().get().put(&Some(64), &OpcodeIn::PRIVACY_SETTINGS_CHANGED);
            Payload203Parser::opcodes203().get().put(&Some(206), &OpcodeIn::REPORT_ABUSE);
            Payload203Parser::opcodes203().get().put(&Some(212), &OpcodeIn::BANK_CLOSE);
            Payload203Parser::opcodes203().get().put(&Some(22), &OpcodeIn::BANK_WITHDRAW);
            Payload203Parser::opcodes203().get().put(&Some(23), &OpcodeIn::BANK_DEPOSIT);
            Payload203Parser::opcodes203().get().put(&Some(45), &OpcodeIn::SLEEPWORD_ENTERED);
            Payload203Parser::opcodes203().get().put(&Some(0), &OpcodeIn::LOGIN);
            Payload203Parser::opcodes203().get().put(&Some(1), &OpcodeIn::LOGIN);
            Payload203Parser::opcodes203().get().put(&Some(4), &OpcodeIn::CAST_ON_INVENTORY_ITEM);
            Payload203Parser::opcodes203().get().put(&Some(8), &OpcodeIn::DUEL_FIRST_SETTINGS_CHANGED);
            Payload203Parser::opcodes203().get().put(&Some(197), &OpcodeIn::DUEL_DECLINED);
            Payload203Parser::opcodes203().get().put(&Some(247), &OpcodeIn::GROUND_ITEM_TAKE);
            Payload203Parser::opcodes203().get().put(&Some(163), &OpcodeIn::KNOWN_PLAYERS);
        }
    }
    pub fn new_1(opcodes: &Map<Option<i32>, OpcodeIn>) -> Self {
        let this = Self::create();
        this.init_1(opcodes);
        this
    }
    pub fn init_1(&self, opcodes: &Map<Option<i32>, OpcodeIn>) {
        self.f().opcodes.set(opcodes.clone());
    }
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        self.f().opcodes.set(Payload203Parser::opcodes203().get());
    }
    pub fn to_opcode_enum(&self, packet: &Packet, player: &Player) -> OpcodeIn {
        return self.f().opcodes.get().get(&Some(packet.get_id()));
    }
    pub fn parse(&self, packet: &Packet, player: &Player) -> AbstractStruct {
        let opcode: OpcodeIn = self.to_opcode_enum(packet, player);
        let mut result: AbstractStruct = null();
        let result1: Result<Flow<AbstractStruct>, Throwable> = attempt(|| {
            match opcode.checked() {
                OpcodeIn::COMBAT_STYLE_CHANGED => {
                    let c: IncomingCombatStyleStruct = IncomingCombatStyleStruct::new();
                    c.f().style.set(packet.read_byte() as i32);
                    result = c.up();
                }
                OpcodeIn::PLAYER_APPEARANCE_CHANGE => {
                    let pl: PlayerAppearanceStruct = PlayerAppearanceStruct::new();
                    pl.f().head_restrictions.set(packet.read_byte());
                    pl.f().head_type.set(packet.read_byte());
                    pl.f().body_type.set(packet.read_byte());
                    pl.f().must_equal2.set(packet.read_byte());
                    pl.f().hair_colour.set(packet.read_byte() as i32);
                    pl.f().top_colour.set(packet.read_byte() as i32);
                    pl.f().trouser_colour.set(packet.read_byte() as i32);
                    pl.f().skin_colour.set(packet.read_byte() as i32);
                    result = pl.up();
                }
                OpcodeIn::QUESTION_DIALOG_ANSWER => {
                    let m: IncomingMenuOptionStruct = IncomingMenuOptionStruct::new();
                    m.f().option.set(packet.read_byte() as i32);
                    result = m.up();
                }
                OpcodeIn::CHAT_MESSAGE => {
                    let cs: ChatStruct = ChatStruct::new();
                    cs.f().message.set(StringUtil::decompress_message(&packet.read_bytes(packet.get_readable_bytes())));
                    result = cs.up();
                }
                OpcodeIn::COMMAND => {
                    let co: CommandStruct = CommandStruct::new();
                    co.f().command.set(packet.read_string());
                    result = co.up();
                }
                OpcodeIn::SOCIAL_ADD_FRIEND | OpcodeIn::SOCIAL_REMOVE_FRIEND | OpcodeIn::SOCIAL_ADD_IGNORE | OpcodeIn::SOCIAL_REMOVE_IGNORE | OpcodeIn::SOCIAL_SEND_PRIVATE_MESSAGE => {
                    let fs: FriendStruct = FriendStruct::new();
                    fs.f().player.set(DataConversions::hash_to_username(packet.read_long()));
                    if opcode == OpcodeIn::SOCIAL_SEND_PRIVATE_MESSAGE {
                        fs.f().message.set(StringUtil::decompress_message(&packet.read_bytes(packet.get_readable_bytes())));
                    }
                    result = fs.up();
                }
                OpcodeIn::BANK_CLOSE => {
                    let b: IncomingBankStruct = IncomingBankStruct::new();
                    result = b.up();
                }
                OpcodeIn::BANK_WITHDRAW | OpcodeIn::BANK_DEPOSIT => {
                    let b1: IncomingBankStruct = IncomingBankStruct::new();
                    b1.f().catalog_id.set(packet.read_short() as i32);
                    b1.f().amount.set(packet.read_short() as i32);
                    b1.f().magic_number.set(packet.read_int());
                    result = b1.up();
                }
                OpcodeIn::SHOP_CLOSE => {
                    let s_: IncomingShopStruct = IncomingShopStruct::new();
                    result = s_.up();
                }
                OpcodeIn::SHOP_BUY | OpcodeIn::SHOP_SELL => {
                    let s1: IncomingShopStruct = IncomingShopStruct::new();
                    s1.f().catalog_id.set(packet.read_short() as i32);
                    s1.f().stock_amount.set(packet.read_int());
                    s1.f().amount.set(1);
                    result = s1.up();
                }
                OpcodeIn::ITEM_UNEQUIP_FROM_INVENTORY | OpcodeIn::ITEM_EQUIP_FROM_INVENTORY => {
                    let e: EquipStruct = EquipStruct::new();
                    e.f().slot_index.set(packet.read_short() as i32);
                    result = e.up();
                }
                OpcodeIn::GROUND_ITEM_USE_ITEM => {
                    let iog: ItemOnGroundItemStruct = ItemOnGroundItemStruct::new();
                    iog.f().ground_item_coord.set(Point::new_short_short(packet.read_short(), packet.read_short()));
                    iog.f().ground_item_id.set(packet.read_short() as i32);
                    iog.f().slot_index.set(packet.read_short() as i32);
                    result = iog.up();
                }
                OpcodeIn::ITEM_USE_ITEM => {
                    let ioi: ItemOnItemStruct = ItemOnItemStruct::new();
                    ioi.f().slot_index1.set(packet.read_short() as i32);
                    ioi.f().slot_index2.set(packet.read_short() as i32);
                    result = ioi.up();
                }
                OpcodeIn::USE_WITH_BOUNDARY | OpcodeIn::USE_ITEM_ON_SCENERY => {
                    let ioo: ItemOnObjectStruct = ItemOnObjectStruct::new();
                    ioo.f().coord_object.set(Point::new_short_short(packet.read_short(), packet.read_short()));
                    if opcode == OpcodeIn::USE_WITH_BOUNDARY {
                        ioo.f().direction.set(packet.read_byte() as i32);
                    }
                    ioo.f().slot_id.set(packet.read_short() as i32);
                    result = ioo.up();
                }
                OpcodeIn::NPC_USE_ITEM | OpcodeIn::PLAYER_USE_ITEM => {
                    let it: ItemOnMobStruct = ItemOnMobStruct::new();
                    it.f().server_index.set(packet.read_short() as i32);
                    it.f().slot_index.set(packet.read_short() as i32);
                    result = it.up();
                }
                OpcodeIn::BLINK | OpcodeIn::GROUND_ITEM_TAKE => {
                    let tp: TargetPositionStruct = TargetPositionStruct::new();
                    tp.f().coordinate.set(Point::new_short_short(packet.read_short(), packet.read_short()));
                    if opcode == OpcodeIn::GROUND_ITEM_TAKE {
                        tp.f().item_id.set(packet.read_short() as i32);
                    }
                    result = tp.up();
                }
                OpcodeIn::ITEM_COMMAND | OpcodeIn::ITEM_DROP => {
                    let ic: ItemCommandStruct = ItemCommandStruct::new();
                    ic.f().index.set(packet.read_short() as i32);
                    result = ic.up();
                }
                OpcodeIn::OBJECT_COMMAND | OpcodeIn::OBJECT_COMMAND2 | OpcodeIn::INTERACT_WITH_BOUNDARY | OpcodeIn::INTERACT_WITH_BOUNDARY2 => {
                    let to: TargetObjectStruct = TargetObjectStruct::new();
                    to.f().coord_object.set(Point::new_short_short(packet.read_short(), packet.read_short()));
                    if opcode == OpcodeIn::INTERACT_WITH_BOUNDARY || opcode == OpcodeIn::INTERACT_WITH_BOUNDARY2 {
                        to.f().direction.set(packet.read_byte() as i32);
                    }
                    result = to.up();
                }
                OpcodeIn::NPC_ATTACK | OpcodeIn::NPC_COMMAND | OpcodeIn::NPC_TALK_TO | OpcodeIn::PLAYER_ATTACK | OpcodeIn::PLAYER_FOLLOW => {
                    let t: TargetMobStruct = TargetMobStruct::new();
                    t.f().server_index.set(packet.read_short() as i32);
                    result = t.up();
                }
                OpcodeIn::CAST_ON_SELF | OpcodeIn::PLAYER_CAST_PVP | OpcodeIn::CAST_ON_NPC | OpcodeIn::CAST_ON_INVENTORY_ITEM | OpcodeIn::CAST_ON_BOUNDARY | OpcodeIn::CAST_ON_SCENERY | OpcodeIn::CAST_ON_GROUND_ITEM | OpcodeIn::CAST_ON_LAND => {
                    let sp: SpellStruct = SpellStruct::new();
                    if opcode == OpcodeIn::PLAYER_CAST_PVP || opcode == OpcodeIn::CAST_ON_NPC || opcode == OpcodeIn::CAST_ON_INVENTORY_ITEM {
                        sp.f().target_index.set(packet.read_short() as i32);
                    } else if opcode == OpcodeIn::CAST_ON_BOUNDARY || opcode == OpcodeIn::CAST_ON_SCENERY || opcode == OpcodeIn::CAST_ON_GROUND_ITEM || opcode == OpcodeIn::CAST_ON_LAND {
                        sp.f().target_coord.set(Point::new_short_short(packet.read_short(), packet.read_short()));
                        if opcode == OpcodeIn::CAST_ON_BOUNDARY {
                            sp.f().direction.set(packet.read_byte() as i32);
                        } else if opcode == OpcodeIn::CAST_ON_GROUND_ITEM {
                            sp.f().target_index.set(packet.read_short() as i32);
                        }
                    }
                    sp.f().spell.set(Constants::spell_to_enum(packet.read_short() as i32));
                    result = sp.up();
                }
                OpcodeIn::PLAYER_DUEL | OpcodeIn::DUEL_FIRST_SETTINGS_CHANGED | OpcodeIn::DUEL_FIRST_ACCEPTED | OpcodeIn::DUEL_DECLINED | OpcodeIn::DUEL_OFFER_ITEM | OpcodeIn::DUEL_SECOND_ACCEPTED => {
                    let pd: PlayerDuelStruct = PlayerDuelStruct::new();
                    if opcode == OpcodeIn::PLAYER_DUEL {
                        pd.f().target_player_id.set(packet.read_short() as i32);
                    } else if opcode == OpcodeIn::DUEL_OFFER_ITEM {
                        pd.f().duel_count.set(packet.read_byte() as i32);
                        pd.f().duel_catalog_i_ds.set(Array::<i32>::new(pd.f().duel_count.get()));
                        pd.f().duel_amounts.set(Array::<i32>::new(pd.f().duel_count.get()));
                        pd.f().duel_noted.set(Array::<bool>::new(pd.f().duel_count.get()));
                        {
                            let mut slot: i32 = 0;
                            while slot < pd.f().duel_count.get() {
                                pd.f().duel_catalog_i_ds.get().set(slot, packet.read_short() as i32);
                                pd.f().duel_amounts.get().set(slot, packet.read_int());
                                pd.f().duel_noted.get().set(slot, false);
                                slot += 1;
                            }
                        }
                    } else if opcode == OpcodeIn::DUEL_FIRST_SETTINGS_CHANGED {
                        pd.f().disallow_retreat.set(packet.read_byte() as i32);
                        pd.f().disallow_magic.set(packet.read_byte() as i32);
                        pd.f().disallow_prayer.set(packet.read_byte() as i32);
                        pd.f().disallow_weapons.set(packet.read_byte() as i32);
                    }
                    result = pd.up();
                }
                OpcodeIn::PLAYER_INIT_TRADE_REQUEST | OpcodeIn::PLAYER_ACCEPTED_INIT_TRADE_REQUEST | OpcodeIn::PLAYER_ACCEPTED_TRADE | OpcodeIn::PLAYER_DECLINED_TRADE | OpcodeIn::PLAYER_ADDED_ITEMS_TO_TRADE_OFFER => {
                    let pt: PlayerTradeStruct = PlayerTradeStruct::new();
                    if opcode == OpcodeIn::PLAYER_INIT_TRADE_REQUEST {
                        pt.f().target_player_id.set(packet.read_short() as i32);
                    } else if opcode == OpcodeIn::PLAYER_ADDED_ITEMS_TO_TRADE_OFFER {
                        pt.f().trade_count.set(packet.read_byte() as i32);
                        pt.f().trade_catalog_i_ds.set(Array::<i32>::new(pt.f().trade_count.get()));
                        pt.f().trade_amounts.set(Array::<i32>::new(pt.f().trade_count.get()));
                        pt.f().trade_noted.set(Array::<bool>::new(pt.f().trade_count.get()));
                        {
                            let mut slot: i32 = 0;
                            while slot < pt.f().trade_count.get() {
                                pt.f().trade_catalog_i_ds.get().set(slot, packet.read_short() as i32);
                                pt.f().trade_amounts.get().set(slot, packet.read_int());
                                pt.f().trade_noted.get().set(slot, false);
                                slot += 1;
                            }
                        }
                    }
                    result = pt.up();
                }
                OpcodeIn::PRAYER_ACTIVATED | OpcodeIn::PRAYER_DEACTIVATED => {
                    let p: PrayerStruct = PrayerStruct::new();
                    p.f().prayer_id.set(packet.read_byte() as i32);
                    result = p.up();
                }
                OpcodeIn::GAME_SETTINGS_CHANGED => {
                    let gs: GameSettingStruct = GameSettingStruct::new();
                    let setting: i32 = { let given: i32 = packet.read_byte() as i32; gs.f().index.set(given.clone()); given };
                    let value: i32 = { let given: i32 = packet.read_byte() as i32; gs.f().value.set(given.clone()); given };
                    if setting == 0 {
                        gs.f().camera_mode_auto.set(value);
                    } else if setting == 2 {
                        gs.f().mouse_button_one.set(value);
                    } else if setting == 3 {
                        gs.f().sound_disabled.set(value);
                    }
                    result = gs.up();
                }
                OpcodeIn::PRIVACY_SETTINGS_CHANGED => {
                    let pr: IncomingPrivacySettingsStruct = IncomingPrivacySettingsStruct::new();
                    pr.f().block_chat.set(packet.read_byte() as i32);
                    pr.f().block_private.set(packet.read_byte() as i32);
                    pr.f().block_trade.set(packet.read_byte() as i32);
                    pr.f().block_duel.set(packet.read_byte() as i32);
                    result = pr.up();
                }
                OpcodeIn::CHANGE_PASS | OpcodeIn::CANCEL_RECOVERY_REQUEST | OpcodeIn::CHANGE_RECOVERY_REQUEST | OpcodeIn::CHANGE_DETAILS_REQUEST | OpcodeIn::SET_RECOVERY | OpcodeIn::SET_DETAILS => {
                    let sec: SecuritySettingsStruct = SecuritySettingsStruct::new();
                    if opcode == OpcodeIn::CHANGE_PASS {
                        let mut block_len: i32 = 0;
                        let mut dec_block: Array<i8> = null();
                        let mut session: i32 = -1;
                        let mut received_session: i32 = 0;
                        let mut errored: bool = false;
                        let concat_pass_data: Array<i8> = Array::<i8>::new(42);
                        for i in 0..6 {
                            block_len = packet.read_unsigned_byte();
                            dec_block = Crypto::decrypt_rsa(&packet.read_bytes(block_len), 0, block_len);
                            received_session = ByteBuffer::wrap(&Arrays::copy_of_range(&dec_block, 4, 8)).get_int();
                            if session == -1 && dec_block.len() == 15 {
                                session = received_session;
                            } else if session != received_session || dec_block.len() != 15 {
                                errored = true;
                            }
                            if !errored {
                                System::arraycopy(&dec_block, 8, &concat_pass_data, i * 7, 7);
                            }
                        }
                        let mut old_password: Str = s("");
                        let mut new_password: Str = s("");
                        let result5: Result<Flow<AbstractStruct>, Throwable> = attempt(|| {
                            old_password = Str::new_bytes_string(&Arrays::copy_of_range(&concat_pass_data, 0, 20), &s("UTF8")).trim();
                            new_password = Str::new_bytes_string(&Arrays::copy_of_range(&concat_pass_data, 20, 42), &s("UTF8")).trim();
                            Flow::Next
                        });
                        match result5 {
                            Ok(Flow::Next) => {}
                            Ok(_) => unreachable!(),
                            Err(thrown) => {
                                {
                                    let ex1 = thrown;
                                    errored = true;
                                }
                            }
                        }
                        if !errored {
                            sec.f().passwords.set(arr!([old_password.clone(), new_password.clone()]));
                        }
                    } else if opcode == OpcodeIn::SET_RECOVERY {
                        let mut block_len: i32 = 0;
                        let mut dec_block: Array<i8> = null();
                        let mut session: i32 = -1;
                        let mut received_session: i32 = 0;
                        let mut errored: bool = false;
                        let mut quest_len: i32 = 0;
                        let mut answer_len: i32 = 0;
                        let mut exp_blocks: i32 = 0;
                        let mut answer_data: Array<i8> = null();
                        let questions: Array<Str> = Array::<Str>::new(5);
                        let answers: Array<Str> = Array::<Str>::new(5);
                        for i in 0..5 {
                            quest_len = packet.read_unsigned_byte();
                            questions.set(i, Str::new_bytes(&packet.read_bytes(quest_len)));
                            answer_len = packet.read_unsigned_byte();
                            exp_blocks = f64::ceil((answer_len as f64) / 7.0) as i32;
                            answer_data = Array::<i8>::new(exp_blocks * 7);
                            {
                                let mut j: i32 = 0;
                                while j < exp_blocks {
                                    block_len = packet.read_unsigned_byte();
                                    dec_block = Crypto::decrypt_rsa(&packet.read_bytes(block_len), 0, block_len);
                                    received_session = ByteBuffer::wrap(&Arrays::copy_of_range(&dec_block, 4, 8)).get_int();
                                    if session == -1 && dec_block.len() == 15 {
                                        session = received_session;
                                    } else if session != received_session || dec_block.len() != 15 {
                                        errored = true;
                                    }
                                    if !errored {
                                        System::arraycopy(&dec_block, 8, &answer_data, j * 7, 7);
                                    }
                                    j += 1;
                                }
                            }
                            let result7: Result<Flow<AbstractStruct>, Throwable> = attempt(|| {
                                answers.set(i, Str::new_bytes_string(&answer_data, &s("UTF8")).trim());
                                Flow::Next
                            });
                            match result7 {
                                Ok(Flow::Next) => {}
                                Ok(_) => unreachable!(),
                                Err(thrown) => {
                                    {
                                        let ex = thrown;
                                        errored = true;
                                    }
                                }
                            }
                        }
                        if !errored {
                            sec.f().questions.set(questions.copy());
                            sec.f().answers.set(answers.copy());
                        }
                    } else if opcode == OpcodeIn::SET_DETAILS {
                        let mut errored: bool = false;
                        let mut exp_len: i32 = 0;
                        let details: Array<Str> = Array::<Str>::new(4);
                        for i in 0..4 {
                            exp_len = packet.read_unsigned_byte();
                            details.set(i, Str::new_bytes(&packet.read_bytes(exp_len)));
                            if details.at(i).length() != exp_len {
                                errored = true;
                            }
                        }
                        if !errored {
                            sec.f().details.set(details.copy());
                        }
                    }
                    result = sec.up();
                }
                OpcodeIn::REPORT_ABUSE => {
                    let r: ReportStruct = ReportStruct::new();
                    r.f().target_player_name.set(DataConversions::hash_to_username(packet.read_long()));
                    r.f().reason.set(((packet.read_byte() as i32) | 32) as i8);
                    r.f().suggests_or_mutes.set(packet.read_byte());
                    result = r.up();
                }
                OpcodeIn::SLEEPWORD_ENTERED => {
                    let sl: SleepStruct = SleepStruct::new();
                    sl.f().sleep_delay.set(0);
                    sl.f().sleep_word.set(packet.read_string());
                    result = sl.up();
                }
                OpcodeIn::HEARTBEAT | OpcodeIn::LOGOUT | OpcodeIn::CONFIRM_LOGOUT => {
                    let n: IncomingNoPayloadStruct = IncomingNoPayloadStruct::new();
                    result = n.up();
                }
                OpcodeIn::WALK_TO_POINT | OpcodeIn::WALK_TO_ENTITY => {
                    let w: WalkStruct = WalkStruct::new();
                    w.f().first_step.set(Point::new_short_short(packet.read_short(), packet.read_short()));
                    let num_waypoints: i32 = packet.get_readable_bytes() / 2;
                    for step_count in 0..num_waypoints {
                        w.f().steps.get().add(&Point::new_short_short(packet.read_byte() as i16, packet.read_byte() as i16));
                    }
                    result = w.up();
                }
                OpcodeIn::KNOWN_PLAYERS => {
                    let kp: KnownPlayersStruct = KnownPlayersStruct::new();
                    kp.f().player_count.set(packet.read_short() as i32);
                    kp.f().player_server_index.set(Array::<i32>::new(kp.f().player_count.get()));
                    kp.f().player_server_appearance_id.set(Array::<i32>::new(kp.f().player_count.get()));
                    {
                        let mut i: i32 = 0;
                        while i < kp.f().player_count.get() {
                            kp.f().player_server_index.get().set(i, packet.read_short() as i32);
                            kp.f().player_server_appearance_id.get().set(i, packet.read_short() as i32);
                            i += 1;
                        }
                    }
                    result = kp.up();
                }
                _ => {}
            }
            Flow::Next
        });
        match result1 {
            Ok(Flow::Next) => {}
            Ok(_) => unreachable!(),
            Err(thrown) => {
                {
                    let e = thrown;
                }
            }
        }
        if !result.is_null() {
            result.set_opcode(&opcode.obj());
        }
        return result.clone();
    }
    pub fn is_possibly_valid(opcode: i32, length: i32) -> bool {
        return Payload203Parser::is_possibly_valid_3(&Payload203Parser::opcodes203().get(), opcode, length);
    }
    pub fn is_possibly_valid_3(opcodes: &Map<Option<i32>, OpcodeIn>, opcode: i32, length: i32) -> bool {
        let payload_length: i32 = length - 1;
        let op: OpcodeIn = opcodes.get(&Some(opcode));
        if op.is_null() {
            return false;
        }
        match op.checked() {
            OpcodeIn::HEARTBEAT => {
                return payload_length == 0;
            }
            OpcodeIn::WALK_TO_ENTITY => {
                return payload_length >= 4;
            }
            OpcodeIn::WALK_TO_POINT => {
                return payload_length >= 4;
            }
            OpcodeIn::CONFIRM_LOGOUT => {
                return payload_length == 0;
            }
            OpcodeIn::LOGOUT => {
                return payload_length == 0;
            }
            OpcodeIn::COMBAT_STYLE_CHANGED => {
                return payload_length == 1;
            }
            OpcodeIn::QUESTION_DIALOG_ANSWER => {
                return payload_length == 1;
            }
            OpcodeIn::PLAYER_APPEARANCE_CHANGE => {
                return payload_length == 8;
            }
            OpcodeIn::SOCIAL_ADD_IGNORE => {
                return payload_length >= 8;
            }
            OpcodeIn::SOCIAL_ADD_FRIEND => {
                return payload_length >= 8;
            }
            OpcodeIn::SOCIAL_SEND_PRIVATE_MESSAGE => {
                return payload_length >= 8;
            }
            OpcodeIn::SOCIAL_REMOVE_FRIEND => {
                return payload_length >= 8;
            }
            OpcodeIn::SOCIAL_REMOVE_IGNORE => {
                return payload_length >= 8;
            }
            OpcodeIn::DUEL_FIRST_SETTINGS_CHANGED => {
                return payload_length == 4;
            }
            OpcodeIn::DUEL_FIRST_ACCEPTED => {
                return payload_length == 0;
            }
            OpcodeIn::DUEL_DECLINED => {
                return payload_length == 0;
            }
            OpcodeIn::DUEL_OFFER_ITEM => {
                return payload_length >= 1;
            }
            OpcodeIn::DUEL_SECOND_ACCEPTED => {
                return payload_length == 0;
            }
            OpcodeIn::INTERACT_WITH_BOUNDARY => {
                return payload_length == 5;
            }
            OpcodeIn::INTERACT_WITH_BOUNDARY2 => {
                return payload_length == 5;
            }
            OpcodeIn::CAST_ON_BOUNDARY => {
                return payload_length == 7;
            }
            OpcodeIn::USE_WITH_BOUNDARY => {
                return payload_length == 7;
            }
            OpcodeIn::NPC_TALK_TO => {
                return payload_length == 2;
            }
            OpcodeIn::NPC_COMMAND => {
                return payload_length == 2;
            }
            OpcodeIn::NPC_ATTACK => {
                return payload_length == 2;
            }
            OpcodeIn::CAST_ON_NPC => {
                return payload_length == 4;
            }
            OpcodeIn::NPC_USE_ITEM => {
                return payload_length == 4;
            }
            OpcodeIn::PLAYER_CAST_PVP => {
                return payload_length == 4;
            }
            OpcodeIn::PLAYER_USE_ITEM => {
                return payload_length == 4;
            }
            OpcodeIn::PLAYER_ATTACK => {
                return payload_length == 2;
            }
            OpcodeIn::PLAYER_DUEL => {
                return payload_length == 2;
            }
            OpcodeIn::PLAYER_INIT_TRADE_REQUEST => {
                return payload_length == 2;
            }
            OpcodeIn::PLAYER_FOLLOW => {
                return payload_length == 2;
            }
            OpcodeIn::CAST_ON_GROUND_ITEM => {
                return payload_length == 8;
            }
            OpcodeIn::GROUND_ITEM_USE_ITEM => {
                return payload_length == 8;
            }
            OpcodeIn::GROUND_ITEM_TAKE => {
                return payload_length >= 6;
            }
            OpcodeIn::CAST_ON_INVENTORY_ITEM => {
                return payload_length == 4;
            }
            OpcodeIn::ITEM_USE_ITEM => {
                return payload_length == 4;
            }
            OpcodeIn::ITEM_UNEQUIP_FROM_INVENTORY => {
                return payload_length == 2;
            }
            OpcodeIn::ITEM_EQUIP_FROM_INVENTORY => {
                return payload_length == 2;
            }
            OpcodeIn::ITEM_COMMAND => {
                return payload_length == 2;
            }
            OpcodeIn::ITEM_DROP => {
                return payload_length == 2;
            }
            OpcodeIn::CAST_ON_SELF => {
                return payload_length == 2;
            }
            OpcodeIn::CAST_ON_LAND => {
                return payload_length == 6;
            }
            OpcodeIn::OBJECT_COMMAND => {
                return payload_length == 4;
            }
            OpcodeIn::OBJECT_COMMAND2 => {
                return payload_length == 4;
            }
            OpcodeIn::CAST_ON_SCENERY => {
                return payload_length == 6;
            }
            OpcodeIn::USE_ITEM_ON_SCENERY => {
                return payload_length == 6;
            }
            OpcodeIn::SHOP_CLOSE => {
                return payload_length == 0;
            }
            OpcodeIn::SHOP_BUY => {
                return payload_length == 6;
            }
            OpcodeIn::SHOP_SELL => {
                return payload_length == 6;
            }
            OpcodeIn::PLAYER_ACCEPTED_INIT_TRADE_REQUEST => {
                return payload_length == 0;
            }
            OpcodeIn::PLAYER_DECLINED_TRADE => {
                return payload_length == 0;
            }
            OpcodeIn::PLAYER_ADDED_ITEMS_TO_TRADE_OFFER => {
                return payload_length >= 1;
            }
            OpcodeIn::PLAYER_ACCEPTED_TRADE => {
                return payload_length == 0;
            }
            OpcodeIn::PRAYER_ACTIVATED => {
                return payload_length == 1;
            }
            OpcodeIn::PRAYER_DEACTIVATED => {
                return payload_length == 1;
            }
            OpcodeIn::GAME_SETTINGS_CHANGED => {
                return payload_length == 2;
            }
            OpcodeIn::CHAT_MESSAGE => {
                return payload_length >= 1;
            }
            OpcodeIn::COMMAND => {
                return payload_length >= 1;
            }
            OpcodeIn::PRIVACY_SETTINGS_CHANGED => {
                return payload_length == 4;
            }
            OpcodeIn::REPORT_ABUSE => {
                return payload_length == 10;
            }
            OpcodeIn::BANK_CLOSE => {
                return payload_length == 0;
            }
            OpcodeIn::BANK_WITHDRAW => {
                return payload_length >= 8;
            }
            OpcodeIn::BANK_DEPOSIT => {
                return payload_length >= 8;
            }
            OpcodeIn::SLEEPWORD_ENTERED => {
                return payload_length >= 1;
            }
            OpcodeIn::KNOWN_PLAYERS => {
                return payload_length >= 2;
            }
            _ => {}
        }
        return false;
    }
}
