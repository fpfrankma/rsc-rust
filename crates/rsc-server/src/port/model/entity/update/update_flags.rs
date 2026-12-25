// Translated from com.openrsc.server.model.entity.update.UpdateFlags by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub UpdateFlags(UpdateFlagsFields): Obj, "com.openrsc.server.model.entity.update.UpdateFlags" [] {
        action_bubble: Shared<Bubble>,
        action_bubble_npc: Shared<BubbleNpc>,
        appearance_changed: Shared<bool>,
        chat_message: Shared<ChatMessage>,
        plugin_chat_message: Shared<bool>,
        wield: Shared<Wield>,
        wield2: Shared<Wield>,
        skull: Shared<Skull>,
        damage: Shared<Damage>,
        hp_update: Shared<HpUpdate>,
        projectile: Shared<Projectile>,
    }
    methods {
        TO_STRING: fn(&Obj) -> Str = |this| UpdateFlags::of(this).to_string();
    }
}

impl UpdateFlags {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        self.f().action_bubble.set(Shared::<Bubble>::new());
        self.f().action_bubble_npc.set(Shared::<BubbleNpc>::new());
        self.f().appearance_changed.set(Shared::<bool>::new_boolean(true));
        self.f().chat_message.set(Shared::<ChatMessage>::new());
        self.f().plugin_chat_message.set(Shared::<bool>::new_boolean(false));
        self.f().wield.set(Shared::<Wield>::new());
        self.f().wield2.set(Shared::<Wield>::new());
        self.f().skull.set(Shared::<Skull>::new());
        self.f().damage.set(Shared::<Damage>::new());
        self.f().hp_update.set(Shared::<HpUpdate>::new());
        self.f().projectile.set(Shared::<Projectile>::new());
    }
    pub fn get_action_bubble(&self) -> Shared<Bubble> {
        return self.f().action_bubble.get();
    }
    pub fn get_action_bubble_npc(&self) -> Shared<BubbleNpc> {
        return self.f().action_bubble_npc.get();
    }
    pub fn set_action_bubble(&self, bubble: &Bubble) {
        self.f().action_bubble.get().set(bubble);
    }
    pub fn get_appearance_changed(&self) -> Shared<bool> {
        return self.f().appearance_changed.get();
    }
    pub fn set_appearance_changed(&self, b: bool) {
        self.f().appearance_changed.get().set(b);
    }
    pub fn get_chat_message(&self) -> ChatMessage {
        return self.f().chat_message.get().get();
    }
    pub fn set_chat_message(&self, message: &ChatMessage) {
        self.f().chat_message.get().set(message);
    }
    pub fn set_plugin_chat_message(&self, pcm: bool) {
        self.f().plugin_chat_message.get().set(pcm);
    }
    pub fn is_plugin_chat_message(&self) -> Shared<bool> {
        return self.f().plugin_chat_message.get();
    }
    pub fn get_damage(&self) -> Shared<Damage> {
        return self.f().damage.get();
    }
    pub fn get_skull(&self) -> Shared<Skull> {
        return self.f().skull.get();
    }
    pub fn get_wield(&self) -> Shared<Wield> {
        return self.f().wield.get();
    }
    pub fn get_wield2(&self) -> Shared<Wield> {
        return self.f().wield2.get();
    }
    pub fn get_hp_update(&self) -> Shared<HpUpdate> {
        return self.f().hp_update.get();
    }
    pub fn set_damage(&self, damage: &Damage) {
        self.f().damage.get().set(damage);
    }
    pub fn get_projectile(&self) -> Shared<Projectile> {
        return self.f().projectile.get();
    }
    pub fn set_projectile(&self, projectile: &Projectile) {
        self.f().projectile.get().set(projectile);
    }
    pub fn has_appearance_changed(&self) -> bool {
        return self.get_appearance_changed().get();
    }
    pub fn has_bubble(&self) -> bool {
        return !self.get_action_bubble().get().is_null();
    }
    pub fn has_bubble_npc(&self) -> bool {
        return !self.get_action_bubble_npc().get().is_null();
    }
    pub fn has_chat_message(&self) -> bool {
        return !self.get_chat_message().is_null();
    }
    pub fn has_fired_projectile(&self) -> bool {
        return !self.get_projectile().get().is_null();
    }
    pub fn has_taken_damage(&self) -> bool {
        return !self.get_damage().get().is_null();
    }
    pub fn has_skulled(&self) -> bool {
        return !self.get_skull().get().is_null();
    }
    pub fn changed_wield(&self) -> bool {
        return !self.get_wield().get().is_null();
    }
    pub fn changed_wield2(&self) -> bool {
        return !self.get_wield2().get().is_null();
    }
    pub fn has_taken_hp_update(&self) -> bool {
        return !self.get_hp_update().get().is_null();
    }
    pub fn reset(&self) {
        self.f().projectile.get().set(&null::<Projectile>());
        self.f().action_bubble.get().set(&null::<Bubble>());
        self.f().damage.get().set(&null::<Damage>());
        self.f().skull.get().set(&null::<Skull>());
        self.f().wield.get().set(&null::<Wield>());
        self.f().hp_update.get().set(&null::<HpUpdate>());
        self.f().projectile.get().set(&null::<Projectile>());
        self.f().chat_message.get().set(&null::<ChatMessage>());
        self.f().plugin_chat_message.get().set(false);
        self.f().appearance_changed.get().set(false);
    }
    pub fn to_string(&self) -> Str {
        return cat!("UpdateFlags{actionBubble=", self.f().action_bubble.get(), ", actionBubbleNpc=", self.f().action_bubble_npc.get(), ", appearanceChanged=", self.f().appearance_changed.get(), ", chatMessage=", self.f().chat_message.get(), ", pluginChatMessage=", self.f().plugin_chat_message.get(), ", damage=", self.f().damage.get(), ", skull=", self.f().skull.get(), ", wield=", self.f().wield.get(), ", hpUpdate=", self.f().hp_update.get(), ", projectile=", self.f().projectile.get(), ch('}'));
    }
}
