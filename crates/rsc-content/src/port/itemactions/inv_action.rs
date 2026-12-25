// Translated from com.openrsc.server.plugins.authentic.itemactions.InvAction by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub InvAction(InvActionFields): Obj, "com.openrsc.server.plugins.authentic.itemactions.InvAction" [OpInvTrigger] {
    }
    methods {
        OP_INV_TRIGGER_BLOCK_OP_INV: fn(&Obj, &Player, Option<i32>, &Item, &Str) -> bool = |this, player, inv_index, item, command| InvAction::of(this).block_op_inv(player, inv_index, item, command);
        OP_INV_TRIGGER_ON_OP_INV: for<'b> fn(&'b Obj, &'b Player, Option<i32>, &'b Item, &'b Str) -> Later<'b, ()> = |this, player, inv_index, item, command| InvAction::of(this).on_op_inv(player, inv_index, item, command);
    }
}

impl InvAction {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn block_op_inv(&self, player: &Player, inv_index: Option<i32>, item: &Item, command: &Str) -> bool {
        return Functions::in_array_object_objects(&item.get_catalog_id().obj(), &arr!([ItemId::BARCRAWL_CARD.id().obj(), ItemId::INSTRUCTION_MANUAL.id().obj(), ItemId::DIARY.id().obj(), ItemId::DRY_STICKS.id().obj(), ItemId::SCRUFFY_NOTE.id().obj(), ItemId::MAGIC_SCROLL.id().obj(), ItemId::TOURIST_GUIDE.id().obj(), ItemId::TREE_GNOME_TRANSLATION.id().obj(), ItemId::WAR_SHIP.id().obj(), ItemId::GLOUGHS_JOURNAL.id().obj(), ItemId::INVOICE.id().obj(), ItemId::GLOUGHS_NOTES.id().obj(), ItemId::MESSENGER_PIGEONS.id().obj(), ItemId::JANGERBERRIES.id().obj(), ItemId::A_FREE_SHANTAY_DISCLAIMER.id().obj(), ItemId::TECHNICAL_PLANS.id().obj(), ItemId::ANA_IN_A_BARREL.id().obj(), ItemId::RANDASS_JOURNAL.id().obj(), ItemId::A_DOLL_OF_IBAN.id().obj(), ItemId::STAFF_OF_IBAN_BROKEN.id().obj(), ItemId::NIGHTSHADE.id().obj(), ItemId::SHAMAN_ROBE.id().obj(), ItemId::SPELL_SCROLL.id().obj(), ItemId::BOOK_OF_EXPERIMENTAL_CHEMISTRY.id().obj(), ItemId::LEVEL_1_CERTIFICATE.id().obj(), ItemId::LEVEL_2_CERTIFICATE.id().obj(), ItemId::LEVEL_3_CERTIFICATE.id().obj(), ItemId::DIGSITE_SCROLL.id().obj(), ItemId::ASTROLOGY_BOOK.id().obj(), ItemId::STONE_TABLET.id().obj(), ItemId::OYSTER.id().obj(), ItemId::SCRUMPLED_PIECE_OF_PAPER.id().obj(), ItemId::NULODIONS_NOTES.id().obj(), ItemId::OLD_JOURNAL.id().obj(), ItemId::BURNTPIE.id().obj(), ItemId::BURNT_STEW.id().obj(), ItemId::BURNT_CURRY.id().obj(), ItemId::BLESSED_GOLDEN_BOWL_WITH_PLAIN_WATER.id().obj(), ItemId::GOLDEN_BOWL_WITH_PLAIN_WATER.id().obj(), ItemId::SPADE.id().obj()]));
    }
    pub fn on_op_inv<'a>(&'a self, player: &'a Player, inv_index: Option<i32>, item: &'a Item, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            let id: i32 = item.get_catalog_id();
            if id == ItemId::OYSTER.id() {
                self.handle_oyster(player, id);
            } else if id == ItemId::SCRUMPLED_PIECE_OF_PAPER.id() {
                self.handle_scrumpled_piece_of_paper(player);
            } else if id == ItemId::ASTROLOGY_BOOK.id() {
                self.handle_astrology_book(player);
            } else if id == ItemId::BARCRAWL_CARD.id() {
                self.handle_barcrawl_card(player).await;
            } else if id == ItemId::INSTRUCTION_MANUAL.id() {
                self.handle_instruction_manual(player).await;
            } else if id == ItemId::TREE_GNOME_TRANSLATION.id() {
                self.handle_tree_gnome_translation(player).await;
            } else if id == ItemId::GLOUGHS_JOURNAL.id() {
                self.handle_gloughs_journal(player).await;
            } else if id == ItemId::INVOICE.id() {
                self.handle_invoice(player).await;
            } else if id == ItemId::GLOUGHS_NOTES.id() {
                self.handle_gloughs_notes(player).await;
            } else if id == ItemId::WAR_SHIP.id() {
                self.handle_war_ship(player).await;
            } else if id == ItemId::DIARY.id() {
                self.handle_diary(player).await;
            } else if id == ItemId::DRY_STICKS.id() {
                self.handle_dry_sticks(player).await;
            } else if id == ItemId::SCRUFFY_NOTE.id() {
                self.handle_scruffy_note(player).await;
            } else if id == ItemId::MAGIC_SCROLL.id() {
                self.handle_magic_scroll(player).await;
            } else if id == ItemId::SPELL_SCROLL.id() {
                self.handle_spell_scroll(player).await;
            } else if id == ItemId::TOURIST_GUIDE.id() {
                self.handle_tourist_guide(player).await;
            } else if id == ItemId::MESSENGER_PIGEONS.id() {
                self.handle_messenger_pigeons(player).await;
            } else if id == ItemId::JANGERBERRIES.id() {
                self.handle_jangerberries(player).await;
            } else if id == ItemId::A_FREE_SHANTAY_DISCLAIMER.id() {
                self.handle_shantay_disclaimer(player);
            } else if id == ItemId::TECHNICAL_PLANS.id() {
                self.handle_technical_plans(player).await;
            } else if id == ItemId::ANA_IN_A_BARREL.id() {
                self.handle_ana_in_a_barrel(player).await;
            } else if id == ItemId::RANDASS_JOURNAL.id() {
                self.handle_randass_journal(player).await;
            } else if id == ItemId::A_DOLL_OF_IBAN.id() {
                self.handle_a_doll_of_iban(player).await;
            } else if id == ItemId::STAFF_OF_IBAN_BROKEN.id() {
                self.handle_staff_of_iban(player).await;
            } else if id == ItemId::NIGHTSHADE.id() {
                self.handle_nightshade(player).await;
            } else if id == ItemId::SHAMAN_ROBE.id() {
                self.handle_shaman_robe(player).await;
            } else if id == ItemId::BOOK_OF_EXPERIMENTAL_CHEMISTRY.id() {
                self.handle_book_of_experimental_chemistry(player);
            } else if id == ItemId::LEVEL_1_CERTIFICATE.id() {
                self.handle_level_one_certificate(player).await;
            } else if id == ItemId::LEVEL_2_CERTIFICATE.id() {
                self.handle_level_two_certificate(player).await;
            } else if id == ItemId::LEVEL_3_CERTIFICATE.id() {
                self.handle_level_three_certificate(player).await;
            } else if id == ItemId::DIGSITE_SCROLL.id() {
                self.handle_digsite_scroll(player).await;
            } else if id == ItemId::STONE_TABLET.id() {
                self.handle_stone_tablet(player).await;
            } else if id == ItemId::NULODIONS_NOTES.id() {
                self.handle_nulodions_notes(player);
            } else if id == ItemId::OLD_JOURNAL.id() {
                self.handle_old_journal(player).await;
            } else if id == ItemId::BURNTPIE.id() && command.equals_ignore_case(&s("empty dish")) {
                if player.get_carried_items().remove(&Item::new(item.get_catalog_id())) == -1 {
                    return;
                }
                player.message(&s("you remove the burnt pie from the pie dish"));
                player.get_carried_items().get_inventory().add(&Item::new(ItemId::PIE_DISH.id()));
            } else if id == ItemId::BURNT_STEW.id() && command.equals_ignore_case(&s("empty")) {
                if player.get_carried_items().remove(&Item::new(item.get_catalog_id())) == -1 {
                    return;
                }
                player.message(&s("you remove the burnt stew from the bowl"));
                player.get_carried_items().get_inventory().add(&Item::new(ItemId::BOWL.id()));
            } else if id == ItemId::BURNT_CURRY.id() && command.equals_ignore_case(&s("empty")) {
                if player.get_carried_items().remove(&Item::new(item.get_catalog_id())) == -1 {
                    return;
                }
                player.message(&s("you remove the burnt curry from the bowl"));
                player.get_carried_items().get_inventory().add(&Item::new(ItemId::BOWL.id()));
            } else if id == ItemId::BLESSED_GOLDEN_BOWL_WITH_PLAIN_WATER.id() && command.equals_ignore_case(&s("empty")) {
                if player.get_carried_items().remove(&Item::new(item.get_catalog_id())) == -1 {
                    return;
                }
                player.message(&s("You empty the plain water out of the Blessed Golden Bowl."));
                player.get_carried_items().get_inventory().add(&Item::new(ItemId::BLESSED_GOLDEN_BOWL.id()));
            } else if id == ItemId::GOLDEN_BOWL_WITH_PLAIN_WATER.id() && command.equals_ignore_case(&s("empty")) {
                if player.get_carried_items().remove(&Item::new(item.get_catalog_id())) == -1 {
                    return;
                }
                player.message(&s("You empty the plain water out of the Golden Bowl."));
                player.get_carried_items().get_inventory().add(&Item::new(ItemId::GOLDEN_BOWL.id()));
            } else if id == ItemId::SPADE.id() {
            }
        })
    }
    pub fn handle_oyster(&self, player: &Player, oyster: i32) {
        player.message(&s("you open the oyster shell"));
        if DataConversions::random(0, 10) == 1 {
            if player.get_carried_items().remove(&Item::new(oyster)) == -1 {
                return;
            }
            player.get_carried_items().get_inventory().add(&Item::new(ItemId::OYSTER_PEARLS.id()));
        } else {
            if player.get_carried_items().remove(&Item::new(oyster)) == -1 {
                return;
            }
            player.get_carried_items().get_inventory().add(&Item::new(ItemId::EMPTY_OYSTER.id()));
        }
    }
    pub fn handle_scrumpled_piece_of_paper(&self, player: &Player) {
        ActionSender::send_box(player, &s("@gre@*** Delicious Ugthanki Kebab *** % %Ingredients : Cooked Ugthanki meat %Flour %Water %Onion %Tomato % %@yel@The Ugthanki meat should be nicely grilled. %@yel@Next take the flour and water and make some Pitta Bread. %@yel@You'll need a range to do this. % %@yel@Take an onion and chop it into a bowl. %@yel@Take a tomato and chop it into the onion mixture. %@yel@Chop the meat into the Onion and Tomato mixture. %@yel@Finally fill the pitta bread with the Ugthanki, Onion and %@yel@Tomato mixture to make your delicious Ugthanki Kebab."), true);
    }
    pub fn handle_astrology_book(&self, player: &Player) {
        ActionSender::send_box(player, &s("THE TALE OF SCORPIUS: %A HISTORY OF ASTROLOGY IN RUNESCAPE. %At the start of the Fourth age, A learned man by the name of Scorpius, known well for his powers of vision and magic, sought communion with the gods of the world. After many years of study he developed a machine infused with magical power, that had the ability to pierce into the very heavens itself, a huge eye that gave the user sight like never before. As Time passed Scorpius grew adept at his skill, and followed the star movements themselves which he mapped and named, and are still used to this very day. Before long Scorpius used his knowledge for predicting the future and gaining dark knowledge. Years after his death, the plans of Scorpius were uncovered at an ancient Zamorakian worship site, and the heavenly eye was again constructed. Since then many have learned the ways of the Astrologer. Some claim his ghost still wanders ever seeking his master Zamorak, and will grant those adept in the arts of the Astrologer a blessing of power. Here ends the tale of how Astrology entered the known world."), true);
    }
    pub fn handle_barcrawl_card<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            if player.get_cache().has_key(&s("barone")) && player.get_cache().has_key(&s("bartwo")) && player.get_cache().has_key(&s("barthree")) && player.get_cache().has_key(&s("barfour")) && player.get_cache().has_key(&s("barfive")) && player.get_cache().has_key(&s("barsix")) {
                player.message(&s("You are to drunk to be able to read the barcrawl card"));
                return;
            }
            Functions::mes(&arr!([s("The official Alfred Grimhand barcrawl")]));
            Functions::delay_1(3).await;
            player.message(&(if !player.get_cache().has_key(&s("barone")) { s("The jolly boar inn - not completed") } else { s("The jolly boar inn - completed") }));
            Functions::delay_1(2).await;
            player.message(&(if !player.get_cache().has_key(&s("bartwo")) { s("The blue moon inn - not completed") } else { s("The blue moon inn - completed") }));
            Functions::delay_1(2).await;
            player.message(&(if !player.get_cache().has_key(&s("barthree")) { s("The rising sun - not completed") } else { s("The rising sun - completed") }));
            Functions::delay_1(2).await;
            player.message(&(if !player.get_cache().has_key(&s("barfour")) { s("The dead man's chest - not completed") } else { s("The dead man's chest - completed") }));
            Functions::delay_1(2).await;
            player.message(&(if !player.get_cache().has_key(&s("barfive")) { s("The forester's arms - not completed") } else { s("The forester's arms - completed") }));
            Functions::delay_1(2).await;
            player.message(&(if !player.get_cache().has_key(&s("barsix")) { s("The rusty anchor - not completed") } else { s("The rusty anchor - completed") }));
        })
    }
    pub fn handle_instruction_manual<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            let mut options: Array<Str> = null();
            options = arr!([s("Constructing the cannon"), s("Making ammo"), s("firing the cannon"), s("warrenty")]);
            Functions::mes(&arr!([s("the manual has four pages")]));
            Functions::delay_1(3).await;
            let option: i32 = Functions::multi(player, &options).await;
            if option == 0 {
                ActionSender::send_box(player, &s("Constructing the cannon% %To construct the cannon, firstly set down Dwarf cannon base on the ground.% %Next add the Dwarf cannon stand to the Dwarf cannon base.% %Then add the Dwarf cannon barrels (this can be tiring work).% %Last of all add the Dwarf cannon furnace which powers the cannon.% %You should now have a fully set up dwarf multi cannon ready to go splat some nasty creatures.% % % %@red@WARNING: You should be well rested before attempting to @red@lift the heavy cannon"), true);
            } else if option == 1 {
                ActionSender::send_box(player, &s("Making ammo% %The ammo for the cannon is made from steel bars.% %Firstly you must heat up a steel bar in a furnace% %Then pour the molten steel into a cannon ammo mould% %You should now have a ready to fire multi cannon ball% %"), true);
            } else if option == 2 {
                ActionSender::send_box(player, &s("Firing the cannon% %The cannon will only fire when monsters are available to target.% %If you are carrying enough ammo the multi cannon will fire up to 20 rounds before stopping.% %The cannon will automatically target non friendly creatures.% %@red@Warning - firing the cannon is exhausting work and can @red@leave adventurers too fatigued to carry the cannon, so @red@rest well before using"), true);
            } else if option == 3 {
                ActionSender::send_box(player, &s("@red@Dwarf cannon warrenty% %If your cannon is stolen or lost, after or during being set up, the dwarf engineer will happily replace the parts% %However cannon parts that were given away or dropped will not be replaced for free% %It is only possible to operate one cannon at a time% % % % % %by order of the dwarwven black guard"), true);
            }
        })
    }
    pub fn handle_tree_gnome_translation<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::mes(&arr!([s("the book contains the alphabet...")]));
            Functions::delay_1(3).await;
            Functions::mes(&arr!([s("translated into the old gnome tounge")]));
            Functions::delay_1(3).await;
            ActionSender::send_box(player, &s("@yel@A = @red@:v  @yel@B = @red@x:   @yel@C = @red@za% %@yel@D = @red@qe  @yel@E = @red@:::   @yel@F = @red@hb% %@yel@G = @red@qa  @yel@H = @red@x   @yel@I = @red@xa% %@yel@J = @red@ve  @yel@K = @red@vo   @yel@L = @red@va% %@yel@M = @red@ql  @yel@N = @red@ha   @yel@O = @red@ho% %@yel@P = @red@ni  @yel@Q = @red@na   @yel@R = @red@qi% %@yel@S = @red@sol  @yel@T = @red@lat   @yel@U = @red@z% %@yel@V = @red@::  @yel@W = @red@h:   @yel@X = @red@:i:% %@yel@Y = @red@im  @yel@Z = @red@dim% %"), true);
        })
    }
    pub fn handle_gloughs_journal<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            player.message(&s("the book contains several hurried notes"));
            let menu: i32 = Functions::multi(player, &arr!([s("the migration failed"), s("they must be stopped"), s("gaining support")])).await;
            if menu == 0 {
                ActionSender::send_box(player, &s("@red@The migration failed % %After spending half a century hiding underground you would think that the great migration would have improved life on runescape for tree gnomes. However, rather than the great liberation promised to us by king Healthorg at the end of the last age, we have been forced to live in hiding ,up trees or in the gnome maze, laughed at and mocked by man. Living in constant fear of human aggression, we are in a no better situation now then when we lived in the caves% %Change must come soon"), true);
            } else if menu == 1 {
                ActionSender::send_box(player, &s("@red@They must be stopped % %Today I heard of three more gnomes slain by Khazard's human troops for fun, I cannot control my anger % %Humanity seems to have aquired a level of arrogance comparable to that of zamorak, killing and pillaging at will. We are small and at heart not warriors, but something must be done, we will pickup arms and go forth into the human world. We will defend ourselves and we will pursue justice for all gnomes who fell at the hands of humans"), true);
            } else if menu == 2 {
                ActionSender::send_box(player, &s("@red@gaining support % %Some of the local gnomes seem strangly deluded about humans, many actually believe that humans are not all naturally evil but instead vary from person to person % %This sort of talk could be the end for the tree gnomes and i must continue to convince my fellow gnome folk the cold truth about these human creatures, how they will not stop until all gnome life is destroyed - unless  we can destroy them first"), true);
            }
        })
    }
    pub fn handle_invoice<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::mes(&arr!([s("you open the invoice")]));
            Functions::delay_1(3).await;
            ActionSender::send_box(player, &s("@red@Order % %30 karamja battleships to be constructed in karamja % %Timber needed - 2000 tons % %Troops to be carried - 300"), true);
        })
    }
    pub fn handle_gloughs_notes<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::mes(&arr!([s("the notes contain sketched maps and diagrams")]));
            Functions::delay_1(3).await;
            Functions::mes(&arr!([s("the text reads")]));
            Functions::delay_1(3).await;
            ActionSender::send_box(player, &s("@red@invasion % %Troops board three fleets at karamja % %Fleet one attacks misthalin from south % %Fleet two groups at crandor and attacks Asgarnia from west coast % %Fleet three sails north attack Kandarin from south rienforced by gnome foot soldiers leaving gnome stronghold % %All prisoners to be slain"), true);
        })
    }
    pub fn handle_war_ship<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::mes(&arr!([s("you pretend to sail the ship across the floor")]));
            Functions::delay_1(3).await;
            Functions::mes(&arr!([s("you soon become very bored")]));
            Functions::delay_1(3).await;
            Functions::mes(&arr!([s("and realise you look quite silly")]));
            Functions::delay_1(3).await;
        })
    }
    pub fn handle_diary<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::mes(&arr!([s("Pentember the 3rd")]));
            Functions::delay_1(3).await;
            Functions::mes(&arr!([s("The experiment is going well - moved it to the wooden shed in the garden")]));
            Functions::delay_1(3).await;
            Functions::mes(&arr!([s("It does too much damage in the house")]));
            Functions::delay_1(3).await;
            Functions::mes(&arr!([s("Pentember the 6th")]));
            Functions::delay_1(3).await;
            Functions::mes(&arr!([s("Don't want people getting in back garden to see the experiment")]));
            Functions::delay_1(3).await;
            Functions::mes(&arr!([s("A guy called Professer Odenstein is fitting me a new security system")]));
            Functions::delay_1(3).await;
            Functions::mes(&arr!([s("Pentember the 8th")]));
            Functions::delay_1(3).await;
            Functions::mes(&arr!([s("The security system is done - by zamorak is it contrived!")]));
            Functions::delay_1(3).await;
            Functions::mes(&arr!([s("Now to open my own back door")]));
            Functions::delay_1(3).await;
            Functions::mes(&arr!([s("I lure a rat out of a hole in the back porch")]));
            Functions::delay_1(3).await;
            Functions::mes(&arr!([s("I fit a magic curved piece of metal to its back")]));
            Functions::delay_1(3).await;
            Functions::mes(&arr!([s("The rat goes back in the hole, and the door unlocks")]));
            Functions::delay_1(3).await;
            Functions::mes(&arr!([s("The prof tells me that this is cutting edge technology!")]));
            Functions::delay_1(3).await;
        })
    }
    pub fn handle_dry_sticks<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            player.message(&s("you rub together the dry sticks"));
            if Functions::get_current_level(player, Skill::FIREMAKING().get().id().unwrap()) < 30 {
                player.message(&s("you need a firemaking level of 30 or above"));
                player.message(&s("the sticks smoke momentarily then die out"));
                return;
            }
            Functions::mes(&arr!([s("The sticks catch alight")]));
            Functions::delay_1(3).await;
            if player.get_carried_items().remove(&Item::new(ItemId::UNLIT_TORCH.id())) != -1 {
                player.message(&s("you place the smouldering twigs to your torch"));
                player.message(&s("your torch lights"));
                player.get_carried_items().get_inventory().add(&Item::new(ItemId::LIT_TORCH.id()));
                player.inc_exp(Skill::FIREMAKING().get().id().unwrap(), Firemaking::get_exp(player.get_skills().get_max_stat(Skill::FIREMAKING().get().id().unwrap()), 25), true);
                if player.get_quest_stage(ServerConstantsQuests::SEA_SLUG) == 5 && !player.get_cache().has_key(&s("lit_torch")) {
                    player.get_cache().store(&s("lit_torch"), Some(true));
                }
            } else {
                player.message(&s("the sticks smoke momentarily then die out"));
            }
        })
    }
    pub fn handle_scruffy_note<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::mes(&arr!([s("The handwriting on this note is very scruffy")]));
            Functions::delay_1(3).await;
            Functions::mes(&arr!([s("as far as you can make out it says")]));
            Functions::delay_1(3).await;
            Functions::mes(&arr!([s("Got a bncket of nnlk")]));
            Functions::delay_1(3).await;
            Functions::mes(&arr!([s("Tlen qrind sorne lhoculate")]));
            Functions::delay_1(3).await;
            Functions::mes(&arr!([s("vnith a pestal and rnortar")]));
            Functions::delay_1(3).await;
            Functions::mes(&arr!([s("ald the grourd dlocolate to tho milt")]));
            Functions::delay_1(3).await;
            Functions::mes(&arr!([s("fnales add 5cme snape gras5")]));
            Functions::delay_1(3).await;
            Functions::mes(&arr!([s("you guess it really says something slightly different")]));
            Functions::delay_1(3).await;
        })
    }
    pub fn handle_magic_scroll<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            if player.get_cache().has_key(&s("ardougne_scroll")) && player.get_quest_stage(ServerConstantsQuests::PLAGUE_CITY) == -1 {
                Functions::mes(&arr!([s("The scroll crumbles to dust")]));
                Functions::delay_1(3).await;
            } else {
                Functions::mes(&arr!([s("You memorise what is written on the scroll")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("You can now cast the Ardougne teleport spell")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("Provided you have the required runes and magic level")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("The scroll crumbles to dust")]));
                Functions::delay_1(3).await;
            }
            player.get_carried_items().remove(&Item::new(ItemId::MAGIC_SCROLL.id()));
            if !player.get_cache().has_key(&s("ardougne_scroll")) {
                player.get_cache().store(&s("ardougne_scroll"), Some(true));
            }
        })
    }
    pub fn handle_spell_scroll<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            if player.get_cache().has_key(&s("watchtower_scroll")) && player.get_quest_stage(ServerConstantsQuests::WATCHTOWER) == -1 {
                Functions::mes(&arr!([s("The scroll crumbles to dust")]));
                Functions::delay_1(3).await;
            } else {
                Functions::mes(&arr!([s("You memorise what is written on the scroll")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("You can now cast the Watchtower teleport spell")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("Provided you have the required runes and magic level")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("The scroll crumbles to dust")]));
                Functions::delay_1(3).await;
            }
            player.get_carried_items().remove(&Item::new(ItemId::SPELL_SCROLL.id()));
            if !player.get_cache().has_key(&s("watchtower_scroll")) {
                player.get_cache().store(&s("watchtower_scroll"), Some(true));
            }
        })
    }
    pub fn handle_tourist_guide<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::mes(&arr!([s("You read the guide")]));
            Functions::delay_1(3).await;
            Functions::say_3(player, &null(), &arr!([s("This book is your guide to the vibrant city of Ardougne"), s("Ardougne is an exciting modern city"), s("Located on the sunny south coast of Kandarin")])).await;
            Functions::mes(&arr!([s("Pick a chapter to read")]));
            Functions::delay_1(3).await;
            let chapter: i32 = Functions::multi(player, &arr!([s("Ardougne city of shopping"), s("Ardougne city of history"), s("Ardougne city of fun"), s("The area surrounding Ardougne"), s("I don't want to read this rubbish")])).await;
            if chapter == 0 {
                Functions::mes(&arr!([s("Ardougne city of shopping")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("Come sample the delights of the Ardougne market")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("The biggest in the known world")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("From spices to silk")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("There is something here for everyone")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("Other popular shops in the area include Zeneshas the armourer")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("And the adventurers supply store")]));
                Functions::delay_1(3).await;
            } else if chapter == 1 {
                Functions::mes(&arr!([s("Ardougne, city of history")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("Ardougne is an important historical city")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("One historic building is the magnificent Handelmort mansion")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("Currently owned by Lord Franis Bradley Handelmort")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("Ardougne castle in the east side of the city")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("Is now open to the public")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("and members of the holy order of ardougne paladins")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("Still wander the streets")]));
                Functions::delay_1(3).await;
            } else if chapter == 2 {
                Functions::mes(&arr!([s("Ardougne city of fun")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("If you're looking for entertainment in Ardougne")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("Why not pay a visit to Ardougne city zoo")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("Or relax for a drink in the flying horse inn")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("Or slaughter rats in Ardougne sewers")]));
                Functions::delay_1(3).await;
            } else if chapter == 3 {
                Functions::mes(&arr!([s("The area surrounding Ardougne")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("If you want to go further afield")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("Why not have a look at the pillars of Zanash")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("The mysterious marble pillars west of the city")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("Or the town of Brimhaven, on exotic Karamja")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("Is only a short boat ride away")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("Ships leaving regularily from Ardougne harbour")]));
                Functions::delay_1(3).await;
            } else if chapter == 4 {
                Functions::say_3(player, &null(), &arr!([s("I don't want to read this rubbish")])).await;
            }
        })
    }
    pub fn handle_messenger_pigeons<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            player.message(&s("you open the cage"));
            if (player.get_cache().has_key(&s("bird_feed")) || player.get_quest_stage(ServerConstantsQuests::BIOHAZARD) == 3) && player.get_location().in_bounds(617, 582, 622, 590) {
                Functions::mes(&arr!([s("the pigeons fly towards the watch tower")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("they begin pecking at the bird feed")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("the mourners are frantically trying to scare the pigeons away")]));
                Functions::delay_1(3).await;
                if player.get_quest_stage(ServerConstantsQuests::BIOHAZARD) == 2 {
                    player.update_quest_stage(ServerConstantsQuests::BIOHAZARD, 3);
                }
                if player.get_cache().has_key(&s("bird_feed")) {
                    player.get_cache().remove(&s("bird_feed"));
                }
                player.get_carried_items().remove(&Item::new(ItemId::MESSENGER_PIGEONS.id()));
                player.get_carried_items().get_inventory().add(&Item::new(ItemId::PIGEON_CAGE.id()));
            } else {
                player.message(&s("the pigeons don't want to leave"));
            }
        })
    }
    pub fn handle_jangerberries<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::mes(&arr!([s("You eat the Jangerberries")]));
            Functions::delay_1(3).await;
            if player.get_carried_items().remove(&Item::new(ItemId::JANGERBERRIES.id())) == -1 {
                return;
            }
            Functions::addstat(player, Skill::ATTACK().get().id().unwrap(), 2, 0);
            Functions::substat(player, Skill::DEFENSE().get().id().unwrap(), 1, 0);
            Functions::addstat(player, Skill::STRENGTH().get().id().unwrap(), 1, 0);
            Functions::healstat(player, Skill::HITS().get().id().unwrap(), 2, 0);
            Functions::healstat(player, Skill::PRAYER().get().id().unwrap(), 1, 0);
            player.message(&s("They taste very bitter"));
        })
    }
    pub fn handle_shantay_disclaimer(&self, player: &Player) {
        ActionSender::send_box(player, &s("@red@*** Shantay Disclaimer***% %@gre@The Desert is a VERY Dangerous place.% %@red@Do not enter if you're scared of dying.% %@gre@Beware of high temperatures, sand storms, and slavers% %@red@No responsibility is taken by Shantay% %@gre@If anything bad happens to you under any circumstances."), true);
    }
    pub fn handle_technical_plans<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::mes(&arr!([s("The plans look very technical!")]));
            Functions::delay_1(3).await;
            Functions::mes(&arr!([s("But you can see that this item will require ")]));
            Functions::delay_1(3).await;
            Functions::mes(&arr!([s("a bronze bar and at least 10 feathers.")]));
            Functions::delay_1(3).await;
        })
    }
    pub fn handle_ana_in_a_barrel<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::mes(&arr!([s("Ana looks pretty angry, she starts shouting at you.")]));
            Functions::delay_1(3).await;
            Functions::mes(&arr!([s("@gre@Ana: Get me out of here!")]));
            Functions::delay_1(3).await;
            Functions::mes(&arr!([s("@gre@Ana: Do you hear me!")]));
            Functions::delay_1(3).await;
            Functions::mes(&arr!([s("@gre@Ana: Get me out of here I say!")]));
            Functions::delay_1(3).await;
        })
    }
    pub fn handle_randass_journal<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::mes(&arr!([s("the journal is old and worn")]));
            Functions::delay_1(3).await;
            player.message(&s("it reads..."));
            ActionSender::send_box(player, &s("@red@I came to cleanse these mountain passes of the dark forces%@red@that dwell here, I knew my journey would be treacherous.% %@red@I have deposited Spheres of Light in some of the tunnels%@red@These spheres are a beacon of safety for all who come.%@red@I still feel iban relentlessly tugging at my weak soul.% %@red@The spheres were created by Saradominist mages.%@red@When held they boost faith and courage%@red@bringing out any innate goodness to ones heart%@red@illuminating the dark caverns with the light of saradomin%@red@bringing fear and pain to all who embrace the dark side.% %@red@My men are still repelled by 'ibans well', it seems as if%@red@there pure hearts bar them from entering%@red@ibans realm%@red@my turn has come, I dare not admit it to my loyal men%@red@But I fear for my soul"), true);
        })
    }
    pub fn handle_a_doll_of_iban<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::mes(&arr!([s("you carefully search the doll")]));
            Functions::delay_1(3).await;
            if player.get_cache().has_key(&s("poison_on_doll")) {
                Functions::mes(&arr!([s("Blood has been smeared onto the doll")]));
                Functions::delay_1(3).await;
            }
            if player.get_cache().has_key(&s("cons_on_doll")) {
                Functions::mes(&arr!([s("Crushed bones have been smeared onto the doll")]));
                Functions::delay_1(3).await;
            }
            if player.get_cache().has_key(&s("ash_on_doll")) {
                Functions::mes(&arr!([s("Burnt ash has been smeared onto the doll")]));
                Functions::delay_1(3).await;
            }
            if player.get_cache().has_key(&s("shadow_on_doll")) {
                Functions::mes(&arr!([s("A dark liquid has been poured over the doll")]));
                Functions::delay_1(3).await;
            }
            player.message(&s("the doll is made from old wood and cloth"));
            Functions::delay_1(4).await;
        })
    }
    pub fn handle_staff_of_iban<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::mes(&arr!([s("the staff is broken")]));
            Functions::delay_1(3).await;
            Functions::mes(&arr!([s("you must have a dark mage repair it")]));
            Functions::delay_1(3).await;
            player.message(&s("before it can be used"));
            Functions::delay_1(4).await;
        })
    }
    pub fn handle_nightshade<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            if player.get_carried_items().remove(&Item::new(ItemId::NIGHTSHADE.id())) == -1 {
                return;
            }
            player.message(&s("You eat the nightshade..."));
            Functions::say_3(player, &null(), &arr!([s("Ahhhh! what have I done !")])).await;
            player.damage(((Functions::get_current_level(player, Skill::HITS().get().id().unwrap()) as f64) * 0.166666666 + 14.0) as i32);
            player.message(&s("The nightshade was highly poisonous"));
        })
    }
    pub fn handle_shaman_robe<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            if player.get_quest_stage(ServerConstantsQuests::WATCHTOWER) == 8 || player.get_quest_stage(ServerConstantsQuests::WATCHTOWER) == 9 {
                player.message(&s("You search the robe"));
                if player.get_carried_items().has_catalog_id_2(ItemId::POWERING_CRYSTAL3.id(), &Optional::<Option<bool>>::empty()) {
                    Functions::mes(&arr!([s("You find nothing")]));
                    Functions::delay_1(3).await;
                } else if player.get_bank().has_item_id(ItemId::POWERING_CRYSTAL3.id()) {
                    Functions::say_3(player, &null(), &arr!([s("I already have this in my bank")])).await;
                } else {
                    Functions::mes(&arr!([s("You find a crystal wrapped in the folds of the material")]));
                    Functions::delay_1(3).await;
                    Functions::give(player, ItemId::POWERING_CRYSTAL3.id(), 1);
                }
            } else {
                Functions::mes(&arr!([s("You search the robe")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("You find nothing")]));
                Functions::delay_1(3).await;
            }
        })
    }
    pub fn handle_book_of_experimental_chemistry(&self, player: &Player) {
        ActionSender::send_box(player, &s("Volatile chemicals - Notes on experimental chemistry. % %In order to ease the mining Process, my colleagues and I decided we needed something stronger than picks to delve under the digsite. As I already had an intermediate knowledge of herblaw, I experimented on certain chemicals, and invented a compound of tremendous power, which, if subjected to a spark would literally explode. We used vials of this compound with great results, as it enabled us to reach further than ever before. Here is what I have left of the compound's recipe: % %1 measure of ammonium nitrate powder,% 1 measure of nitroglycerin,% 1 measure of ground charcoal.% 1 measure of ?% Unfortunately the last ingredient was not written down, but we understand that a certain root grows around these parts that was used to very good effect..."), true);
    }
    pub fn handle_level_one_certificate<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::say_3(player, &null(), &arr!([s("It says:"), s("The holder of this certificate has passed the level 1 exam in earth sciences")])).await;
        })
    }
    pub fn handle_level_two_certificate<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::say_3(player, &null(), &arr!([s("It says:"), s("The holder of this certificate has passed the level 2 exam in earth sciences")])).await;
        })
    }
    pub fn handle_level_three_certificate<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::say_3(player, &null(), &arr!([s("It says:"), s("The holder of this certificate has passed the level 3 exam in earth sciences")])).await;
        })
    }
    pub fn handle_digsite_scroll<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::say_3(player, &null(), &arr!([s("It says 'I give permission for the bearer to use the mineshafts on site"), s("Signed Terrance Balando, Archaeological expert, City of Varrock")])).await;
        })
    }
    pub fn handle_stone_tablet<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::say_3(player, &null(), &arr!([s("It says:"), s("Tremble mortal, before the altar of our dread lord zaros")])).await;
        })
    }
    pub fn handle_nulodions_notes(&self, player: &Player) {
        player.message(&s("the note reads...."));
        ActionSender::send_box(player, &s("Ammo for the dwarf multi cannon must be made from steel bars% %The bars must be heated in a furnace and used with the cannon ball mould.% %Due to the cannon ball's extreame weight only so many can be carried before one must rest"), true);
    }
    pub fn handle_dwarf_smithy_note(&self, player: &Player) {
        player.message(&s("the note reads...."));
        ActionSender::send_box(player, &s("How to obtain the Dragon Scale Mail% %Required Items:% %500 Dragon Metal Chains% 150 Chipped Dragon Scales% %Dragon metal chains can be smithed(req 90) from dragon metal bars (one bar -> 50 chains)% Speak to the dwarven smithy for details to obtain dragon bars% %Chipped dragon scales are crafted(req 90, chisel) from King Black Dragon scales% %One all items are prepared, seek out Wayne in Falador"), true);
    }
    pub fn handle_old_journal<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::mes(&arr!([s("the journal is old and covered in dust")]));
            Functions::delay_1(3).await;
            Functions::mes(&arr!([s("inside are several chapters...")]));
            Functions::delay_1(3).await;
            let chapter: i32 = Functions::multi(player, &arr!([s("intro"), s("iban"), s("the ressurection"), s("the four elements")])).await;
            let mut offset: i32 = 0;
            if chapter == 0 {
                self.read_journal_chapter(player, 0).await;
            } else if chapter == 1 {
                self.read_journal_chapter(player, 1).await;
            } else if chapter == 2 {
                self.read_journal_chapter(player, 2).await;
            } else if chapter == 3 {
                Functions::mes(&arr!([s("you turn to the page titled 'the four elements'")]));
                Functions::delay_1(3).await;
                Functions::mes(&arr!([s("there are four more chapters")]));
                Functions::delay_1(3).await;
                offset = Functions::multi(player, &arr!([s("flesh"), s("blood"), s("shadow"), s("conscience")])).await;
                if offset >= 0 && offset <= 3 {
                    self.read_journal_chapter(player, offset + 3).await;
                }
            }
        })
    }
    pub fn read_journal_chapter<'a>(&'a self, player: &'a Player, chapter: i32) -> Later<'a, ()> {
        Box::pin(async move {
            if chapter == 0 {
                player.message(&s("you turn to the page titled 'intro'"));
                ActionSender::send_box(player, &s("% %@red@Gather round, all ye followers of the dark arts.% %@red@Read carefully the words that I hereby inscribe,% %@red@as I detail the heady the brew that is responsible for my @red@% %@red@greatest creation yet. @red@I am Kardia, the most wretched % %@red@witch in all the land,scorned by beauty and the world.% %@red@See what I have created: @red@the most powerful force% %@red@of darkness ever to be seen in human form!"), true);
            } else if chapter == 1 {
                player.message(&s("you turn to the page titled 'iban'"));
                ActionSender::send_box(player, &s("@red@Iban was a Black Knight who had learned to fight under the%@red@great Darkquerius himself. Together they had taken on the @red@might of the White Knights, and the blood of a hundred @red@soldiers had been wiped from Iban's sword.% %@red@In many respects Iban was not so different from the White @red@Knights that he so mercilessly slaughtered: noble and @red@educated@red@ with a taste for the finer things in life. But there @red@was something that made him different: ambition. No, not @red@the simple desire to succeed or lead one's fellow @red@man. @red@This was an ambition that hungered for something beyond @red@the @red@mortal @red@realm"), true);
                let cont: i32 = Functions::multi(player, &arr!([s("continue reading"), s("close book")])).await;
                if cont == 0 {
                    ActionSender::send_box(player, &s("%@red@..that was almost godlike in its insatiability.% %@red@But therein lay the essence of his darkness. @red@At its most @red@base level, Iban's fundamental impulse@red@ was a desire to @red@control the hearts and minds of his fellow man.@red@ To take @red@them beyond the @red@pale of mere allegiance,@red@ and corrupt @red@them into a pure force for evil.% %@red@ This was the fantasy that chased him in his dreams. A @red@whole legion of soul-less beings, their minds demented @red@from the sheer power that he had channelled through to @red@them.%@red@But dreams was all they ever were.@red@ As a mere mortal- @red@heroic though he was- this @red@was an ambition that Iban was @red@unable to achieve. Meeting his demise in the White @red@Knights' now @red@famous Dawn Ascent, Iban died with the @red@bitter taste of @red@failure in his mouth. Little did he know that @red@his death was only the beginning."), true);
                }
            } else if chapter == 2 {
                player.message(&s("you turn to the page titled 'the ressurection'"));
                ActionSender::send_box(player, &s("% %@red@I knew of Iban's life, though of course we had never met.% %@red@And @red@using the power of my dark arts, I vowed @red@to % %@red@resurrect this @red@once great warrior. I would raise @red@him again,% %@red@to fulfill @red@the @red@promise of his human life: to be a% %@red@Master of the Undead."), true);
            } else if chapter == 3 {
                player.message(&s("you turn to the page titled 'flesh'"));
                ActionSender::send_box(player, &s("@red@Ibans Flesh% %@red@Taking a small doll to represent Iban, I smeared my effigy % %@red@with the four crucial elements that constitute a life.% %@red@Rooting around the desolate battlefield, I had been able to% %@red@steal a piece of Iban's cold flesh.% %@red@Now clasping some in my own hand, I smeared it over% %@red@my miniature idol, all the while chanting Iban's name."), true);
            } else if chapter == 4 {
                player.message(&s("you turn to the page titled 'blood'"));
                ActionSender::send_box(player, &s("@red@Ibans Blood% %@red@I also needed some blood. By now, Iban's body was just a% %@red@hardened vessel-his life blood had literally drained from % %@red@him. But these caverns are home to the giant spider,% %@red@a venomous creature that is known to feed on human % %@red@blood.  Killing one of these spiders, I wiped my carved doll % %@red@in its blood."), true);
            } else if chapter == 5 {
                player.message(&s("you turn to the page titled 'shadow'"));
                ActionSender::send_box(player, &s("@red@Ibans Shadow% %@red@Then came the hard part: recreating the parts of a man @red@that cannot be seen or touched: those intangible things @red@that are life itself. Using all the mystical force that I could @red@muster, I performed the ancient ritual of Incantia, a spell @red@so powerful that it nearly stole the life from my frail and @red@withered body. Opening my eyes again, I saw the three @red@demons that had been summoned. Standing in a triangle, @red@their energy @red@was focused on the doll. These demons @red@would be the keepers of @red@Iban's shadow. Black as night, @red@their shared spirit @red@would follow his undead body like an @red@angel of death."), true);
            } else if chapter == 6 {
                player.message(&s("you turn to the page titled 'conscience'"));
                ActionSender::send_box(player, &s("@red@Ibans conscience% %@red@Finally, I had to construct that most unique thing, the one @red@element which seperates man from every other beast- his @red@conscience. A zombie does not need a mind: his is a @red@mindless destruction, borne of simple bloodlust. But for all @red@of Iban's life, he himself choose to take the evil path- @red@driven by such a monstrous ambition. This is what gave @red@him such potential- potential that I would now harness to @red@the fullest."), true);
            }
            if chapter >= 3 && chapter <= 6 {
                Functions::mes(&arr!([s("there are four more chapters")]));
                Functions::delay_1(3).await;
                let chapter_opt: i32 = Functions::multi(player, &arr!([s("flesh"), s("blood"), s("shadow"), s("conscience")])).await;
                if chapter_opt >= 0 {
                    self.read_journal_chapter(player, chapter_opt + 3).await;
                }
            }
        })
    }
}
