// Translated from com.openrsc.server.plugins.authentic.misc.CrystalChest by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub CrystalChest(CrystalChestFields): Obj, "com.openrsc.server.plugins.authentic.misc.CrystalChest" [OpLocTrigger, UseLocTrigger] {
        crystal_chest: i32,
        crystal_chest_open: i32,
    }
    methods {
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, player, obj, command| CrystalChest::of(this).block_op_loc(player, obj, command);
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, player, obj, command| CrystalChest::of(this).on_op_loc(player, obj, command);
        USE_LOC_TRIGGER_BLOCK_USE_LOC: fn(&Obj, &Player, &GameObject, &Item) -> bool = |this, player, obj, item| CrystalChest::of(this).block_use_loc(player, obj, item);
        USE_LOC_TRIGGER_ON_USE_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Item) -> Later<'b, ()> = |this, player, obj, item| CrystalChest::of(this).on_use_loc(player, obj, item);
    }
}

impl CrystalChest {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        self.f().crystal_chest.set(248);
        self.f().crystal_chest_open.set(247);
    }
    pub fn block_op_loc(&self, player: &Player, obj: &GameObject, command: &Str) -> bool {
        return obj.get_id() == 248;
    }
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == 248 {
                player.message(&s("the chest is locked"));
            }
        })
    }
    pub fn block_use_loc(&self, player: &Player, obj: &GameObject, item: &Item) -> bool {
        return item.get_catalog_id() == ItemId::CRYSTAL_KEY.id() && obj.get_id() == 248;
    }
    pub fn on_use_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, item: &'a Item) -> Later<'a, ()> {
        Box::pin(async move {
            if item.get_catalog_id() == ItemId::CRYSTAL_KEY.id() && obj.get_id() == 248 {
                if player.get_carried_items().remove(&Item::new(ItemId::CRYSTAL_KEY.id())) == -1 {
                    return;
                }
                let respawn_time: i32 = 1000;
                player.message(&s("you unlock the chest with your key"));
                Functions::changeloc_3(obj, respawn_time, 247);
                player.message(&s("You find some treasure in the chest"));
                let loot: List<Item> = List::<Item>::new();
                loot.add(&Item::new_int_int(ItemId::UNCUT_DRAGONSTONE.id(), 1));
                let percent: i32 = DataConversions::random(0, 10000);
                if percent < 26 {
                    loot.add(&Item::new_int_int(ItemId::RUNE_PLATE_MAIL_LEGS.id(), 1));
                } else if percent < 132 {
                    loot.add(&Item::new_int_int(ItemId::ADAMANTITE_SQUARE_SHIELD.id(), 1));
                } else if percent < 407 {
                    loot.add(&Item::new_int_int(ItemId::IRON_ORE_CERTIFICATE.id(), 30));
                } else if percent < 733 {
                    loot.add(&Item::new_int_int(ItemId::TOOTH_KEY_HALF.id(), 1));
                    loot.add(&Item::new_int_int(ItemId::COINS.id(), 750));
                } else if percent < 1084 {
                    loot.add(&Item::new_int_int(ItemId::RUNITE_BAR.id(), 3));
                } else if percent < 1451 {
                    loot.add(&Item::new_int_int(ItemId::LOOP_KEY_HALF.id(), 1));
                    loot.add(&Item::new_int_int(ItemId::COINS.id(), 750));
                } else if percent < 1874 {
                    loot.add(&Item::new_int_int(ItemId::RUBY.id(), 2));
                    loot.add(&Item::new_int_int(ItemId::DIAMOND.id(), 2));
                } else if percent < 2529 {
                    loot.add(&Item::new_int_int(ItemId::COAL_CERTIFICATE.id(), 20));
                } else if percent < 3302 {
                    loot.add(&Item::new_int_int(ItemId::FIRE_RUNE.id(), 50));
                    loot.add(&Item::new_int_int(ItemId::WATER_RUNE.id(), 50));
                    loot.add(&Item::new_int_int(ItemId::AIR_RUNE.id(), 50));
                    loot.add(&Item::new_int_int(ItemId::EARTH_RUNE.id(), 50));
                    loot.add(&Item::new_int_int(ItemId::MIND_RUNE.id(), 50));
                    loot.add(&Item::new_int_int(ItemId::BODY_RUNE.id(), 50));
                    loot.add(&Item::new_int_int(ItemId::DEATH_RUNE.id(), 10));
                    loot.add(&Item::new_int_int(ItemId::NATURE_RUNE.id(), 10));
                    loot.add(&Item::new_int_int(ItemId::CHAOS_RUNE.id(), 10));
                    loot.add(&Item::new_int_int(ItemId::LAW_RUNE.id(), 10));
                    loot.add(&Item::new_int_int(ItemId::COSMIC_RUNE.id(), 10));
                } else if percent < 4359 {
                    loot.add(&Item::new_int_int(ItemId::RAW_SWORDFISH_CERTIFICATE.id(), 1));
                    loot.add(&Item::new_int_int(ItemId::COINS.id(), 1000));
                } else if percent < 8328 {
                    loot.add(&Item::new_int_int(ItemId::SPINACH_ROLL.id(), 1));
                    loot.add(&Item::new_int_int(ItemId::COINS.id(), 2000));
                }
                for i in loot.each() {
                    if i.get_amount() > 1 && !i.get_def(&player.get_world()).is_stackable() {
                        {
                            let mut x: i32 = 0;
                            while x < i.get_amount() {
                                player.get_carried_items().get_inventory().add(&Item::new_int_int(i.get_catalog_id(), 1));
                                x += 1;
                            }
                        }
                    } else {
                        player.get_carried_items().get_inventory().add(&i);
                    }
                }
            }
        })
    }
}
