// Translated from com.openrsc.server.plugins.authentic.misc.PickFromTree by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub PickFromTree(PickFromTreeFields): Obj, "com.openrsc.server.plugins.authentic.misc.PickFromTree" [OpLocTrigger] {
        banana_tree_id: i32,
        empty_banana_tree_id: i32,
        pineapple_tree_id: i32,
        empty_pineapple_tree_id: i32,
    }
    methods {
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, player, obj, command| PickFromTree::of(this).block_op_loc(player, obj, command);
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, player, obj, command| PickFromTree::of(this).on_op_loc(player, obj, command);
    }
}

impl PickFromTree {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        self.f().banana_tree_id.set(183);
        self.f().empty_banana_tree_id.set(184);
        self.f().pineapple_tree_id.set(430);
        self.f().empty_pineapple_tree_id.set(431);
    }
    pub fn block_op_loc(&self, player: &Player, obj: &GameObject, command: &Str) -> bool {
        return obj.get_id() == 183 || obj.get_id() == 184 || obj.get_id() == 430 || obj.get_id() == 431;
    }
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            if obj.get_id() == 183 || obj.get_id() == 430 {
                let mut repeat: i32 = 1;
                Functions::startbatch(repeat);
                self.batch_tree_pick(player, obj).await;
            }
            if obj.get_id() == 184 || obj.get_id() == 431 {
                player.message(&cat!("there are no ", self.get_fruit_name(obj.get_id()), "s left on the tree"));
            }
        })
    }
    pub fn batch_tree_pick<'a>(&'a self, player: &'a Player, tree: &'a GameObject) -> Later<'a, ()> {
        Box::pin(async move {
            let mut fruit_count: i32 = 1;
            if player.get_cache().has_key(&cat!(self.get_fruit_name(tree.get_id()), "_pick")) {
                fruit_count = player.get_cache().get_int(&cat!(self.get_fruit_name(tree.get_id()), "_pick")) + 1;
            }
            player.get_cache().set(&cat!(self.get_fruit_name(tree.get_id()), "_pick"), fruit_count);
            Functions::give(player, self.get_fruit_id(tree.get_id()), 1);
            if self.is_tree_empty(tree.get_id(), fruit_count) {
                if tree.get_id() == 183 {
                    player.message(&s("you pick the last banana"));
                }
                Functions::changeloc_3(tree, 640 * 750, self.get_empty_tree_id(tree.get_id()));
                player.get_cache().remove(&cat!(self.get_fruit_name(tree.get_id()), "_pick"));
                return;
            } else {
                player.message(&cat!("you pick a ", self.get_fruit_name(tree.get_id())));
            }
            Functions::delay().await;
            Functions::updatebatch();
            if !Functions::ifinterrupted() && !Functions::isbatchcomplete() {
                self.batch_tree_pick(player, tree).await;
            }
        })
    }
    pub fn get_total_picks(&self, tree_id: i32) -> i32 {
        if tree_id == 183 {
            return 5;
        }
        if tree_id == 430 {
            return 4;
        }
        return -1;
    }
    pub fn is_tree_empty(&self, tree_id: i32, fruit_count: i32) -> bool {
        if tree_id == 183 && fruit_count >= self.get_total_picks(tree_id) || tree_id == 430 && fruit_count >= self.get_total_picks(tree_id) {
            return true;
        }
        return false;
    }
    pub fn get_fruit_name(&self, tree_id: i32) -> Str {
        if tree_id == 183 || tree_id == 184 {
            return s("banana");
        } else if tree_id == 430 || tree_id == 431 {
            return s("pineapple");
        }
        return s("");
    }
    pub fn get_fruit_id(&self, tree_id: i32) -> i32 {
        if tree_id == 183 {
            return ItemId::BANANA.id();
        } else if tree_id == 430 {
            return ItemId::FRESH_PINEAPPLE.id();
        }
        return -1;
    }
    pub fn get_empty_tree_id(&self, tree_id: i32) -> i32 {
        if tree_id == 183 {
            return 184;
        }
        if tree_id == 430 {
            return 431;
        }
        return -1;
    }
}
