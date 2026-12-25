// Translated from com.openrsc.server.plugins.authentic.npcs.yanille.SidneySmith by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub SidneySmith(SidneySmithFields): Obj, "com.openrsc.server.plugins.authentic.npcs.yanille.SidneySmith" [TalkNpcTrigger, UseNpcTrigger] {
    }
    methods {
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| SidneySmith::of(this).block_talk_npc(player, n);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| SidneySmith::of(this).on_talk_npc(player, n);
        USE_NPC_TRIGGER_BLOCK_USE_NPC: fn(&Obj, &Player, &Npc, &Item) -> bool = |this, player, npc, item| SidneySmith::of(this).block_use_npc(player, npc, item);
        USE_NPC_TRIGGER_ON_USE_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc, &'b Item) -> Later<'b, ()> = |this, player, npc, item| SidneySmith::of(this).on_use_npc(player, npc, item);
    }
}

impl SidneySmith {
    #[allow(non_snake_case)]
    pub fn SIDNEY_SMITH() -> &'static Field<i32> {
        static_field!(i32 = NpcId::SIDNEY_SMITH.id())
    }
    #[allow(non_snake_case)]
    pub fn PRAYER_RESTORE_POT() -> &'static Field<i32> {
        static_field!(i32 = ItemId::FULL_RESTORE_PRAYER_POTION.id())
    }
    #[allow(non_snake_case)]
    pub fn SUPER_ATTACK_POT() -> &'static Field<i32> {
        static_field!(i32 = ItemId::FULL_SUPER_ATTACK_POTION.id())
    }
    #[allow(non_snake_case)]
    pub fn SUPER_STRENGTH_POT() -> &'static Field<i32> {
        static_field!(i32 = ItemId::FULL_SUPER_STRENGTH_POTION.id())
    }
    #[allow(non_snake_case)]
    pub fn SUPER_DEFENSE_POT() -> &'static Field<i32> {
        static_field!(i32 = ItemId::FULL_SUPER_DEFENSE_POTION.id())
    }
    #[allow(non_snake_case)]
    pub fn DRAGON_BONES() -> &'static Field<i32> {
        static_field!(i32 = ItemId::DRAGON_BONES.id())
    }
    #[allow(non_snake_case)]
    pub fn LIMPWURT_ROOT() -> &'static Field<i32> {
        static_field!(i32 = ItemId::LIMPWURT_ROOT.id())
    }
    #[allow(non_snake_case)]
    pub fn PRAYER_CERT() -> &'static Field<i32> {
        static_field!(i32 = ItemId::PRAYER_POTION_CERTIFICATE.id())
    }
    #[allow(non_snake_case)]
    pub fn SUPER_ATTACK_CERT() -> &'static Field<i32> {
        static_field!(i32 = ItemId::SUPER_ATTACK_POTION_CERTIFICATE.id())
    }
    #[allow(non_snake_case)]
    pub fn SUPER_DEFENSE_CERT() -> &'static Field<i32> {
        static_field!(i32 = ItemId::SUPER_DEFENSE_POTION_CERTIFICATE.id())
    }
    #[allow(non_snake_case)]
    pub fn SUPER_STRENGTH_CERT() -> &'static Field<i32> {
        static_field!(i32 = ItemId::SUPER_STRENGTH_POTION_CERTIFICATE.id())
    }
    #[allow(non_snake_case)]
    pub fn DRAGON_BONES_CERT() -> &'static Field<i32> {
        static_field!(i32 = ItemId::DRAGON_BONE_CERTIFICATE.id())
    }
    #[allow(non_snake_case)]
    pub fn LIMPWURT_ROOT_CERT() -> &'static Field<i32> {
        static_field!(i32 = ItemId::LIMPWURT_ROOT_CERTIFICATE.id())
    }
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == SidneySmith::SIDNEY_SMITH().get();
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if n.get_id() == SidneySmith::SIDNEY_SMITH().get() {
                self.sidney_cert(player, n, -1).await;
            }
        })
    }
    pub fn sidney_cert<'a>(&'a self, player: &'a Player, n: &'a Npc, c_id: i32) -> Later<'a, ()> {
        Box::pin(async move {
            if c_id == -1 {
                Functions::npcsay(player, n, &arr!([s("Hello, I'm Sidney Smith, the certification Clerk."), s("How can I help you ?")])).await;
                let options: List<Str> = List::<Str>::new();
                if !player.get_cert_opt_out() {
                    options.add(&s("I'd like to certificate some goods please."));
                }
                options.add(&s("I'd like to change some certificates for goods please."));
                options.add(&s("What is certification ?"));
                options.add(&s("Which goods do you certificate ?"));
                let final_options: Array<Str> = Array::<Str>::new(options.size());
                let mut menu: i32 = Functions::multi_4(player, n, false, &options.to_array_in(&final_options)).await;
                if menu >= 0 && player.get_cert_opt_out() {
                    menu += 1;
                }
                if menu == 0 {
                    Functions::say_3(player, n, &arr!([s("I'd like to certificate some goods please.")])).await;
                    self.sidney_cert(player, n, SidneySmithSidney::GOODS_TO_CERTIFICATE).await;
                } else if menu == 1 {
                    Functions::say_3(player, n, &arr!([s("I'd like to change some certificates for goods please.")])).await;
                    self.sidney_cert(player, n, SidneySmithSidney::CERTIFICATE_TO_GOODS).await;
                } else if menu == 2 {
                    Functions::say_3(player, n, &arr!([s("What is certification?")])).await;
                    self.sidney_cert(player, n, SidneySmithSidney::WHAT_IS_CERTIFICATION).await;
                } else if menu == 3 {
                    Functions::say_3(player, n, &arr!([s("Which goods do you certificate ?")])).await;
                    self.sidney_cert(player, n, SidneySmithSidney::WHICH_GOODS_DO_YOU_CERTIFICATE).await;
                }
            }
            match c_id {
                SidneySmithSidney::WHICH_GOODS_DO_YOU_CERTIFICATE => {
                    Functions::npcsay(player, n, &arr!([s("Well, I can certificate the following items."), s("Prayer Restore Potion,"), s("Super Attack Potion,"), s("Super Defense Potion,"), s("Super Strength Potion,"), s("Dragon Bones,"), s("and Limpwurt Root.")])).await;
                    let options1: List<Str> = List::<Str>::new();
                    options1.add(&s("How many items do you need to make a certificate."));
                    if !player.get_cert_opt_out() {
                        options1.add(&s("I'd like to certificate some goods please."));
                    }
                    options1.add(&s("I'd like to change some certificates for goods please."));
                    options1.add(&s("Ok, thanks."));
                    let final_options: Array<Str> = Array::<Str>::new(options1.size());
                    let mut sub_menu_one: i32 = Functions::multi_3(player, n, &options1.to_array_in(&final_options)).await;
                    if sub_menu_one >= 1 && player.get_cert_opt_out() {
                        sub_menu_one += 1;
                    }
                    if sub_menu_one == 0 {
                        self.sidney_cert(player, n, SidneySmithSidney::HOW_MANY_ITEMS_TO_MAKE_CERTIFICATE).await;
                    } else if sub_menu_one == 1 {
                        self.sidney_cert(player, n, SidneySmithSidney::GOODS_TO_CERTIFICATE).await;
                    } else if sub_menu_one == 2 {
                        self.sidney_cert(player, n, SidneySmithSidney::CERTIFICATE_TO_GOODS).await;
                    }
                }
                SidneySmithSidney::WHAT_IS_CERTIFICATION => {
                    Functions::npcsay(player, n, &arr!([s("It's quite easy really.."), s("You swap some goods for certificates which are easier to store."), s("I specialise in certificating very rare items."), s("The kinds of items only Legendary Runescape citizens will own.")])).await;
                    let options2: List<Str> = List::<Str>::new();
                    if !player.get_cert_opt_out() {
                        options2.add(&s("I'd like to certificate some goods please."));
                    }
                    options2.add(&s("I'd like to change some certificates for goods please."));
                    options2.add(&s("Ok thanks."));
                    let final_options2: Array<Str> = Array::<Str>::new(options2.size());
                    let mut sub_menu_two: i32 = Functions::multi_3(player, n, &options2.to_array_in(&final_options2)).await;
                    if sub_menu_two >= 0 && player.get_cert_opt_out() {
                        sub_menu_two += 1;
                    }
                    if sub_menu_two == 0 {
                        self.sidney_cert(player, n, SidneySmithSidney::GOODS_TO_CERTIFICATE).await;
                    } else if sub_menu_two == 1 {
                        self.sidney_cert(player, n, SidneySmithSidney::CERTIFICATE_TO_GOODS).await;
                    }
                }
                SidneySmithSidney::HOW_MANY_ITEMS_TO_MAKE_CERTIFICATE => {
                    Functions::npcsay(player, n, &arr!([s("Well, you need at the least five items to make a certificate."), s("We'll turn any five items into one certificate."), s("It makes storage and transportation much easier.")])).await;
                    let sub_menu_three: i32 = Functions::multi_3(player, n, &arr!([s("Which goods do you certificate?"), s("Ok, thanks.")])).await;
                    if sub_menu_three == 0 {
                        self.sidney_cert(player, n, SidneySmithSidney::WHICH_GOODS_DO_YOU_CERTIFICATE).await;
                    }
                }
                SidneySmithSidney::CERTIFICATE_TO_GOODS => {
                    if !player.get_carried_items().has_catalog_id_2(SidneySmith::PRAYER_CERT().get(), &Optional::of(&Some(false))) && !player.get_carried_items().has_catalog_id_2(SidneySmith::SUPER_ATTACK_CERT().get(), &Optional::of(&Some(false))) && !player.get_carried_items().has_catalog_id_2(SidneySmith::SUPER_DEFENSE_CERT().get(), &Optional::of(&Some(false))) && !player.get_carried_items().has_catalog_id_2(SidneySmith::SUPER_STRENGTH_CERT().get(), &Optional::of(&Some(false))) && !player.get_carried_items().has_catalog_id_2(SidneySmith::DRAGON_BONES_CERT().get(), &Optional::of(&Some(false))) && !player.get_carried_items().has_catalog_id_2(SidneySmith::LIMPWURT_ROOT_CERT().get(), &Optional::of(&Some(false))) {
                        Functions::npcsay(player, n, &arr!([s("Sorry, but you don't have any certificates that I can change."), s("I can only change the following certificates into goods."), s("Dragon Bone Certificates,"), s("Limpwurt Root Certificates,"), s("Prayer Potion Certificates,"), s("Super Attack Potion Certificates,"), s("Super Defense Potion Certificates,"), s("and Super Strength Potion Certificates.")])).await;
                    } else {
                        Functions::npcsay(player, n, &arr!([s("Ok then, which certificates would you like to change?")])).await;
                        self.cert_menu_one(player, n).await;
                    }
                }
                SidneySmithSidney::GOODS_TO_CERTIFICATE => {
                    if !Functions::ifheld_3(player, SidneySmith::PRAYER_RESTORE_POT().get(), 5) && !Functions::ifheld_3(player, SidneySmith::SUPER_ATTACK_POT().get(), 5) && !Functions::ifheld_3(player, SidneySmith::SUPER_DEFENSE_POT().get(), 5) && !Functions::ifheld_3(player, SidneySmith::SUPER_STRENGTH_POT().get(), 5) && !Functions::ifheld_3(player, SidneySmith::DRAGON_BONES().get(), 5) && !Functions::ifheld_3(player, SidneySmith::LIMPWURT_ROOT().get(), 5) {
                        Functions::npcsay(player, n, &arr!([s("Sorry, but you either don't have enough items for me to certificate."), s("or you don't have the right type of items for me to certificate.")])).await;
                        let sub_menu_four: i32 = Functions::multi_3(player, n, &arr!([s("Which goods do you certificate?"), s("How many items do you need to make a certificate.")])).await;
                        if sub_menu_four == 0 {
                            self.sidney_cert(player, n, SidneySmithSidney::WHICH_GOODS_DO_YOU_CERTIFICATE).await;
                        } else if sub_menu_four == 1 {
                            self.sidney_cert(player, n, SidneySmithSidney::HOW_MANY_ITEMS_TO_MAKE_CERTIFICATE).await;
                        }
                    } else {
                        Functions::npcsay(player, n, &arr!([s("Which goods would you like to certificate?")])).await;
                        self.goods_menu_one(player, n).await;
                    }
                }
                _ => {}
            }
        })
    }
    pub fn goods_menu_one<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            let goods: i32 = Functions::multi(player, &arr!([s("* Prayer Restore Potion * "), s("* Super Attack Potion *"), s("* Super Defense Potion *"), s("* Super Strength Potion *"), s("-*- Menu 2 -*-")])).await;
            if goods == 0 {
                if Functions::ifheld_3(player, SidneySmith::PRAYER_RESTORE_POT().get(), 5) {
                    self.calculate_exchange_menu(player, n, false, &Item::new(SidneySmith::PRAYER_RESTORE_POT().get()), &Item::new(SidneySmith::PRAYER_CERT().get())).await;
                } else {
                    Functions::npcsay(player, n, &arr!([s("You don't have any Prayer potions to certificate."), s("Which goods would you like to certificate?")])).await;
                    self.goods_menu_one(player, n).await;
                }
            } else if goods == 1 {
                if Functions::ifheld_3(player, SidneySmith::SUPER_ATTACK_POT().get(), 5) {
                    self.calculate_exchange_menu(player, n, false, &Item::new(SidneySmith::SUPER_ATTACK_POT().get()), &Item::new(SidneySmith::SUPER_ATTACK_CERT().get())).await;
                } else {
                    Functions::npcsay(player, n, &arr!([s("You don't have enough Super Attack potions to certificate.")])).await;
                    Functions::say_3(player, n, &arr!([s("Ok thanks.")])).await;
                }
            } else if goods == 2 {
                if Functions::ifheld_3(player, SidneySmith::SUPER_DEFENSE_POT().get(), 5) {
                    self.calculate_exchange_menu(player, n, false, &Item::new(SidneySmith::SUPER_DEFENSE_POT().get()), &Item::new(SidneySmith::SUPER_DEFENSE_CERT().get())).await;
                } else {
                    Functions::npcsay(player, n, &arr!([s("You don't have any Super Defense potions to certificate."), s("Which goods would you like to certificate?")])).await;
                    self.goods_menu_one(player, n).await;
                }
            } else if goods == 3 {
                if Functions::ifheld_3(player, SidneySmith::SUPER_STRENGTH_POT().get(), 5) {
                    self.calculate_exchange_menu(player, n, false, &Item::new(SidneySmith::SUPER_STRENGTH_POT().get()), &Item::new(SidneySmith::SUPER_STRENGTH_CERT().get())).await;
                } else {
                    Functions::npcsay(player, n, &arr!([s("You don't have any Super Strength potions to certificate."), s("Which goods would you like to certificate?")])).await;
                    self.goods_menu_one(player, n).await;
                }
            } else if goods == 4 {
                self.goods_menu_two(player, n).await;
            }
        })
    }
    pub fn goods_menu_two<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            let goods: i32 = Functions::multi(player, &arr!([s("* Dragon Bones *"), s("* Limpwurt Root *"), s("-*- Menu 1 -*-")])).await;
            if goods == 0 {
                if Functions::ifheld_3(player, SidneySmith::DRAGON_BONES().get(), 5) {
                    self.calculate_exchange_menu(player, n, false, &Item::new(SidneySmith::DRAGON_BONES().get()), &Item::new(SidneySmith::DRAGON_BONES_CERT().get())).await;
                } else {
                    Functions::npcsay(player, n, &arr!([s("You don't have any Dragon Bones to certificate."), s("Which goods would you like to certificate?")])).await;
                    self.goods_menu_one(player, n).await;
                }
            } else if goods == 1 {
                if Functions::ifheld_3(player, SidneySmith::LIMPWURT_ROOT().get(), 5) {
                    self.calculate_exchange_menu(player, n, false, &Item::new(SidneySmith::LIMPWURT_ROOT().get()), &Item::new(SidneySmith::LIMPWURT_ROOT_CERT().get())).await;
                } else {
                    Functions::npcsay(player, n, &arr!([s("You don't have any Limpwurt Roots to certificate."), s("Which goods would you like to certificate?")])).await;
                    self.goods_menu_one(player, n).await;
                }
            } else if goods == 2 {
                self.goods_menu_one(player, n).await;
            }
        })
    }
    pub fn cert_menu_one<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            let certs: i32 = Functions::multi(player, &arr!([s("* Restore Prayer Potion Certificates * "), s("* Super Attack Potion Certificates *"), s("* Super Defense Potion Certificates *"), s("* Super Strength Potion Certificates *"), s("-*- Menu 2 -*-")])).await;
            if certs == 0 {
                if player.get_carried_items().has_catalog_id_2(SidneySmith::PRAYER_CERT().get(), &Optional::of(&Some(false))) {
                    self.calculate_exchange_menu(player, n, true, &Item::new(SidneySmith::PRAYER_RESTORE_POT().get()), &Item::new(SidneySmith::PRAYER_CERT().get())).await;
                } else {
                    Functions::npcsay(player, n, &arr!([s("Sorry, but you don't have any "), s("Prayer Restore Potion Certificates to change.")])).await;
                }
            } else if certs == 1 {
                if player.get_carried_items().has_catalog_id_2(SidneySmith::SUPER_ATTACK_CERT().get(), &Optional::of(&Some(false))) {
                    self.calculate_exchange_menu(player, n, true, &Item::new(SidneySmith::SUPER_ATTACK_POT().get()), &Item::new(SidneySmith::SUPER_ATTACK_CERT().get())).await;
                } else {
                    Functions::npcsay(player, n, &arr!([s("Sorry, but you don't have any "), s("Super attack Potion Certificates to change.")])).await;
                }
            } else if certs == 2 {
                if player.get_carried_items().has_catalog_id_2(SidneySmith::SUPER_DEFENSE_CERT().get(), &Optional::of(&Some(false))) {
                    self.calculate_exchange_menu(player, n, true, &Item::new(SidneySmith::SUPER_DEFENSE_POT().get()), &Item::new(SidneySmith::SUPER_DEFENSE_CERT().get())).await;
                } else {
                    Functions::npcsay(player, n, &arr!([s("Sorry, but you don't have any "), s("Super Defense Potion Certificates to change.")])).await;
                }
            } else if certs == 3 {
                if player.get_carried_items().has_catalog_id_2(SidneySmith::SUPER_STRENGTH_CERT().get(), &Optional::of(&Some(false))) {
                    self.calculate_exchange_menu(player, n, true, &Item::new(SidneySmith::SUPER_STRENGTH_POT().get()), &Item::new(SidneySmith::SUPER_STRENGTH_CERT().get())).await;
                } else {
                    Functions::npcsay(player, n, &arr!([s("Sorry, but you don't have any "), s("Super Strength Potion Certificates to change.")])).await;
                }
            } else if certs == 4 {
                self.cert_menu_two(player, n).await;
            }
        })
    }
    pub fn cert_menu_two<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            let menu: i32 = Functions::multi(player, &arr!([s("* Dragon Bones Certificates *"), s("* Limpwurt Root Certificates *"), s("-*- Menu 1 -*-")])).await;
            if menu == 0 {
                if player.get_carried_items().has_catalog_id_2(SidneySmith::DRAGON_BONES_CERT().get(), &Optional::of(&Some(false))) {
                    self.calculate_exchange_menu(player, n, true, &Item::new(SidneySmith::DRAGON_BONES().get()), &Item::new(SidneySmith::DRAGON_BONES_CERT().get())).await;
                } else {
                    Functions::npcsay(player, n, &arr!([s("Sorry, but you don't have any "), s("Dragon Bone Certificates to change.")])).await;
                }
            } else if menu == 1 {
                if player.get_carried_items().has_catalog_id_2(SidneySmith::LIMPWURT_ROOT_CERT().get(), &Optional::of(&Some(false))) {
                    self.calculate_exchange_menu(player, n, true, &Item::new(SidneySmith::LIMPWURT_ROOT().get()), &Item::new(SidneySmith::LIMPWURT_ROOT_CERT().get())).await;
                } else {
                    Functions::npcsay(player, n, &arr!([s("Sorry, but you don't have any "), s("Limpwurt Root Certificates to change.")])).await;
                }
            } else if menu == 2 {
                self.cert_menu_one(player, n).await;
            }
        })
    }
    pub fn calculate_exchange_menu<'a>(&'a self, player: &'a Player, n: &'a Npc, use_certificate: bool, i: &'a Item, certificate: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            let count: i32 = player.get_carried_items().get_inventory().count_id(if use_certificate { certificate.get_catalog_id() } else { i.get_catalog_id() });
            let mut main_menu: i32 = -1;
            if use_certificate {
                Functions::npcsay(player, n, &arr!([cat!("How many ", i.get_def(&player.get_world()).get_name(), " certificates do you want to change?")])).await;
                if count == 1 {
                    let first_menu: i32 = Functions::multi(player, &arr!([s("None thanks."), s("One Certificate please")])).await;
                    if first_menu != -1 {
                        if first_menu == 0 {
                            Functions::npcsay(player, n, &arr!([s("Ok, suit yourself.")])).await;
                            return;
                        } else if first_menu == 1 {
                            main_menu = 0;
                        }
                    }
                } else if count == 2 {
                    main_menu = Functions::multi(player, &arr!([s("One Certificate please"), s("Two Certificates Please")])).await;
                } else if count == 3 {
                    main_menu = Functions::multi(player, &arr!([s("One Certificate please"), s("Two Certificates Please"), s("Three Certificates Please.")])).await;
                } else if count == 4 {
                    main_menu = Functions::multi(player, &arr!([s("One Certificate please"), s("Two Certificates Please"), s("Three Certificates Please."), s("Four Certificates Please")])).await;
                } else if count >= 5 {
                    main_menu = Functions::multi(player, &arr!([s("One Certificate please"), s("Two Certificates Please"), s("Three Certificates Please."), s("Four Certificates Please"), s("Five Certificates Please.")])).await;
                }
            } else {
                Functions::npcsay(player, n, &arr!([cat!("How many ", i.get_def(&player.get_world()).get_name(), " would you like to certificate?")])).await;
                if count >= 5 && count < 10 {
                    let first_menu: i32 = Functions::multi(player, &arr!([s("None"), s("Five")])).await;
                    if first_menu != -1 {
                        if first_menu == 0 {
                            player.message(&s("You decide not to change any items."));
                            return;
                        } else if first_menu == 1 {
                            main_menu = 0;
                        }
                    }
                } else if count >= 10 && count < 15 {
                    main_menu = Functions::multi(player, &arr!([s("Five"), s("Ten")])).await;
                } else if count >= 15 && count < 20 {
                    main_menu = Functions::multi(player, &arr!([s("Five"), s("Ten"), s("Fifteen")])).await;
                } else if count >= 20 && count < 25 {
                    main_menu = Functions::multi(player, &arr!([s("Five"), s("Ten"), s("Fifteen"), s("Twenty")])).await;
                } else if count >= 25 {
                    main_menu = Functions::multi(player, &arr!([s("Five"), s("Ten"), s("Fifteen"), s("Twenty"), s("Twenty Five")])).await;
                } else {
                    Functions::npcsay(player, n, &arr!([cat!("Sorry, but you don't have enough ", i.get_def(&player.get_world()).get_name(), "."), s("You need at least five to make a certificate.")])).await;
                    return;
                }
            }
            if main_menu != -1 {
                if use_certificate {
                    Functions::npcsay(player, n, &arr!([cat!("Ok, that's your ", i.get_def(&player.get_world()).get_name(), " certificates done.")])).await;
                    main_menu += 1;
                    let item_amount: i32 = main_menu * 5;
                    if player.get_carried_items().remove(&Item::new_int_int(certificate.get_catalog_id(), main_menu)) > -1 {
                        for x in 0..item_amount {
                            player.get_carried_items().get_inventory().add(&Item::new_int_int(i.get_catalog_id(), 1));
                        }
                    }
                    Functions::say_3(player, n, &arr!([s("Ok thanks.")])).await;
                } else {
                    Functions::npcsay(player, n, &arr!([cat!("Ok, that's your ", i.get_def(&player.get_world()).get_name(), " certificated.")])).await;
                    main_menu += 1;
                    let item_amount: i32 = main_menu * 5;
                    for x in 0..item_amount {
                        player.get_carried_items().remove(&Item::new(i.get_catalog_id()));
                    }
                    player.get_carried_items().get_inventory().add(&Item::new_int_int(certificate.get_catalog_id(), main_menu));
                    Functions::say_3(player, n, &arr!([s("Ok thanks.")])).await;
                }
            }
        })
    }
    pub fn block_use_npc(&self, player: &Player, npc: &Npc, item: &Item) -> bool {
        return npc.get_id() == SidneySmith::SIDNEY_SMITH().get() && Functions::in_array_object_objects(&item.get_catalog_id().obj(), &arr!([SidneySmith::PRAYER_RESTORE_POT().get().obj(), SidneySmith::SUPER_ATTACK_POT().get().obj(), SidneySmith::SUPER_STRENGTH_POT().get().obj(), SidneySmith::SUPER_DEFENSE_POT().get().obj(), SidneySmith::DRAGON_BONES().get().obj(), SidneySmith::LIMPWURT_ROOT().get().obj(), SidneySmith::PRAYER_CERT().get().obj(), SidneySmith::SUPER_ATTACK_CERT().get().obj(), SidneySmith::SUPER_DEFENSE_CERT().get().obj(), SidneySmith::SUPER_STRENGTH_CERT().get().obj(), SidneySmith::DRAGON_BONES_CERT().get().obj(), SidneySmith::LIMPWURT_ROOT_CERT().get().obj()]));
    }
    pub fn on_use_npc<'a>(&'a self, player: &'a Player, npc: &'a Npc, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if Certer::uim_cert_block(player, npc, item) {
                if item.get_noted() {
                    Certer::uim_cert(player, npc, item).await;
                    return;
                } else {
                    Functions::mes(&arr!([s("Would you like to exchange this item for bank or market certificates?")]));
                    Functions::delay_1(3).await;
                    let option: i32 = Functions::multi_4(player, npc, false, &arr!([s("Bank certificates"), s("Market certificates"), s("Nevermind")])).await;
                    if option == -1 || option == 2 {
                        return;
                    } else if option == 0 {
                        Certer::uim_cert(player, npc, item).await;
                        return;
                    }
                }
            } else if Certer::cert_exchange_block(player, npc, item) {
                Functions::mes(&arr!([s("Would you like to exchange this market certification for bank certifications or items?")]));
                Functions::delay_1(3).await;
                let option: i32 = Functions::multi_4(player, npc, false, &arr!([s("Bank certificates"), s("Items"), s("Nevermind")])).await;
                if option == -1 || option == 2 {
                    return;
                } else if option == 0 {
                    Certer::exchange_market_for_bank_certs(player, npc, item).await;
                    return;
                }
            }
            if npc.get_id() == SidneySmith::SIDNEY_SMITH().get() && Functions::in_array_object_objects(&item.get_catalog_id().obj(), &arr!([SidneySmith::PRAYER_RESTORE_POT().get().obj(), SidneySmith::SUPER_ATTACK_POT().get().obj(), SidneySmith::SUPER_STRENGTH_POT().get().obj(), SidneySmith::SUPER_DEFENSE_POT().get().obj(), SidneySmith::DRAGON_BONES().get().obj(), SidneySmith::LIMPWURT_ROOT().get().obj(), SidneySmith::PRAYER_CERT().get().obj(), SidneySmith::SUPER_ATTACK_CERT().get().obj(), SidneySmith::SUPER_DEFENSE_CERT().get().obj(), SidneySmith::SUPER_STRENGTH_CERT().get().obj(), SidneySmith::DRAGON_BONES_CERT().get().obj(), SidneySmith::LIMPWURT_ROOT_CERT().get().obj()])) {
                match ItemId::get_by_id(Some(item.get_catalog_id())).checked() {
                    ItemId::FULL_RESTORE_PRAYER_POTION => {
                        self.calculate_exchange_menu(player, npc, false, item, &Item::new(SidneySmith::PRAYER_CERT().get())).await;
                    }
                    ItemId::FULL_SUPER_ATTACK_POTION => {
                        self.calculate_exchange_menu(player, npc, false, item, &Item::new(SidneySmith::SUPER_ATTACK_CERT().get())).await;
                    }
                    ItemId::FULL_SUPER_STRENGTH_POTION => {
                        self.calculate_exchange_menu(player, npc, false, item, &Item::new(SidneySmith::SUPER_STRENGTH_CERT().get())).await;
                    }
                    ItemId::FULL_SUPER_DEFENSE_POTION => {
                        self.calculate_exchange_menu(player, npc, false, item, &Item::new(SidneySmith::SUPER_DEFENSE_CERT().get())).await;
                    }
                    ItemId::DRAGON_BONES => {
                        self.calculate_exchange_menu(player, npc, false, item, &Item::new(SidneySmith::DRAGON_BONES_CERT().get())).await;
                    }
                    ItemId::LIMPWURT_ROOT => {
                        self.calculate_exchange_menu(player, npc, false, item, &Item::new(SidneySmith::LIMPWURT_ROOT_CERT().get())).await;
                    }
                    ItemId::PRAYER_POTION_CERTIFICATE => {
                        self.calculate_exchange_menu(player, npc, true, &Item::new(SidneySmith::PRAYER_RESTORE_POT().get()), item).await;
                    }
                    ItemId::SUPER_ATTACK_POTION_CERTIFICATE => {
                        self.calculate_exchange_menu(player, npc, true, &Item::new(SidneySmith::SUPER_ATTACK_POT().get()), item).await;
                    }
                    ItemId::SUPER_STRENGTH_POTION_CERTIFICATE => {
                        self.calculate_exchange_menu(player, npc, true, &Item::new(SidneySmith::SUPER_STRENGTH_POT().get()), item).await;
                    }
                    ItemId::SUPER_DEFENSE_POTION_CERTIFICATE => {
                        self.calculate_exchange_menu(player, npc, true, &Item::new(SidneySmith::SUPER_DEFENSE_POT().get()), item).await;
                    }
                    ItemId::DRAGON_BONE_CERTIFICATE => {
                        self.calculate_exchange_menu(player, npc, true, &Item::new(SidneySmith::DRAGON_BONES().get()), item).await;
                    }
                    ItemId::LIMPWURT_ROOT_CERTIFICATE => {
                        self.calculate_exchange_menu(player, npc, true, &Item::new(SidneySmith::LIMPWURT_ROOT().get()), item).await;
                    }
                    _ => {
                        player.message(&s("Nothing interesting happens"));
                    }
                }
            }
        })
    }
}

class! {
    pub SidneySmithSidney(SidneySmithSidneyFields): Obj, "com.openrsc.server.plugins.authentic.npcs.yanille.SidneySmith$Sidney" [] {
        outer: SidneySmith,
    }
    methods {
    }
}

impl SidneySmithSidney {
    pub const CERTIFICATE_TO_GOODS: i32 = 0;
    pub const GOODS_TO_CERTIFICATE: i32 = 1;
    pub const WHAT_IS_CERTIFICATION: i32 = 2;
    pub const WHICH_GOODS_DO_YOU_CERTIFICATE: i32 = 3;
    pub const HOW_MANY_ITEMS_TO_MAKE_CERTIFICATE: i32 = 4;
    pub fn new(outer: &SidneySmith) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.init();
        this
    }
    pub fn init(&self) {
    }
}
