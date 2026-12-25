// Translated from com.openrsc.server.plugins.authentic.skills.fletching.Fletching by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Fletching(FletchingFields): Obj, "com.openrsc.server.plugins.authentic.skills.fletching.Fletching" [UseInvTrigger] {
    }
    methods {
        USE_INV_TRIGGER_BLOCK_USE_INV: fn(&Obj, &Player, Option<i32>, &Item, &Item) -> bool = |this, player, inv_index, item1, item2| Fletching::of(this).block_use_inv(player, inv_index, item1, item2);
        USE_INV_TRIGGER_ON_USE_INV: for<'b> fn(&'b Obj, &'b Player, Option<i32>, &'b Item, &'b Item) -> Later<'b, ()> = |this, player, inv_index, item1, item2| Fletching::of(this).on_use_inv(player, inv_index, item1, item2);
    }
}

impl Fletching {
    #[allow(non_snake_case)]
    pub fn attachmentIds() -> &'static Field<Array<i32>> {
        static_field!(Array<i32> = arr!([ItemId::ARROW_SHAFTS.id(), ItemId::BRONZE_DART_TIPS.id(), ItemId::IRON_DART_TIPS.id(), ItemId::STEEL_DART_TIPS.id(), ItemId::MITHRIL_DART_TIPS.id(), ItemId::ADAMANTITE_DART_TIPS.id(), ItemId::RUNE_DART_TIPS.id()]))
    }
    #[allow(non_snake_case)]
    pub fn unstrungBows() -> &'static Field<Array<i32>> {
        static_field!(Array<i32> = arr!([ItemId::UNSTRUNG_SHORTBOW.id(), ItemId::UNSTRUNG_LONGBOW.id(), ItemId::UNSTRUNG_OAK_SHORTBOW.id(), ItemId::UNSTRUNG_OAK_LONGBOW.id(), ItemId::UNSTRUNG_WILLOW_SHORTBOW.id(), ItemId::UNSTRUNG_WILLOW_LONGBOW.id(), ItemId::UNSTRUNG_MAPLE_SHORTBOW.id(), ItemId::UNSTRUNG_MAPLE_LONGBOW.id(), ItemId::UNSTRUNG_YEW_SHORTBOW.id(), ItemId::UNSTRUNG_YEW_LONGBOW.id(), ItemId::UNSTRUNG_MAGIC_SHORTBOW.id(), ItemId::UNSTRUNG_MAGIC_LONGBOW.id()]))
    }
    #[allow(non_snake_case)]
    pub fn arrowHeads() -> &'static Field<Array<i32>> {
        static_field!(Array<i32> = arr!([ItemId::BRONZE_ARROW_HEADS.id(), ItemId::IRON_ARROW_HEADS.id(), ItemId::STEEL_ARROW_HEADS.id(), ItemId::MITHRIL_ARROW_HEADS.id(), ItemId::ADAMANTITE_ARROW_HEADS.id(), ItemId::RUNE_ARROW_HEADS.id()]))
    }
    #[allow(non_snake_case)]
    pub fn logIds() -> &'static Field<Array<i32>> {
        static_field!(Array<i32> = arr!([ItemId::LOGS.id(), ItemId::OAK_LOGS.id(), ItemId::WILLOW_LOGS.id(), ItemId::MAPLE_LOGS.id(), ItemId::YEW_LOGS.id(), ItemId::MAGIC_LOGS.id()]))
    }
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_use_inv(&self, player: &Player, inv_index: Option<i32>, item1: &Item, item2: &Item) -> bool {
        let item1_id: i32 = item1.get_catalog_id();
        let item2_id: i32 = item2.get_catalog_id();
        if item1_id == ItemId::FEATHER.id() && DataConversions::in_array(&Fletching::attachmentIds().get(), item2.get_catalog_id()) {
            return true;
        } else if item2_id == ItemId::FEATHER.id() && DataConversions::in_array(&Fletching::attachmentIds().get(), item1.get_catalog_id()) {
            return true;
        } else if item1_id == ItemId::BOW_STRING.id() && DataConversions::in_array(&Fletching::unstrungBows().get(), item2.get_catalog_id()) {
            return true;
        } else if item2_id == ItemId::BOW_STRING.id() && DataConversions::in_array(&Fletching::unstrungBows().get(), item1.get_catalog_id()) {
            return true;
        } else if item1_id == ItemId::HEADLESS_ARROWS.id() && DataConversions::in_array(&Fletching::arrowHeads().get(), item2.get_catalog_id()) {
            return true;
        } else if item2_id == ItemId::HEADLESS_ARROWS.id() && DataConversions::in_array(&Fletching::arrowHeads().get(), item1.get_catalog_id()) {
            return true;
        } else if item1_id == ItemId::KNIFE.id() && DataConversions::in_array(&Fletching::logIds().get(), item2.get_catalog_id()) && !Skill::FLETCHING().get().id().same(&Skill::NONE().get().id()) {
            return true;
        } else if item2_id == ItemId::KNIFE.id() && DataConversions::in_array(&Fletching::logIds().get(), item1.get_catalog_id()) && !Skill::FLETCHING().get().id().same(&Skill::NONE().get().id()) {
            return true;
        } else if item1_id == ItemId::CHISEL.id() && (item2.get_catalog_id() == ItemId::QUEST_OYSTER_PEARLS.id() || item2.get_catalog_id() == ItemId::OYSTER_PEARLS.id()) {
            return true;
        } else if item2_id == ItemId::CHISEL.id() && (item1.get_catalog_id() == ItemId::QUEST_OYSTER_PEARLS.id() || item1.get_catalog_id() == ItemId::OYSTER_PEARLS.id()) {
            return true;
        } else if item1_id == ItemId::OYSTER_PEARL_BOLT_TIPS.id() && item2_id == ItemId::CROSSBOW_BOLTS.id() {
            return true;
        } else if item2_id == ItemId::OYSTER_PEARL_BOLT_TIPS.id() && item1_id == ItemId::CROSSBOW_BOLTS.id() {
            return true;
        }
        return false;
    }
    pub fn on_use_inv<'a>(&'a self, player: &'a Player, inv_index: Option<i32>, item1: &'a Item, item2: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            let item1_id: i32 = item1.get_catalog_id();
            let item2_id: i32 = item2.get_catalog_id();
            if item1_id == ItemId::FEATHER.id() && DataConversions::in_array(&Fletching::attachmentIds().get(), item2.get_catalog_id()) {
                self.attach_feathers(player, item1, item2).await;
            } else if item2_id == ItemId::FEATHER.id() && DataConversions::in_array(&Fletching::attachmentIds().get(), item1.get_catalog_id()) {
                self.attach_feathers(player, item2, item1).await;
            } else if item1_id == ItemId::BOW_STRING.id() && DataConversions::in_array(&Fletching::unstrungBows().get(), item2.get_catalog_id()) {
                self.do_bow_string(player, item1, item2).await;
            } else if item2_id == ItemId::BOW_STRING.id() && DataConversions::in_array(&Fletching::unstrungBows().get(), item1.get_catalog_id()) {
                self.do_bow_string(player, item2, item1).await;
            } else if item1_id == ItemId::HEADLESS_ARROWS.id() && DataConversions::in_array(&Fletching::arrowHeads().get(), item2.get_catalog_id()) {
                self.do_arrow_heads(player, item1, item2).await;
            } else if item2_id == ItemId::HEADLESS_ARROWS.id() && DataConversions::in_array(&Fletching::arrowHeads().get(), item1.get_catalog_id()) {
                self.do_arrow_heads(player, item2, item1).await;
            } else if item1_id == ItemId::KNIFE.id() && DataConversions::in_array(&Fletching::logIds().get(), item2.get_catalog_id()) && !Skill::FLETCHING().get().id().same(&Skill::NONE().get().id()) {
                self.do_log_cut(player, item1, item2).await;
            } else if item2_id == ItemId::KNIFE.id() && DataConversions::in_array(&Fletching::logIds().get(), item1.get_catalog_id()) && !Skill::FLETCHING().get().id().same(&Skill::NONE().get().id()) {
                self.do_log_cut(player, item2, item1).await;
            } else if item1_id == ItemId::CHISEL.id() && (item2.get_catalog_id() == ItemId::QUEST_OYSTER_PEARLS.id() || item2.get_catalog_id() == ItemId::OYSTER_PEARLS.id()) {
                self.do_pearl_cut(player, item1, item2).await;
            } else if item2_id == ItemId::CHISEL.id() && (item1.get_catalog_id() == ItemId::QUEST_OYSTER_PEARLS.id() || item1.get_catalog_id() == ItemId::OYSTER_PEARLS.id()) {
                self.do_pearl_cut(player, item2, item1).await;
            } else if item1_id == ItemId::OYSTER_PEARL_BOLT_TIPS.id() && item2_id == ItemId::CROSSBOW_BOLTS.id() {
                self.do_bolt_make(player, item2, item1).await;
            } else if item2_id == ItemId::OYSTER_PEARL_BOLT_TIPS.id() && item1_id == ItemId::CROSSBOW_BOLTS.id() {
                self.do_bolt_make(player, item1, item2).await;
            }
        })
    }
    pub fn attach_feathers<'a>(&'a self, player: &'a Player, feathers: &'a Item, attachment: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if !Functions::config().f().member_world.get() {
                player.send_member_error_message();
                return;
            }
            let mut result_id: i32 = 0;
            let mut experience: i32 = 4;
            let mut tip_def: ItemDartTipDef = null();
            if attachment.get_catalog_id() == ItemId::ARROW_SHAFTS.id() {
                result_id = ItemId::HEADLESS_ARROWS.id();
            } else if !({ let given: ItemDartTipDef = player.get_world().get_server().get_entity_handler().get_item_dart_tip_def(attachment.get_catalog_id()); tip_def = given.clone(); given }).is_null() {
                result_id = tip_def.get_dart_id();
                experience = tip_def.get_exp();
            } else {
                return;
            }
            let mut repeat: i32 = 1;
            Functions::startbatch(repeat);
            self.batch_feathers(player, feathers, attachment, result_id, experience).await;
        })
    }
    pub fn batch_feathers<'a>(&'a self, player: &'a Player, feathers: &'a Item, attachment: &'a Item, result_id: i32, experience: i32) -> Later<'a, ()> {
        Box::pin(async move {
            let mut feathers = feathers.clone();
            let mut attachment = attachment.clone();
            player.message(&cat!("You attach feathers to some of your ", attachment.get_def(&player.get_world()).get_name()));
            let config: ServerConfiguration = Functions::config();
            let ci: CarriedItems = player.get_carried_items();
            feathers = ci.get_inventory().get(ci.get_inventory().get_last_index_by_id_2(feathers.get_catalog_id(), &Optional::of(&Some(false))));
            attachment = ci.get_inventory().get(ci.get_inventory().get_last_index_by_id_2(attachment.get_catalog_id(), &Optional::of(&Some(false))));
            if feathers.is_null() || attachment.is_null() {
                return;
            }
            let mut loop_amount: i32 = i32::min(10, feathers.get_amount());
            loop_amount = i32::min(loop_amount, attachment.get_amount());
            let authentic_client_updates: bool = true;
            let mut times_looped: i32 = 0;
            {
                let mut i: i32 = 0;
                while i < loop_amount {
                    if self.check_fatigue(player) {
                        return;
                    }
                    ci.remove_item_boolean(&Item::new_int_int(feathers.get_catalog_id(), 1), authentic_client_updates);
                    ci.remove_item_boolean(&Item::new_int_int(attachment.get_catalog_id(), 1), authentic_client_updates);
                    ci.get_inventory().add_2(&Item::new(result_id), authentic_client_updates);
                    if authentic_client_updates {
                        player.inc_exp(Skill::FLETCHING().get().id().unwrap(), experience, true);
                    }
                    times_looped += 1;
                    i += 1;
                }
            }
            if !authentic_client_updates {
                ActionSender::send_inventory(player);
                player.inc_exp(Skill::FLETCHING().get().id().unwrap(), experience * times_looped, true);
            }
            Functions::delay().await;
            Functions::updatebatch();
            if !Functions::ifinterrupted() && !Functions::isbatchcomplete() {
                self.batch_feathers(player, &feathers, &attachment, result_id, experience).await;
            }
        })
    }
    pub fn do_arrow_heads<'a>(&'a self, player: &'a Player, headless_arrows: &'a Item, arrow_heads: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if !Functions::config().f().member_world.get() {
                player.send_member_error_message();
                return;
            }
            let head_def: ItemArrowHeadDef = player.get_world().get_server().get_entity_handler().get_item_arrow_head_def(arrow_heads.get_catalog_id());
            if head_def.is_null() {
                return;
            }
            if player.get_skills().get_level(Skill::FLETCHING().get().id().unwrap()) < head_def.get_req_level() {
                player.message(&cat!("You need a fletching skill of ", head_def.get_req_level(), " or above to do that"));
                return;
            }
            player.message(&cat!("You attach ", arrow_heads.get_def(&player.get_world()).get_name().to_lower_case(), " to some of your arrows"));
            let mut repeat: i32 = 1;
            Functions::startbatch(repeat);
            self.batch_arrowheads(player, headless_arrows, arrow_heads, &head_def).await;
        })
    }
    pub fn batch_arrowheads<'a>(&'a self, player: &'a Player, headless_arrows: &'a Item, arrow_heads: &'a Item, head_def: &'a ItemArrowHeadDef) -> Later<'a, ()> {
        Box::pin(async move {
            let mut headless_arrows = headless_arrows.clone();
            let mut arrow_heads = arrow_heads.clone();
            if !Functions::can_receive(player, &Item::new(head_def.get_arrow_id())) {
                player.message(&s("Your client does not support the desired object"));
                return;
            }
            let ci: CarriedItems = player.get_carried_items();
            headless_arrows = ci.get_inventory().get(ci.get_inventory().get_last_index_by_id_2(headless_arrows.get_catalog_id(), &Optional::of(&Some(false))));
            arrow_heads = ci.get_inventory().get(ci.get_inventory().get_last_index_by_id_2(arrow_heads.get_catalog_id(), &Optional::of(&Some(false))));
            if headless_arrows.is_null() || arrow_heads.is_null() {
                return;
            }
            let mut loop_amount: i32 = i32::min(10, headless_arrows.get_amount());
            loop_amount = i32::min(loop_amount, arrow_heads.get_amount());
            let skill_cape_multiplier: i32 = if SkillCapes::should_activate(player, ItemId::FLETCHING_CAPE) { 2 } else { 1 };
            let authentic_client_updates: bool = true;
            let mut times_looped: i32 = 0;
            {
                let mut i: i32 = 0;
                while i < loop_amount {
                    if player.get_skills().get_level(Skill::FLETCHING().get().id().unwrap()) < head_def.get_req_level() {
                        player.message(&cat!("You need a fletching skill of ", head_def.get_req_level(), " or above to do that"));
                        return;
                    }
                    if self.check_fatigue(player) {
                        return;
                    }
                    ci.remove_item_boolean(&Item::new_int_int(headless_arrows.get_catalog_id(), 1), authentic_client_updates);
                    ci.remove_item_boolean(&Item::new_int_int(arrow_heads.get_catalog_id(), 1), authentic_client_updates);
                    ci.get_inventory().add_2(&Item::new_int_int(head_def.get_arrow_id(), skill_cape_multiplier), authentic_client_updates);
                    if authentic_client_updates {
                        player.inc_exp(Skill::FLETCHING().get().id().unwrap(), head_def.get_exp() * skill_cape_multiplier, true);
                    }
                    times_looped += 1;
                    i += 1;
                }
            }
            if !authentic_client_updates {
                ActionSender::send_inventory(player);
                player.inc_exp(Skill::FLETCHING().get().id().unwrap(), head_def.get_exp() * skill_cape_multiplier * times_looped, true);
            }
            Functions::delay().await;
            Functions::updatebatch();
            if !Functions::ifinterrupted() && !Functions::isbatchcomplete() {
                self.batch_arrowheads(player, &headless_arrows, &arrow_heads, head_def).await;
            }
        })
    }
    pub fn do_bow_string<'a>(&'a self, player: &'a Player, bow_string: &'a Item, bow: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if !Functions::config().f().member_world.get() {
                player.send_member_error_message();
                return;
            }
            let string_def: ItemBowStringDef = player.get_world().get_server().get_entity_handler().get_item_bow_string_def(bow.get_catalog_id());
            if string_def.is_null() {
                return;
            }
            let mut repeat: i32 = 1;
            Functions::startbatch(repeat);
            self.batch_stringing(player, bow, bow_string, &string_def).await;
        })
    }
    pub fn batch_stringing<'a>(&'a self, player: &'a Player, bow: &'a Item, bow_string: &'a Item, string_def: &'a ItemBowStringDef) -> Later<'a, ()> {
        Box::pin(async move {
            let mut bow = bow.clone();
            let mut bow_string = bow_string.clone();
            if !Functions::can_receive(player, &Item::new(string_def.get_bow_id())) {
                player.message(&s("Your client does not support the desired object"));
                return;
            }
            if player.get_skills().get_level(Skill::FLETCHING().get().id().unwrap()) < string_def.get_req_level() {
                player.message(&cat!("You need a fletching skill of ", string_def.get_req_level(), " or above to do that"));
                return;
            }
            if self.check_fatigue(player) {
                return;
            }
            bow = player.get_carried_items().get_inventory().get(player.get_carried_items().get_inventory().get_last_index_by_id_2(bow.get_catalog_id(), &Optional::of(&Some(false))));
            bow_string = player.get_carried_items().get_inventory().get(player.get_carried_items().get_inventory().get_last_index_by_id_2(bow_string.get_catalog_id(), &Optional::of(&Some(false))));
            if bow.is_null() || bow_string.is_null() {
                return;
            }
            player.get_carried_items().remove(&bow_string);
            player.get_carried_items().remove(&bow);
            player.message(&s("You add a string to the bow"));
            player.get_carried_items().get_inventory().add(&Item::new_int_int(string_def.get_bow_id(), 1));
            player.inc_exp(Skill::FLETCHING().get().id().unwrap(), string_def.get_exp(), true);
            Functions::delay().await;
            Functions::updatebatch();
            if !Functions::ifinterrupted() && !Functions::isbatchcomplete() {
                Functions::delay_1(2).await;
                self.batch_stringing(player, &bow, &bow_string, string_def).await;
            }
        })
    }
    pub fn do_log_cut<'a>(&'a self, player: &'a Player, knife: &'a Item, log: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if !Functions::config().f().member_world.get() {
                player.send_member_error_message();
                return;
            }
            let cut_def: ItemLogCutDef = player.get_world().get_server().get_entity_handler().get_item_log_cut_def(log.get_catalog_id());
            if cut_def.is_null() {
                return;
            }
            let log_config: bool = false;
            player.message(&s("What would you like to make?"));
            let options: Array<Str> = if log_config { arr!([s("Make arrow shafts"), s("Make shortbow"), s("Make longbow")]) } else { if log.get_catalog_id() == ItemId::LOGS.id() { arr!([s("Make arrow shafts"), s("Make shortbow"), s("Make longbow")]) } else { arr!([s("Make shortbow"), s("Make longbow")]) } };
            let mut type_: i32 = Functions::multi(player, &options).await;
            if type_ < 0 || type_ > options.len() {
                return;
            }
            if options.len() == 2 && type_ >= 0 {
                type_ += 1;
            }
            let mut req_lvl: i32 = 0;
            let mut exp: i32 = 0;
            let mut amount: i32 = 0;
            req_lvl = { let given: i32 = { let given: i32 = 0; amount = given.clone(); given }; exp = given.clone(); given };
            let mut id: i32 = ItemId::NOTHING.id();
            let mut cut_message: Str = null();
            match type_ {
                0 => {
                    id = ItemId::ARROW_SHAFTS.id();
                    req_lvl = cut_def.get_shaft_lvl();
                    exp = cut_def.get_shaft_exp();
                    cut_message = cat!("You carefully cut the wood into ", self.get_number_of_shafts(player, log.get_catalog_id()), " arrow shafts");
                }
                1 => {
                    id = cut_def.get_shortbow_id();
                    req_lvl = cut_def.get_shortbow_lvl();
                    exp = cut_def.get_shortbow_exp();
                    cut_message = s("You carefully cut the wood into a shortbow");
                }
                2 => {
                    id = cut_def.get_longbow_id();
                    req_lvl = cut_def.get_longbow_lvl();
                    exp = cut_def.get_longbow_exp();
                    cut_message = s("You carefully cut the wood into a longbow");
                }
                _ => {}
            }
            let mut repeat: i32 = 1;
            Functions::startbatch(repeat);
            self.batch_log_cutting(player, log, id, req_lvl, exp, &cut_message).await;
        })
    }
    pub fn batch_log_cutting<'a>(&'a self, player: &'a Player, log: &'a Item, id: i32, req_lvl: i32, exp: i32, cut_message: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            let mut log = log.clone();
            if !Functions::can_receive(player, &Item::new(id)) {
                player.message(&s("Your client does not support the desired object"));
                return;
            }
            if player.get_skills().get_level(Skill::FLETCHING().get().id().unwrap()) < req_lvl {
                player.message(&cat!("You need a fletching skill of ", req_lvl, " or above to do that"));
                return;
            }
            if self.check_fatigue(player) {
                return;
            }
            log = player.get_carried_items().get_inventory().get(player.get_carried_items().get_inventory().get_last_index_by_id_2(log.get_catalog_id(), &Optional::of(&Some(false))));
            if log.is_null() {
                return;
            }
            if player.get_carried_items().remove(&log) > -1 {
                player.message(cut_message);
                Functions::give(player, id, if id == ItemId::ARROW_SHAFTS.id() { self.get_number_of_shafts(player, log.get_catalog_id()) } else { 1 });
                player.inc_exp(Skill::FLETCHING().get().id().unwrap(), exp, true);
            }
            Functions::updatebatch();
            if !Functions::ifinterrupted() && !Functions::isbatchcomplete() {
                Functions::delay_1(2).await;
                self.batch_log_cutting(player, &log, id, req_lvl, exp, cut_message).await;
            }
        })
    }
    pub fn get_number_of_shafts(&self, player: &Player, log_id: i32) -> i32 {
        return 10;
    }
    pub fn do_pearl_cut<'a>(&'a self, player: &'a Player, chisel: &'a Item, pearl: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if !Functions::config().f().member_world.get() {
                player.send_member_error_message();
                return;
            }
            let mut amount: i32 = 0;
            if pearl.get_catalog_id() == ItemId::QUEST_OYSTER_PEARLS.id() {
                amount = 25;
            } else if pearl.get_catalog_id() == ItemId::OYSTER_PEARLS.id() {
                amount = 2;
            } else {
                player.message(&s("Nothing interesting happens"));
                return;
            }
            let amt: i32 = amount;
            let exp: i32 = 25;
            let pearl_id: i32 = pearl.get_catalog_id();
            let mut repeat: i32 = 1;
            Functions::startbatch(repeat);
            self.batch_pearl_cutting(player, pearl, amount).await;
        })
    }
    pub fn batch_pearl_cutting<'a>(&'a self, player: &'a Player, pearl: &'a Item, amount: i32) -> Later<'a, ()> {
        Box::pin(async move {
            let mut pearl = pearl.clone();
            if player.get_skills().get_level(Skill::FLETCHING().get().id().unwrap()) < 34 {
                player.message(&s("You need a fletching skill of 34 to do that"));
                return;
            }
            if self.check_fatigue(player) {
                return;
            }
            pearl = player.get_carried_items().get_inventory().get(player.get_carried_items().get_inventory().get_last_index_by_id_2(pearl.get_catalog_id(), &Optional::of(&Some(false))));
            if pearl.is_null() {
                return;
            }
            player.get_carried_items().remove(&Item::new(pearl.get_catalog_id()));
            player.message(&s("you chisel the pearls into small bolt tips"));
            Functions::give(player, ItemId::OYSTER_PEARL_BOLT_TIPS.id(), amount);
            player.inc_exp(Skill::FLETCHING().get().id().unwrap(), 100, true);
            Functions::delay().await;
            Functions::updatebatch();
            if !Functions::ifinterrupted() && !Functions::isbatchcomplete() {
                Functions::delay().await;
                self.batch_pearl_cutting(player, &pearl, amount).await;
            }
        })
    }
    pub fn do_bolt_make<'a>(&'a self, player: &'a Player, bolts: &'a Item, tips: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if !Functions::config().f().member_world.get() {
                player.send_member_error_message();
                return;
            }
            if tips.get_catalog_id() != ItemId::OYSTER_PEARL_BOLT_TIPS.id() {
                player.message(&s("Nothing interesting happens"));
                return;
            }
            let mut repeat: i32 = 1;
            Functions::startbatch(repeat);
            self.batch_bolts(player, bolts, tips).await;
        })
    }
    pub fn batch_bolts<'a>(&'a self, player: &'a Player, bolts: &'a Item, tips: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            let mut bolts = bolts.clone();
            let mut tips = tips.clone();
            let config: ServerConfiguration = Functions::config();
            let ci: CarriedItems = player.get_carried_items();
            bolts = ci.get_inventory().get(ci.get_inventory().get_last_index_by_id_2(bolts.get_catalog_id(), &Optional::of(&Some(false))));
            tips = ci.get_inventory().get(player.get_carried_items().get_inventory().get_last_index_by_id_2(tips.get_catalog_id(), &Optional::of(&Some(false))));
            if bolts.is_null() || tips.is_null() {
                return;
            }
            let mut loop_count: i32 = i32::min(10, bolts.get_amount());
            loop_count = i32::min(loop_count, tips.get_amount());
            let skill_cape_multiplier: i32 = if SkillCapes::should_activate(player, ItemId::FLETCHING_CAPE) { 2 } else { 1 };
            let mut times_looped: i32 = 0;
            let authentic_client_updates: bool = true;
            {
                let mut i: i32 = 0;
                while i < loop_count {
                    if player.get_skills().get_level(Skill::FLETCHING().get().id().unwrap()) < 34 {
                        player.message(&s("You need a fletching skill of 34 to do that"));
                        return;
                    }
                    if self.check_fatigue(player) {
                        return;
                    }
                    ci.remove_item_boolean(&Item::new_int_int(bolts.get_catalog_id(), 1), authentic_client_updates);
                    ci.remove_item_boolean(&Item::new_int_int(tips.get_catalog_id(), 1), authentic_client_updates);
                    ci.get_inventory().add_2(&Item::new_int_int(ItemId::OYSTER_PEARL_BOLTS.id(), skill_cape_multiplier), authentic_client_updates);
                    if authentic_client_updates {
                        player.inc_exp(Skill::FLETCHING().get().id().unwrap(), 25 * skill_cape_multiplier, true);
                    }
                    times_looped += 1;
                    i += 1;
                }
            }
            if !authentic_client_updates {
                ActionSender::send_inventory(player);
                player.inc_exp(Skill::FLETCHING().get().id().unwrap(), 25 * skill_cape_multiplier * times_looped, true);
            }
            Functions::delay().await;
            Functions::updatebatch();
            if !Functions::ifinterrupted() && !Functions::isbatchcomplete() {
                self.batch_bolts(player, &bolts, &tips).await;
            }
        })
    }
    pub fn check_fatigue(&self, player: &Player) -> bool {
        if player.get_fatigue() >= 150000 {
        }
        return false;
    }
}
