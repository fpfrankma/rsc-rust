// Translated from com.openrsc.server.plugins.authentic.npcs.Certer by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Certer(CerterFields): Obj, "com.openrsc.server.plugins.authentic.npcs.Certer" [TalkNpcTrigger, UseNpcTrigger] {
        certers: Array<i32>,
    }
    methods {
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, npc| Certer::of(this).on_talk_npc(player, npc);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, npc| Certer::of(this).block_talk_npc(player, npc);
        USE_NPC_TRIGGER_ON_USE_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc, &'b Item) -> Later<'b, ()> = |this, player, npc, item| Certer::of(this).on_use_npc(player, npc, item);
        USE_NPC_TRIGGER_BLOCK_USE_NPC: fn(&Obj, &Player, &Npc, &Item) -> bool = |this, player, npc, item| Certer::of(this).block_use_npc(player, npc, item);
    }
}

impl Certer {
    #[allow(non_snake_case)]
    pub fn certToItemIds() -> &'static Field<Map<Option<i32>, Option<i32>>> {
        static_field!(Map<Option<i32>, Option<i32>> = {
    let it = Map::<Option<i32>, Option<i32>>::new();
    it.put(&Some(ItemId::SWORDFISH_CERTIFICATE.id()), &Some(ItemId::SWORDFISH.id()));
    it.put(&Some(ItemId::RAW_SWORDFISH_CERTIFICATE.id()), &Some(ItemId::RAW_SWORDFISH.id()));
    it.put(&Some(ItemId::LOBSTER_CERTIFICATE.id()), &Some(ItemId::LOBSTER.id()));
    it.put(&Some(ItemId::RAW_LOBSTER_CERTIFICATE.id()), &Some(ItemId::RAW_LOBSTER.id()));
    it.put(&Some(ItemId::BASS_CERTIFICATE.id()), &Some(ItemId::BASS.id()));
    it.put(&Some(ItemId::RAW_BASS_CERTIFICATE.id()), &Some(ItemId::RAW_BASS.id()));
    it.put(&Some(ItemId::SHARK_CERTIFICATE.id()), &Some(ItemId::SHARK.id()));
    it.put(&Some(ItemId::RAW_SHARK_CERTIFICATE.id()), &Some(ItemId::RAW_SHARK.id()));
    it.put(&Some(ItemId::IRON_ORE_CERTIFICATE.id()), &Some(ItemId::IRON_ORE.id()));
    it.put(&Some(ItemId::COAL_CERTIFICATE.id()), &Some(ItemId::COAL.id()));
    it.put(&Some(ItemId::SILVER_CERTIFICATE.id()), &Some(ItemId::SILVER.id()));
    it.put(&Some(ItemId::GOLD_CERTIFICATE.id()), &Some(ItemId::GOLD.id()));
    it.put(&Some(ItemId::MITHRIL_ORE_CERTIFICATE.id()), &Some(ItemId::MITHRIL_ORE.id()));
    it.put(&Some(ItemId::IRON_BAR_CERTIFICATE.id()), &Some(ItemId::IRON_BAR.id()));
    it.put(&Some(ItemId::SILVER_BAR_CERTIFICATE.id()), &Some(ItemId::SILVER_BAR.id()));
    it.put(&Some(ItemId::STEEL_BAR_CERTIFICATE.id()), &Some(ItemId::STEEL_BAR.id()));
    it.put(&Some(ItemId::GOLD_BAR_CERTIFICATE.id()), &Some(ItemId::GOLD_BAR.id()));
    it.put(&Some(ItemId::MITHRIL_BAR_CERTIFICATE.id()), &Some(ItemId::MITHRIL_BAR.id()));
    it.put(&Some(ItemId::WILLOW_LOGS_CERTIFICATE.id()), &Some(ItemId::WILLOW_LOGS.id()));
    it.put(&Some(ItemId::MAPLE_LOGS_CERTIFICATE.id()), &Some(ItemId::MAPLE_LOGS.id()));
    it.put(&Some(ItemId::YEW_LOGS_CERTIFICATE.id()), &Some(ItemId::YEW_LOGS.id()));
    it.put(&Some(ItemId::SUPER_ATTACK_POTION_CERTIFICATE.id()), &Some(ItemId::FULL_SUPER_ATTACK_POTION.id()));
    it.put(&Some(ItemId::SUPER_DEFENSE_POTION_CERTIFICATE.id()), &Some(ItemId::FULL_SUPER_DEFENSE_POTION.id()));
    it.put(&Some(ItemId::SUPER_STRENGTH_POTION_CERTIFICATE.id()), &Some(ItemId::FULL_SUPER_STRENGTH_POTION.id()));
    it.put(&Some(ItemId::PRAYER_POTION_CERTIFICATE.id()), &Some(ItemId::FULL_RESTORE_PRAYER_POTION.id()));
    it.put(&Some(ItemId::DRAGON_BONE_CERTIFICATE.id()), &Some(ItemId::DRAGON_BONES.id()));
    it.put(&Some(ItemId::LIMPWURT_ROOT_CERTIFICATE.id()), &Some(ItemId::LIMPWURT_ROOT.id()));
    it.put(&Some(ItemId::RUNE_STONE_CERTIFICATE.id()), &Some(ItemId::RUNE_STONE.id()));
    it.put(&Some(ItemId::STAT_RESTORATION_POTION_CERTIFICATE.id()), &Some(ItemId::FULL_STAT_RESTORATION_POTION.id()));
    it.put(&Some(ItemId::GIANT_CARP_CERTIFICATE.id()), &Some(ItemId::GIANT_CARP.id()));
    it.put(&Some(ItemId::LAVA_EEL_CERTIFICATE.id()), &Some(ItemId::LAVA_EEL.id()));
    it.put(&Some(ItemId::POISON_ANTIDOTE_CERTIFICATE.id()), &Some(ItemId::FULL_POISON_ANTIDOTE.id()));
    it.put(&Some(ItemId::MANTA_RAY_CERTIFICATE.id()), &Some(ItemId::MANTA_RAY.id()));
    it.put(&Some(ItemId::SEA_TURTLE_CERTIFICATE.id()), &Some(ItemId::SEA_TURTLE.id()));
    it.put(&Some(ItemId::CURE_POISON_POTION_CERTIFICATE.id()), &Some(ItemId::FULL_CURE_POISON_POTION.id()));
    it
})
    }
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        self.f().certers.set(arr!([NpcId::GILES.id(), NpcId::MILES.id(), NpcId::NILES.id(), NpcId::JINNO.id(), NpcId::WATTO.id(), NpcId::OWEN.id(), NpcId::CHUCK.id(), NpcId::ORVEN.id(), NpcId::PADIK.id(), NpcId::SETH.id()]));
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, npc: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if npc.get_id() == NpcId::FORESTER.id() {
                return;
            }
            let certer_def: CerterDef = player.get_world().get_server().get_entity_handler().get_certer_def(npc.get_id());
            if certer_def.is_null() {
                return;
            }
            self.begin_cert_exchange(&certer_def, player, npc).await;
        })
    }
    pub fn begin_cert_exchange<'a>(&'a self, certer_def: &'a CerterDef, player: &'a Player, npc: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::npcsay(player, npc, &arr!([cat!("Welcome to my ", certer_def.get_type(), " exchange stall")])).await;
            let ending: Str = if npc.get_id() == NpcId::MILES.id() || npc.get_id() == NpcId::CHUCK.id() || npc.get_id() == NpcId::WATTO.id() { s("s") } else { s("") };
            let mut first_type: i32 = self.first_menu(certer_def, &ending, player, npc).await;
            if first_type == 0 {
                Functions::say_3(player, npc, &arr!([s("I have some certificates to trade in")])).await;
            } else if first_type == 1 && !player.get_cert_opt_out() {
                Functions::say_3(player, npc, &arr!([cat!("I have some ", certer_def.get_type(), ending, " to trade in")])).await;
            } else if first_type == 1 && player.get_cert_opt_out() {
                first_type += 1;
            }
            let mut second_type: i32 = -1;
            if first_type != 2 {
                second_type = self.second_menu(certer_def, &ending, player, npc, first_type).await;
            }
            match first_type {
                0 => {
                    if second_type != -1 {
                        self.decert_menu(certer_def, &ending, player, npc, second_type).await;
                    }
                }
                1 => {
                    if second_type != -1 {
                        self.cert_menu(certer_def, &ending, player, npc, second_type).await;
                    }
                }
                2 => {
                    self.inf_menu(certer_def, &ending, player, npc).await;
                }
                _ => {}
            }
        })
    }
    pub fn first_menu<'a>(&'a self, certer_def: &'a CerterDef, ending: &'a Str, player: &'a Player, npc: &'a Npc) -> Later<'a, i32> {
        Box::pin(async move {
            let options: List<Str> = List::<Str>::new();
            options.add(&s("I have some certificates to trade in"));
            if !player.get_cert_opt_out() {
                options.add(&cat!("I have some ", certer_def.get_type(), ending, " to trade in"));
            }
            options.add(&cat!("What is a ", certer_def.get_type(), " exchange stall?"));
            let final_options: Array<Str> = Array::<Str>::new(options.size());
            return Functions::multi_4(player, npc, false, &options.to_array_in(&final_options)).await;
        })
    }
    pub fn second_menu<'a>(&'a self, certer_def: &'a CerterDef, ending: &'a Str, player: &'a Player, n: &'a Npc, option: i32) -> Later<'a, i32> {
        Box::pin(async move {
            if option == -1 {
                return -1;
            }
            let names: Array<Str> = certer_def.get_cert_names();
            let opts: Array<Str> = if option == 0 { certer_def.get_from_cert_opts() } else { if option == 1 { certer_def.get_to_cert_opts() } else { Array::<Str>::new(0) } };
            let shift: i32 = if certer_def.get_type().equals_ignore_case(&s("fish")) && option == 1 { 2 } else { 0 };
            Arrays::rotate(&names, shift);
            Arrays::rotate(&opts, shift);
            match option {
                0 => {
                    player.message(&s("what sort of certificate do you wish to trade in?"));
                    return Functions::multi_4(player, n, false, &opts).await;
                }
                1 => {
                    player.message(&cat!("what sort of ", certer_def.get_type(), ending, " do you wish to trade in?"));
                    return Functions::multi_4(player, n, false, &opts).await;
                }
                _ => {
                    return -1;
                }
            }
            unreachable!()
        })
    }
    pub fn decert_menu<'a>(&'a self, certer_def: &'a CerterDef, ending: &'a Str, player: &'a Player, npc: &'a Npc, index: i32) -> Later<'a, ()> {
        Box::pin(async move {
            let names: Array<Str> = certer_def.get_cert_names();
            player.message(&s("How many certificates do you wish to trade in?"));
            let mut cert_amount: i32 = 0;
            cert_amount = Functions::multi_4(player, npc, false, &arr!([s("One"), s("two"), s("Three"), s("four"), s("five")])).await;
            if cert_amount < 0 {
                return;
            }
            let cert_id: i32 = certer_def.get_cert_id(index);
            if cert_id < 0 {
                return;
            }
            let item_id: i32 = certer_def.get_item_id(index);
            if cert_amount == 5 {
                cert_amount = player.get_carried_items().get_inventory().count_id_2(cert_id, &Optional::of(&Some(false)));
                if cert_amount <= 0 {
                    player.message(&cat!("You don't have any ", names.at(index), " certificates to exchange"));
                    return;
                }
                let bank_item: Item = Item::new_int_int(item_id, cert_amount * 5);
                if player.get_bank().can_hold(&bank_item) {
                    if player.get_carried_items().remove(&Item::new_int_int(cert_id, cert_amount)) > -1 {
                        if player.get_bank().add_2(&bank_item, false) {
                            player.player_server_message(MessageType::QUEST, &cat!("You exchange the certificates, ", bank_item.get_amount(), " ", bank_item.get_def(&player.get_world()).get_name(), " is added to your bank"));
                        } else {
                            player.player_server_message(MessageType::QUEST, &s("There was a problem exchanging certificates. Your certificates are returned."));
                            player.get_carried_items().get_inventory().add(&Item::new_int_int(cert_id, cert_amount));
                        }
                    }
                } else {
                    player.player_server_message(MessageType::QUEST, &s("Your bank seems to be too full to exchange certificates into it at this time."));
                }
            } else {
                cert_amount += 1;
                let item_amount: i32 = cert_amount * 5;
                if player.get_carried_items().get_inventory().count_id_2(cert_id, &Optional::of(&Some(false))) < cert_amount {
                    player.message(&s("You don't have that many certificates"));
                    return;
                }
                if player.get_carried_items().remove(&Item::new_int_int(cert_id, cert_amount)) > -1 {
                    player.message(&cat!("You exchange your certificates for ", certer_def.get_type(), ending));
                    for x in 0..item_amount {
                        player.get_carried_items().get_inventory().add(&Item::new_int_int(item_id, 1));
                    }
                }
            }
        })
    }
    pub fn cert_menu<'a>(&'a self, certer_def: &'a CerterDef, ending: &'a Str, player: &'a Player, npc: &'a Npc, index: i32) -> Later<'a, ()> {
        Box::pin(async move {
            let names: Array<Str> = certer_def.get_cert_names();
            player.message(&cat!("How many ", certer_def.get_type(), ending, " do you wish to trade in?"));
            let mut cert_amount: i32 = 0;
            cert_amount = Functions::multi_4(player, npc, false, &arr!([s("five"), s("ten"), s("Fifteen"), s("Twenty"), s("Twentyfive")])).await;
            if cert_amount < 0 {
                return;
            }
            let shift: i32 = if certer_def.get_type().equals_ignore_case(&s("fish")) { 2 } else { 0 };
            let use_index: i32 = (index + shift) % names.len();
            let cert_id: i32 = certer_def.get_cert_id(use_index);
            if cert_id < 0 {
                return;
            }
            let item_id: i32 = certer_def.get_item_id(use_index);
            if cert_amount == 5 {
                cert_amount = player.get_bank().count_id(item_id) / 5;
                let item_amount: i32 = cert_amount * 5;
                if item_amount <= 0 {
                    player.message(&cat!("You don't have any ", names.at(use_index), " to certificate"));
                    return;
                }
                if player.get_bank().remove(&Item::new_int_int(item_id, item_amount), false) {
                    player.message(&cat!("You exchange the ", certer_def.get_type(), ", ", item_amount, " ", player.get_world().get_server().get_entity_handler().get_item_def(item_id).get_name(), " is taken from your bank"));
                    player.get_carried_items().get_inventory().add(&Item::new_int_int(cert_id, cert_amount));
                }
            } else {
                cert_amount += 1;
                let item_amount: i32 = cert_amount * 5;
                if player.get_carried_items().get_inventory().count_id_2(item_id, &Optional::of(&Some(false))) < item_amount {
                    player.message(&cat!("You don't have that ", if ending.equals(&s("")) { s("much") } else { s("many") }, " ", certer_def.get_type(), ending));
                    return;
                }
                player.message(&cat!("You exchange your ", certer_def.get_type(), ending, " for certificates"));
                for x in 0..item_amount {
                    if player.get_carried_items().remove(&Item::new(item_id)) == -1 {
                        return;
                    }
                }
                player.get_carried_items().get_inventory().add(&Item::new_int_int(cert_id, cert_amount));
            }
        })
    }
    pub fn inf_menu<'a>(&'a self, certer_def: &'a CerterDef, ending: &'a Str, player: &'a Player, npc: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            let mut item: Str = null();
            match certer_def.get_type().str() {
                "ore" => {
                    item = s("ores");
                }
                "bar" => {
                    item = s("bars");
                }
                "fish" => {
                    item = s("fish");
                }
                "log" => {
                    item = s("logs");
                }
                _ => {
                    item = certer_def.get_type();
                }
            }
            Functions::say_3(player, npc, &arr!([cat!("What is a ", certer_def.get_type(), " exchange store?")])).await;
            Functions::npcsay(player, npc, &arr!([cat!("You may exchange your ", item, " here"), s("For certificates which are light and easy to carry"), cat!("You can carry many of these certificates at once unlike ", item), cat!("5 ", item, " will give you one certificate"), cat!("You may also redeem these certificates here for ", item, " again"), s("The advantage of doing this is"), cat!("You can trade large amounts of ", item, " with other players quickly and safely")])).await;
        })
    }
    pub fn block_talk_npc(&self, player: &Player, npc: &Npc) -> bool {
        return DataConversions::in_array(&self.f().certers.get(), npc.get_id());
    }
    pub fn on_use_npc<'a>(&'a self, player: &'a Player, npc: &'a Npc, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if Certer::certToItemIds().get().contains_key(&Some(item.get_catalog_id())) {
                Certer::exchange_market_for_bank_certs(player, npc, item).await;
            } else {
                Certer::uim_cert(player, npc, item).await;
            }
        })
    }
    pub fn block_use_npc(&self, player: &Player, npc: &Npc, item: &Item) -> bool {
        return npc.get_id() != NpcId::SIDNEY_SMITH.id() && (Certer::uim_cert_block(player, npc, item) || Certer::cert_exchange_block(player, npc, item));
    }
    pub fn uim_cert<'a>(player: &'a Player, npc: &'a Npc, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            let is_noted: bool = item.get_noted();
            let npc_name: Str = player.get_world().get_server().get_entity_handler().get_npc_def(npc.get_id()).get_name();
            let item_name: Str = player.get_world().get_server().get_entity_handler().get_item_def(item.get_catalog_id()).get_name();
            let total_held: i32 = player.get_carried_items().get_inventory().count_id_2(item.get_catalog_id(), &Optional::of(&Some(is_noted)));
            let mut to_exchange: i32 = 0;
            if is_noted && total_held > 1 {
                Functions::npcsay(player, npc, &arr!([cat!("How many ", item_name, " certificates would you like to exchange?")])).await;
                let option: i32 = Functions::multi_3(player, npc, &arr!([s("One"), s("Two"), s("Five"), s("Ten"), s("Twenty-five")])).await;
                match option {
                    -1 => {
                        return;
                    }
                    0 => {
                        to_exchange = 1;
                    }
                    1 => {
                        to_exchange = 2;
                    }
                    2 => {
                        to_exchange = 5;
                    }
                    3 => {
                        to_exchange = 10;
                    }
                    4 => {
                        to_exchange = 25;
                    }
                    _ => {}
                }
                to_exchange = i32::min(to_exchange, total_held);
            } else {
                to_exchange = total_held;
            }
            Functions::mes(&arr!([cat!("You hand ", npc_name, " your ", item_name, if is_noted { s(" certificate") } else { s("") }, if to_exchange > 1 { s("s") } else { s("") })]));
            Functions::delay_1(3).await;
            if is_noted {
                if player.get_carried_items().remove(&Item::new_3(item.get_catalog_id(), to_exchange, true)) == -1 {
                    return;
                }
                {
                    let mut i: i32 = 0;
                    while i < to_exchange {
                        player.get_carried_items().get_inventory().add(&Item::new(item.get_catalog_id()));
                        i += 1;
                    }
                }
            } else {
                {
                    let mut i: i32 = 0;
                    while i < to_exchange {
                        if player.get_carried_items().remove(&Item::new_3(item.get_catalog_id(), 1, false)) == -1 {
                            return;
                        }
                        i += 1;
                    }
                }
                player.get_carried_items().get_inventory().add(&Item::new_3(item.get_catalog_id(), to_exchange, true));
            }
            Functions::mes(&arr!([cat!(npc_name, " hands you back ", if to_exchange > 1 { s("some ") } else { s("a ") }, item_name, if is_noted { s("") } else { s(" certificate") }, if to_exchange > 1 { s("s") } else { s("") })]));
            Functions::delay_1(3).await;
        })
    }
    pub fn exchange_market_for_bank_certs<'a>(player: &'a Player, npc: &'a Npc, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            let npc_name: Str = npc.get_def().get_name();
            let cert_item_name: Str = item.get_def(&player.get_world()).get_name();
            let amount_held: i32 = player.get_carried_items().get_inventory().count_id(item.get_catalog_id());
            let amount_to_get: i32 = amount_held * 5;
            let item_to_get_id: i32 = Certer::certToItemIds().get().get(&Some(item.get_catalog_id())).unwrap();
            let item_to_get: Item = Item::new_3(item_to_get_id, amount_to_get, true);
            let new_item_name: Str = item_to_get.get_def(&player.get_world()).get_name();
            Functions::say_3(player, npc, &arr!([s("Will you please exchange these near-useless market certificates?"), s("I'd like some much more useful bank certificates")])).await;
            Functions::npcsay(player, npc, &arr!([cat!("Of course ", if player.is_male() { s("sir") } else { s("miss") })])).await;
            Functions::mes_2(npc, &arr!([cat!("You hand ", npc_name, " your ", cert_item_name)]));
            Functions::delay_1(3).await;
            Functions::mes_2(npc, &arr!([Str::format(&s("%s hands you %d %s bank certificates"), &arr!([npc_name.obj(), amount_to_get.obj(), new_item_name.obj()]))]));
            Functions::delay_1(3).await;
            if player.get_carried_items().remove(&Item::new_int_int(item.get_catalog_id(), amount_held)) != -1 {
                player.get_carried_items().get_inventory().add(&item_to_get);
                Functions::npcsay(player, npc, &arr!([s("There you go")])).await;
                Functions::say_3(player, npc, &arr!([s("Thankyou very much")])).await;
            }
        })
    }
    pub fn cert_exchange_block(player: &Player, npc: &Npc, item: &Item) -> bool {
        return false;
    }
    pub fn uim_cert_block(player: &Player, npc: &Npc, item: &Item) -> bool {
        if player.get_iron_man() != IronmanMode::Ultimate.id() {
            return false;
        }
        return false;
    }
}
