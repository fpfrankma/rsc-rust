// Translated from com.openrsc.server.plugins.authentic.npcs.TaskPlugin by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub TaskPlugin(TaskPluginFields): Obj, "com.openrsc.server.plugins.authentic.npcs.TaskPlugin" [TalkNpcTrigger, OpLocTrigger] {
    }
    methods {
        OP_LOC_TRIGGER_ON_OP_LOC: for<'b> fn(&'b Obj, &'b Player, &'b GameObject, &'b Str) -> Later<'b, ()> = |this, player, obj, command| TaskPlugin::of(this).on_op_loc(player, obj, command);
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| TaskPlugin::of(this).on_talk_npc(player, n);
        OP_LOC_TRIGGER_BLOCK_OP_LOC: fn(&Obj, &Player, &GameObject, &Str) -> bool = |this, player, obj, command| TaskPlugin::of(this).block_op_loc(player, obj, command);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| TaskPlugin::of(this).block_talk_npc(player, n);
    }
}

impl TaskPlugin {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn on_op_loc<'a>(&'a self, player: &'a Player, obj: &'a GameObject, command: &'a Str) -> Later<'a, ()> {
        Box::pin(async move {
            let available_tasks: List<Achievement> = player.get_world().get_server().get_achievement_system().get_available_quests_for_entity(player, obj);
            if available_tasks.size() > 1 {
                player.message(&s("You can get multiple tasks from this object"));
                let menu: Menu = Menu::new();
                for task in available_tasks.each() {
                    menu.add_option(&TaskPluginOption1::new(self, &task.get_name()));
                }
                menu.show_menu(player).await;
            } else if available_tasks.size() == 1 {
            }
        })
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            let available_tasks: List<Achievement> = player.get_world().get_server().get_achievement_system().get_available_quests_for_entity(player, n);
            if available_tasks.size() > 1 {
                player.message(&s("You can get multiple tasks from this character"));
                let menu: Menu = Menu::new();
                for task in available_tasks.each() {
                    menu.add_option(&TaskPluginOption2::new(self, &task.get_name()));
                }
                menu.show_menu(player).await;
            } else if available_tasks.size() == 1 {
            }
        })
    }
    pub fn block_op_loc(&self, player: &Player, obj: &GameObject, command: &Str) -> bool {
        return player.get_world().get_server().get_achievement_system().get_available_quests_for_entity(player, obj).size() > 0;
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return player.get_world().get_server().get_achievement_system().get_available_quests_for_entity(player, n).size() > 0;
    }
}

class! {
    pub TaskPluginOption1(TaskPluginOption1Fields): MenuOption, "com.openrsc.server.plugins.authentic.npcs.TaskPlugin$1" [] {
        outer: TaskPlugin,
    }
    methods {
        MENU_OPTION_ACTION: fn(&Obj) = |this| TaskPluginOption1::of(this).action();
    }
}

impl TaskPluginOption1 {
    pub fn new(outer: &TaskPlugin, string: &Str) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.init(string);
        this
    }
    pub fn init(&self, string: &Str) {
        MenuOption::init(self, string);
    }
    pub fn action(&self) {
    }
}

class! {
    pub TaskPluginOption2(TaskPluginOption2Fields): MenuOption, "com.openrsc.server.plugins.authentic.npcs.TaskPlugin$2" [] {
        outer: TaskPlugin,
    }
    methods {
        MENU_OPTION_ACTION: fn(&Obj) = |this| TaskPluginOption2::of(this).action();
    }
}

impl TaskPluginOption2 {
    pub fn new(outer: &TaskPlugin, string: &Str) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.init(string);
        this
    }
    pub fn init(&self, string: &Str) {
        MenuOption::init(self, string);
    }
    pub fn action(&self) {
    }
}
