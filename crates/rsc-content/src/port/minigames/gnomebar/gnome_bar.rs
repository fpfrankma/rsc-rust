// Translated from com.openrsc.server.plugins.authentic.minigames.gnomebar.GnomeBar by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub GnomeBar(GnomeBarFields): Obj, "com.openrsc.server.plugins.authentic.minigames.gnomebar.GnomeBar" [MiniGameInterface, TalkNpcTrigger, OpInvTrigger, DropObjTrigger] {
    }
    methods {
        MINI_GAME_INTERFACE_GET_MINI_GAME_ID: fn(&Obj) -> i32 = |this| GnomeBar::of(this).get_mini_game_id();
        MINI_GAME_INTERFACE_GET_MINI_GAME_NAME: fn(&Obj) -> Str = |this| GnomeBar::of(this).get_mini_game_name();
        MINI_GAME_INTERFACE_IS_MEMBERS: fn(&Obj) -> bool = |this| GnomeBar::of(this).is_members();
        MINI_GAME_INTERFACE_HANDLE_REWARD: fn(&Obj, &Player) = |this, player| GnomeBar::of(this).handle_reward(player);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| GnomeBar::of(this).block_talk_npc(player, n);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, npc| GnomeBar::of(this).on_talk_npc(player, npc);
        OP_INV_TRIGGER_BLOCK_OP_INV: fn(&Obj, &Player, Option<i32>, &Item, &Str) -> bool = |this, player, inv_index, item, command| GnomeBar::of(this).block_op_inv(player, inv_index, item, command);
        OP_INV_TRIGGER_ON_OP_INV: for<'b> fn(&'b Obj, &'b Player, Option<i32>, &'b Item, &'b Str) -> Later<'b, ()> = |this, player, inv_index, item, command| GnomeBar::of(this).on_op_inv(player, inv_index, item, command);
        DROP_OBJ_TRIGGER_ON_DROP_OBJ: for<'b> fn(&'b Obj, &'b Player, Option<i32>, &'b Item, Option<bool>) -> Later<'b, ()> = |this, player, inv_index, item, from_inventory| GnomeBar::of(this).on_drop_obj(player, inv_index, item, from_inventory);
        DROP_OBJ_TRIGGER_BLOCK_DROP_OBJ: fn(&Obj, &Player, Option<i32>, &Item, Option<bool>) -> bool = |this, player, inv_index, item, from_inventory| GnomeBar::of(this).block_drop_obj(player, inv_index, item, from_inventory);
    }
}

impl GnomeBar {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn get_mini_game_id(&self) -> i32 {
        return Minigames::GNOME_BAR;
    }
    pub fn get_mini_game_name(&self) -> Str {
        return s("Gnome Bar (members)");
    }
    pub fn is_members(&self) -> bool {
        return true;
    }
    pub fn handle_reward(&self, player: &Player) {
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::BLURBERRY.id();
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, npc: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            if npc.get_id() == NpcId::BLURBERRY.id() {
                if !player.get_cache().has_key(&s("gnome_bartending")) {
                    self.start_gnome_bar(player, npc).await;
                } else {
                    let stage: i32 = player.get_cache().get_int(&s("gnome_bartending"));
                    match stage {
                        1 => {
                            self.assign_fruit_blast(player, npc).await;
                        }
                        2 => {
                            Functions::npcsay(player, npc, &arr!([s("so where's my fruit blast")])).await;
                            if player.get_carried_items().has_catalog_id_2(ItemId::FRUIT_BLAST.id(), &Optional::of(&Some(false))) {
                                self.assign_drunk_dragon(player, npc).await;
                            } else {
                                Functions::npcsay(player, npc, &arr!([s("i don't know what you have there but it's no fruit blast")])).await;
                            }
                        }
                        3 => {
                            Functions::say_3(player, npc, &arr!([s("hello blurberry")])).await;
                            Functions::npcsay(player, npc, &arr!([s("hello again traveller"), s("how did you do?")])).await;
                            if player.get_carried_items().has_catalog_id_2(ItemId::DRUNK_DRAGON.id(), &Optional::of(&Some(false))) {
                                self.assign_sgg(player, npc).await;
                            } else {
                                Functions::npcsay(player, npc, &arr!([s("i dont know what that is but it's no drunk dragon")])).await;
                            }
                        }
                        4 => {
                            Functions::say_3(player, npc, &arr!([s("hi blurberry")])).await;
                            Functions::npcsay(player, npc, &arr!([s("so have you got my s g g?")])).await;
                            if player.get_carried_items().has_catalog_id_2(ItemId::SGG.id(), &Optional::of(&Some(false))) {
                                self.assign_chocolate_saturday(player, npc).await;
                            } else {
                                Functions::npcsay(player, npc, &arr!([s("i dont know what that is but it's no s g g")])).await;
                            }
                        }
                        5 => {
                            Functions::say_3(player, npc, &arr!([s("hello blurberry")])).await;
                            Functions::npcsay(player, npc, &arr!([s("hello, how did it go with the choc saturday")])).await;
                            if player.get_carried_items().has_catalog_id_2(ItemId::CHOCOLATE_SATURDAY.id(), &Optional::of(&Some(false))) {
                                self.assign_blurberry_special(player, npc).await;
                            } else {
                                Functions::say_3(player, npc, &arr!([s("i haven't managed to make it yet")])).await;
                                Functions::npcsay(player, npc, &arr!([s("ok, it's one choc saturday i need"), s("well let me know when you're done")])).await;
                            }
                        }
                        6 => {
                            Functions::say_3(player, npc, &arr!([s("hi again")])).await;
                            Functions::npcsay(player, npc, &arr!([s("so how did you do")])).await;
                            if player.get_carried_items().has_catalog_id_2(ItemId::BLURBERRY_SPECIAL.id(), &Optional::of(&Some(false))) {
                                self.complete_gnome_bar(player, npc).await;
                            } else {
                                Functions::say_3(player, npc, &arr!([s("I haven't managed to make it yet")])).await;
                                Functions::npcsay(player, npc, &arr!([s("I need one blurberry special"), s("well let me know when you're done")])).await;
                            }
                        }
                        7 => {
                            if player.get_cache().has_key(&s("gnome_bar_job")) {
                                self.my_current_job(player, npc).await;
                            } else {
                                Functions::say_3(player, npc, &arr!([s("hello again blurberry")])).await;
                                Functions::npcsay(player, npc, &arr!([s("well hello traveller"), s("i'm quite busy as usual, any chance you could help")])).await;
                                let menu: i32 = Functions::multi_4(player, npc, false, &arr!([s("I'm quite busy myself, sorry"), s("ok then, what do you need")])).await;
                                if menu == 0 {
                                    Functions::say_3(player, npc, &arr!([s("i'm quite busy myself, sorry")])).await;
                                    Functions::npcsay(player, npc, &arr!([s("that's ok, come back when you're free")])).await;
                                } else if menu == 1 {
                                    Functions::say_3(player, npc, &arr!([s("ok then, what do you need")])).await;
                                    self.randomize_job(player, npc).await;
                                }
                            }
                        }
                        _ => {}
                    }
                }
            }
        })
    }
    pub fn randomize_job<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            let randomize: i32 = DataConversions::random(0, 4);
            if randomize == 0 {
                Functions::npcsay(player, n, &arr!([s("can you make me one pineapple punch, one choc saturday and one drunk dragon")])).await;
                Functions::say_3(player, n, &arr!([s("ok then i'll be back soon")])).await;
            } else if randomize == 1 {
                Functions::npcsay(player, n, &arr!([s("ok, i need two wizard blizzards and an s.g.g.")])).await;
                Functions::say_3(player, n, &arr!([s("no problem")])).await;
            } else if randomize == 2 {
                Functions::npcsay(player, n, &arr!([s("ok, i need one wizard blizzard,one pineapple punch, one blurberry special"), s("and two fruit blasts")])).await;
                Functions::say_3(player, n, &arr!([s("i'll do my best")])).await;
            } else if randomize == 3 {
                Functions::npcsay(player, n, &arr!([s("i just need two s.g.g. and one blurberry special")])).await;
                Functions::say_3(player, n, &arr!([s("no problem")])).await;
            } else if randomize == 4 {
                Functions::npcsay(player, n, &arr!([s("i just need one fruit blast")])).await;
                Functions::say_3(player, n, &arr!([s("no problem")])).await;
            }
            if !player.get_cache().has_key(&s("gnome_bar_job")) {
                player.get_cache().set(&s("gnome_bar_job"), randomize);
            }
        })
    }
    pub fn my_current_job<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            let job: i32 = player.get_cache().get_int(&s("gnome_bar_job"));
            Functions::say_3(player, n, &arr!([s("hi")])).await;
            Functions::npcsay(player, n, &arr!([s("have you made the order?")])).await;
            if job == 0 {
                if player.get_carried_items().has_catalog_id_2(ItemId::PINEAPPLE_PUNCH.id(), &Optional::of(&Some(false))) && player.get_carried_items().has_catalog_id_2(ItemId::CHOCOLATE_SATURDAY.id(), &Optional::of(&Some(false))) && player.get_carried_items().has_catalog_id_2(ItemId::DRUNK_DRAGON.id(), &Optional::of(&Some(false))) {
                    Functions::say_3(player, n, &arr!([s("here you go, one pineapple punch, one choc saturday and one drunk dragon")])).await;
                    player.message(&s("you give blurberry one pineapple punch, one choc saturday and one drunk dragon"));
                    player.get_carried_items().remove(&Item::new(ItemId::PINEAPPLE_PUNCH.id()));
                    player.get_carried_items().remove(&Item::new(ItemId::CHOCOLATE_SATURDAY.id()));
                    player.get_carried_items().remove(&Item::new(ItemId::DRUNK_DRAGON.id()));
                    player.inc_exp(Skill::COOKING().get().id().unwrap(), 360, true);
                    Functions::npcsay(player, n, &arr!([s("that's blurberry-tastic")])).await;
                    player.message(&s("blurberry gives you 100 gold coins"));
                    Functions::give(player, ItemId::COINS.id(), 100);
                } else {
                    Functions::say_3(player, n, &arr!([s("not yet")])).await;
                    Functions::npcsay(player, n, &arr!([s("ok, i need one pineapple punch, one choc saturday and one drunk dragon"), s("let me know when you're done")])).await;
                    return;
                }
            } else if job == 1 {
                if Functions::ifheld_3(player, ItemId::WIZARD_BLIZZARD.id(), 2) && player.get_carried_items().has_catalog_id_2(ItemId::SGG.id(), &Optional::of(&Some(false))) {
                    Functions::say_3(player, n, &arr!([s("here you go, two wizard blizzards and an s.g.g.")])).await;
                    player.message(&s("you give blurberry two wizard blizzards and an s.g.g."));
                    for i in 0..2 {
                        player.get_carried_items().remove(&Item::new(ItemId::WIZARD_BLIZZARD.id()));
                    }
                    player.get_carried_items().remove(&Item::new(ItemId::SGG.id()));
                    player.inc_exp(Skill::COOKING().get().id().unwrap(), 360, true);
                    Functions::npcsay(player, n, &arr!([s("that's excellent, here's your share of the profit")])).await;
                    player.message(&s("blurberry gives you 150 gold coins"));
                    Functions::give(player, ItemId::COINS.id(), 150);
                } else {
                    Functions::say_3(player, n, &arr!([s("not yet")])).await;
                    Functions::npcsay(player, n, &arr!([s("ok, i need two wizard blizzards and an s.g.g."), s("let me know when you're done")])).await;
                    return;
                }
            } else if job == 2 {
                if player.get_carried_items().has_catalog_id_2(ItemId::WIZARD_BLIZZARD.id(), &Optional::of(&Some(false))) && player.get_carried_items().has_catalog_id_2(ItemId::PINEAPPLE_PUNCH.id(), &Optional::of(&Some(false))) && player.get_carried_items().has_catalog_id_2(ItemId::BLURBERRY_SPECIAL.id(), &Optional::of(&Some(false))) && Functions::ifheld_3(player, ItemId::FRUIT_BLAST.id(), 2) {
                    Functions::say_3(player, n, &arr!([s("here you go, one wizard blizzard,one pineapple punch, one blurberry special"), s("and two fruit blasts")])).await;
                    player.message(&s("you give blurberry one wizard blizzard,one pineapple punch, one blurberry special"));
                    player.message(&s("and two fruit blasts"));
                    player.get_carried_items().remove(&Item::new(ItemId::WIZARD_BLIZZARD.id()));
                    player.get_carried_items().remove(&Item::new(ItemId::PINEAPPLE_PUNCH.id()));
                    player.get_carried_items().remove(&Item::new(ItemId::BLURBERRY_SPECIAL.id()));
                    for i in 0..2 {
                        player.get_carried_items().remove(&Item::new(ItemId::FRUIT_BLAST.id()));
                    }
                    player.inc_exp(Skill::COOKING().get().id().unwrap(), 540, true);
                    Functions::npcsay(player, n, &arr!([s("wow fantastic, here's your share of the profit")])).await;
                    player.message(&s("blurberry gives you 179 gold coins"));
                    Functions::give(player, ItemId::COINS.id(), 179);
                } else {
                    Functions::say_3(player, n, &arr!([s("not yet")])).await;
                    Functions::npcsay(player, n, &arr!([s("ok, i need one wizard blizzard,one pineapple punch, one blurberry special"), s("and two fruit blasts"), s("let me know when you're done")])).await;
                    return;
                }
            } else if job == 3 {
                if Functions::ifheld_3(player, ItemId::SGG.id(), 2) && player.get_carried_items().has_catalog_id_2(ItemId::BLURBERRY_SPECIAL.id(), &Optional::of(&Some(false))) {
                    Functions::say_3(player, n, &arr!([s("here you go, two s.g.g. and one blurberry special")])).await;
                    player.message(&s("you give blurberry two s.g.g. and one blurberry special"));
                    for i in 0..2 {
                        player.get_carried_items().remove(&Item::new(ItemId::SGG.id()));
                    }
                    player.get_carried_items().remove(&Item::new(ItemId::BLURBERRY_SPECIAL.id()));
                    player.inc_exp(Skill::COOKING().get().id().unwrap(), 360, true);
                    Functions::npcsay(player, n, &arr!([s("great, here's your share of the profit")])).await;
                    player.message(&s("blurberry gives you 120 gold coins"));
                    Functions::give(player, ItemId::COINS.id(), 120);
                } else {
                    Functions::say_3(player, n, &arr!([s("not yet")])).await;
                    Functions::npcsay(player, n, &arr!([s("ok, i need two s.g.g. and one blurberry special"), s("let me know when you're done")])).await;
                    return;
                }
            } else if job == 4 {
                if player.get_carried_items().has_catalog_id_2(ItemId::FRUIT_BLAST.id(), &Optional::of(&Some(false))) {
                    Functions::say_3(player, n, &arr!([s("here you go, one fruit blast")])).await;
                    player.message(&s("you give blurberry one fruit blast"));
                    player.get_carried_items().remove(&Item::new(ItemId::FRUIT_BLAST.id()));
                    player.inc_exp(Skill::COOKING().get().id().unwrap(), 240, true);
                    Functions::npcsay(player, n, &arr!([s("that's frutty-licious")])).await;
                    player.message(&s("blurberry gives you 10 gold coins"));
                    Functions::give(player, ItemId::COINS.id(), 10);
                } else {
                    Functions::say_3(player, n, &arr!([s("not yet")])).await;
                    Functions::npcsay(player, n, &arr!([s("ok, i need one fruit blast"), s("let me know when you're done")])).await;
                    return;
                }
            }
            player.get_cache().remove(&s("gnome_bar_job"));
            if !player.get_cache().has_key(&s("blurberry_jobs_completed")) {
                player.get_cache().set(&s("blurberry_jobs_completed"), 1);
            } else {
                let mut completed_jobs: i32 = player.get_cache().get_int(&s("blurberry_jobs_completed"));
                player.get_cache().set(&s("blurberry_jobs_completed"), { completed_jobs += 1; completed_jobs });
                if completed_jobs >= 250 {
                    {
                        let carrrying_badge: bool = player.get_carried_items().has_catalog_id_2(ItemId::BLURBERRY_BADGE.id(), &Optional::<Option<bool>>::empty());
                        let banked_badge: bool = player.get_bank().has_item_id(ItemId::BLURBERRY_BADGE.id());
                        if !carrrying_badge && !banked_badge {
                            Functions::npcsay(player, n, &arr!([s("my my, what a good cocktail maker you have become"), s("i have this special badge for the services you have offered")])).await;
                            Functions::give(player, ItemId::BLURBERRY_BADGE.id(), 1);
                            Functions::delay().await;
                            player.message(&s("you are given a special badge"));
                        }
                    }
                    if !player.get_cache().has_key(&s("blurberry_complete_feed")) {
                        player.send_mini_game_complete(self.get_mini_game_id(), &Optional::of(&s("They have completed over 250 orders!")));
                        player.get_cache().store(&s("blurberry_complete_feed"), Some(true));
                    }
                }
            }
            Functions::npcsay(player, n, &arr!([s("could you make me another order")])).await;
            let menu: i32 = Functions::multi_4(player, n, false, &arr!([s("I'm quite busy myself, sorry"), s("ok then, what do you need")])).await;
            if menu == 0 {
                Functions::say_3(player, n, &arr!([s("i'm quite busy myself, sorry")])).await;
                Functions::npcsay(player, n, &arr!([s("that's ok, come back when you're free")])).await;
            } else if menu == 1 {
                Functions::say_3(player, n, &arr!([s("ok then, what do you need")])).await;
                self.randomize_job(player, n).await;
            }
        })
    }
    pub fn block_op_inv(&self, player: &Player, inv_index: Option<i32>, item: &Item, command: &Str) -> bool {
        return item.get_catalog_id() == ItemId::GNOME_COCKTAIL_GUIDE.id();
    }
    pub fn on_op_inv<'a>(&'a self, player: &'a Player, inv_index: Option<i32>, item: &'a Item, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if item.get_catalog_id() == ItemId::GNOME_COCKTAIL_GUIDE.id() {
                player.message(&s("you open blurberry's cocktail book"));
                player.message(&s("inside are a list of cocktails"));
                let menu: i32 = Functions::multi(player, &arr!([s("non alcoholic"), s("alcoholic")])).await;
                if menu == 0 {
                    let non_alcoholic: i32 = Functions::multi(player, &arr!([s("fruit blast"), s("pineapple punch")])).await;
                    if non_alcoholic == 0 {
                        ActionSender::send_box(player, &s("@yel@Fruit blast% %Mix the juice of one lemon, one orange and one pineapple in the shaker% %Pour into glass and top with slices of lemon."), true);
                    } else if non_alcoholic == 1 {
                        ActionSender::send_box(player, &s("@yel@Pineapple Punch% %mix the juice of two pineapples with the juice of one lemon and one orange% %pour the mix into a glass and add diced pineapple followed by diced lime% %top drink with one slice of lime"), true);
                    }
                } else if menu == 1 {
                    let alcoholic: i32 = Functions::multi(player, &arr!([s("drunkdragon"), s("sgg"), s("choc saturday"), s("blurberry special"), s("wizard blizzard")])).await;
                    if alcoholic == 0 {
                        ActionSender::send_box(player, &s("@yel@Drunk Dragon% %Mix vodka with gin and dwellberry juice% %Pour the mixture into a glass and add a diced pineapple.Next add a generous portion of cream% %Heat the drink briefly in a warm oven.. yum."), true);
                    } else if alcoholic == 1 {
                        ActionSender::send_box(player, &s("@yel@s g g - short green guy% %Mix vodka with the juice of three limes and pour into a glass% %sprinkle equa leaves over the top of the drink% %Finally add a slice of lime to finish the drink"), true);
                    } else if alcoholic == 2 {
                        ActionSender::send_box(player, &s("@yel@Choc Saturday% %Mix together whiskey, milk, equa leaves% %Pour mixture into a glass add some chocolate and briefly heat in the oven% %Then add a generous helping of cream% %Finish of the drink with sprinkled chocolate dust"), true);
                    } else if alcoholic == 3 {
                        ActionSender::send_box(player, &s("@yel@Blurberry Special% %Mix together vodka, gin and brandy% %Add to this the juice of two lemons and one orange and pour into the glass% %next add to the glass orange chunks and then lemon chunks% %Finish of with one lime slice and then add a sprinkling of equa leaves"), true);
                    } else if alcoholic == 4 {
                        ActionSender::send_box(player, &s("@yel@Wizard Blizzard% %thoroughly mix together the juice of one pinapple, one orange, one lemon and one lime% %Add to this two measures of vodka and one measure of gin% %Pour the mixture into a glass, top with pineapple chunks and then add slices of lime"), true);
                    }
                }
            }
        })
    }
    pub fn on_drop_obj<'a>(&'a self, player: &'a Player, inv_index: Option<i32>, item: &'a Item, from_inventory: Option<bool>) -> Later<'a, ()> {
        Box::pin(async move {
            if item.get_catalog_id() == ItemId::FULL_COCKTAIL_GLASS.id() || item.get_catalog_id() == ItemId::HALF_COCKTAIL_GLASS.id() || item.get_catalog_id() == ItemId::ODD_LOOKING_COCKTAIL.id() {
                Functions::reset_gnome_bartending(player);
            }
        })
    }
    pub fn block_drop_obj(&self, player: &Player, inv_index: Option<i32>, item: &Item, from_inventory: Option<bool>) -> bool {
        return false;
    }
    pub fn start_gnome_bar<'a>(&'a self, player: &'a Player, npc: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::say_3(player, npc, &arr!([s("hello")])).await;
            Functions::npcsay(player, npc, &arr!([s("well hello there traveller"), s("if your looking for a cocktail the barman will happily make you one")])).await;
            Functions::say_3(player, npc, &arr!([s("he looks pretty busy")])).await;
            Functions::npcsay(player, npc, &arr!([s("I know,i just can't find any skilled staff"), s("I don't suppose your looking for some part time work?"), s("the pay isn't great but it's a good way to meet people")])).await;
            let menu: i32 = Functions::multi_3(player, npc, &arr!([s("no thanks i prefer to stay this side of the bar"), s("ok then i'll give it a go")])).await;
            if menu == 0 {
            } else if menu == 1 {
                Functions::npcsay(player, npc, &arr!([s("excellent"), s("it's not an easy job, i'll have to test you first"), s("i'm sure you'll be great though"), s("here, take this cocktail guide")])).await;
                Functions::give(player, ItemId::GNOME_COCKTAIL_GUIDE.id(), 1);
                player.message(&s("blurberry gives you a cocktail guide"));
                Functions::npcsay(player, npc, &arr!([s("the book tells you how to make all the cocktails we serve"), s("I'll tell you what i need and you can make them")])).await;
                Functions::say_3(player, npc, &arr!([s("sounds easy enough")])).await;
                Functions::npcsay(player, npc, &arr!([s("take a look at the book and then come and talk to me")])).await;
                player.get_cache().set(&s("gnome_bartending"), 1);
            }
        })
    }
    pub fn assign_fruit_blast<'a>(&'a self, player: &'a Player, npc: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::say_3(player, npc, &arr!([s("hello blurberry")])).await;
            Functions::npcsay(player, npc, &arr!([s("hi, are you ready to make your first cocktail?")])).await;
            Functions::say_3(player, npc, &arr!([s("absolutely")])).await;
            Functions::npcsay(player, npc, &arr!([s("ok then, to start with make me a fruit blast"), s("here, you'll need these ingredients"), s("but I'm afraid i can't give you any more if you mess up")])).await;
            Functions::mes(&arr!([s("blurberry gives you two lemons,one orange, one pineapple")]));
            Functions::delay_1(3).await;
            Functions::give(player, ItemId::LEMON.id(), 2);
            Functions::give(player, ItemId::ORANGE.id(), 1);
            Functions::give(player, ItemId::FRESH_PINEAPPLE.id(), 1);
            Functions::give(player, ItemId::COCKTAIL_SHAKER.id(), 1);
            Functions::give(player, ItemId::COCKTAIL_GLASS.id(), 1);
            Functions::give(player, ItemId::KNIFE.id(), 1);
            player.message(&s("a cocktail shaker, a glass and a knife"));
            Functions::npcsay(player, npc, &arr!([s("let me know when you're done")])).await;
            player.get_cache().set(&s("gnome_bartending"), 2);
        })
    }
    pub fn assign_drunk_dragon<'a>(&'a self, player: &'a Player, npc: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::say_3(player, npc, &arr!([s("here you go")])).await;
            Functions::mes(&arr!([s("you give blurberry the fruit blast")]));
            Functions::delay_1(3).await;
            player.get_carried_items().remove(&Item::new(ItemId::FRUIT_BLAST.id()));
            player.message(&s("he takes a sip"));
            Functions::npcsay(player, npc, &arr!([s("hmmm... not bad, not bad at all"), s("now can you make me a drunk dragon"), s("here's what you need")])).await;
            player.message(&s("blurberry gives you some vodka, some gin, some dwell berries..."));
            Functions::give(player, ItemId::VODKA.id(), 1);
            Functions::give(player, ItemId::GIN.id(), 1);
            Functions::give(player, ItemId::DWELLBERRIES.id(), 1);
            Functions::give(player, ItemId::FRESH_PINEAPPLE.id(), 1);
            Functions::give(player, ItemId::CREAM.id(), 1);
            Functions::give(player, ItemId::COCKTAIL_GLASS.id(), 1);
            player.message(&s("... some pineapple and some cream"));
            Functions::npcsay(player, npc, &arr!([s("i'm afraid i won't be able to give you anymore if you make a mistake though"), s("let me know when it's done")])).await;
            player.get_cache().set(&s("gnome_bartending"), 3);
        })
    }
    pub fn assign_sgg<'a>(&'a self, player: &'a Player, npc: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::say_3(player, npc, &arr!([s("here you go")])).await;
            Functions::mes(&arr!([s("you give blurberry the drunk dragon")]));
            Functions::delay_1(3).await;
            player.get_carried_items().remove(&Item::new(ItemId::DRUNK_DRAGON.id()));
            player.inc_exp(Skill::COOKING().get().id().unwrap(), 160, true);
            player.message(&s("he takes a sip"));
            Functions::npcsay(player, npc, &arr!([s("woooo, that's some good stuff"), s("i can sell that"), s("there you go, your share of the profit")])).await;
            Functions::give(player, ItemId::COINS.id(), 1);
            player.message(&s("blurberry gives you 1 gold coin"));
            Functions::say_3(player, npc, &arr!([s("thanks")])).await;
            Functions::npcsay(player, npc, &arr!([s("okay then now i need an s g g")])).await;
            Functions::say_3(player, npc, &arr!([s("a what?")])).await;
            Functions::npcsay(player, npc, &arr!([s("a short green guy, and don't bring me a gnome"), s("here's all you need")])).await;
            player.message(&s("blurberry gives you four limes, some vodka and some equa leaves"));
            Functions::give(player, ItemId::LIME.id(), 4);
            Functions::give(player, ItemId::VODKA.id(), 1);
            Functions::give(player, ItemId::EQUA_LEAVES.id(), 1);
            Functions::give(player, ItemId::COCKTAIL_GLASS.id(), 1);
            player.get_cache().set(&s("gnome_bartending"), 4);
        })
    }
    pub fn assign_chocolate_saturday<'a>(&'a self, player: &'a Player, npc: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::say_3(player, npc, &arr!([s("here you go")])).await;
            Functions::mes(&arr!([s("you give blurberry the short green guy")]));
            Functions::delay_1(3).await;
            player.get_carried_items().remove(&Item::new(ItemId::SGG.id()));
            player.inc_exp(Skill::COOKING().get().id().unwrap(), 160, true);
            player.message(&s("he takes a sip"));
            Functions::npcsay(player, npc, &arr!([s("hmmm, not bad, not bad at all"), s("i can sell that"), s("there you go, that's your share")])).await;
            player.message(&s("blurberry gives you 1 gold coin"));
            Functions::give(player, ItemId::COINS.id(), 1);
            Functions::npcsay(player, npc, &arr!([s("you doing quite well, i'm impressed"), s("ok let's try a chocolate saturday, i love them"), s("here's your ingredients")])).await;
            player.message(&s("blurberry gives you some whisky, some milk, some equa leaves..."));
            player.message(&s("a chocolate bar, some cream and some chocolate dust"));
            Functions::give(player, ItemId::WHISKY.id(), 1);
            Functions::give(player, ItemId::MILK.id(), 1);
            Functions::give(player, ItemId::EQUA_LEAVES.id(), 1);
            Functions::give(player, ItemId::CHOCOLATE_BAR.id(), 1);
            Functions::give(player, ItemId::CREAM.id(), 1);
            Functions::give(player, ItemId::CHOCOLATE_DUST.id(), 1);
            Functions::give(player, ItemId::COCKTAIL_GLASS.id(), 1);
            player.get_cache().set(&s("gnome_bartending"), 5);
        })
    }
    pub fn assign_blurberry_special<'a>(&'a self, player: &'a Player, npc: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::say_3(player, npc, &arr!([s("here.. try some")])).await;
            Functions::mes(&arr!([s("you give blurberry the cocktail")]));
            Functions::delay_1(3).await;
            player.get_carried_items().remove(&Item::new(ItemId::CHOCOLATE_SATURDAY.id()));
            player.inc_exp(Skill::COOKING().get().id().unwrap(), 160, true);
            player.message(&s("he takes a sip"));
            Functions::npcsay(player, npc, &arr!([s("that's blurberry-tastic"), s("you're quite a bartender"), s("okay ,lets test you once more"), s("try and make me a blurberry special"), s("then we'll see if you have what it takes"), s("here's your ingredients")])).await;
            Functions::give(player, ItemId::VODKA.id(), 1);
            Functions::give(player, ItemId::GIN.id(), 1);
            Functions::give(player, ItemId::BRANDY.id(), 1);
            Functions::give(player, ItemId::LEMON.id(), 3);
            Functions::give(player, ItemId::ORANGE.id(), 2);
            Functions::give(player, ItemId::LIME.id(), 1);
            Functions::give(player, ItemId::EQUA_LEAVES.id(), 1);
            Functions::give(player, ItemId::COCKTAIL_GLASS.id(), 1);
            Functions::say_3(player, npc, &arr!([s("ok i'll do best")])).await;
            Functions::npcsay(player, npc, &arr!([player.get_text(&s("GnomeBarImSureYoullMakeAGreatBartender"))])).await;
            player.get_cache().set(&s("gnome_bartending"), 6);
        })
    }
    pub fn complete_gnome_bar<'a>(&'a self, player: &'a Player, npc: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::say_3(player, npc, &arr!([s("I think i've made it right")])).await;
            Functions::mes(&arr!([s("you give the blurberry special to blurberry")]));
            Functions::delay_1(3).await;
            player.get_carried_items().remove(&Item::new(ItemId::BLURBERRY_SPECIAL.id()));
            player.message(&s("he takes a sip"));
            Functions::npcsay(player, npc, &arr!([s("well i never, incredible"), s("not many manage to get that right, but this is perfect"), s("It would be an honour to have you on the team")])).await;
            Functions::say_3(player, npc, &arr!([s("thanks")])).await;
            Functions::npcsay(player, npc, &arr!([s("now if you ever want to make some money"), s("or want to improve your cooking skills just come and see me"), s("I'll tell you what drinks we need, and if you can, you make them")])).await;
            Functions::say_3(player, npc, &arr!([s("what about ingredients?")])).await;
            Functions::npcsay(player, npc, &arr!([s("I'm afraid i can't give you anymore for free"), s("but you can buy them from heckel funch the grocer"), s("I'll always pay you more for the cocktail than you paid for the ingredients"), s("and it's a great way to learn how to prepare food and drink")])).await;
            player.get_cache().set(&s("gnome_bartending"), 7);
        })
    }
}
