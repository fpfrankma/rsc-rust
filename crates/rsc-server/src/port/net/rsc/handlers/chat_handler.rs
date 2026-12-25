// Translated from com.openrsc.server.net.rsc.handlers.ChatHandler by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub ChatHandler(ChatHandlerFields): Obj, "com.openrsc.server.net.rsc.handlers.ChatHandler" [PayloadProcessor] {
    }
    methods {
        PAYLOAD_PROCESSOR_PROCESS_ABSTRACTSTRUCT_PLAYER: fn(&Obj, &AbstractStruct, &Player) = |this, payload, sender| ChatHandler::of(this).process_abstractstruct_player(&payload.cast(), sender);
    }
}

impl ChatHandler {
    pub fn process_abstractstruct_player(&self, payload: &ChatStruct, sender: &Player) {
        if sender.is_muted() {
            if !sender.is_shadow_muted() {
                sender.message(&cat!("You have been ", if sender.get_mute_expires() == -1 { s("permanently") } else { s("temporarily") }, " muted."));
                if sender.get_mute_expires() != -1 {
                    sender.message(&cat!("This mute will expire in ", sender.get_minutes_mute_left(), " minutes."));
                    sender.message(&s("To prevent further mutes please read the rules"));
                }
            }
        }
        if !sender.has_elevated_priveledges() && sender.get_location().on_tutorial_island() {
            sender.message(&s("Once you finish the tutorial, typing here sends messages to nearby players"));
        }
        let mut message: Str = payload.f().message.get();
        let baby_mode_filtered: bool = sender.is_baby_mode_filtered();
        let muted_chat: bool = (sender.get_location().on_tutorial_island() || sender.is_muted() || baby_mode_filtered) && !sender.has_elevated_priveledges();
        if !muted_chat {
            message = MessageFilter::filter(sender, &message, &s("public chat"));
        }
        if baby_mode_filtered {
            sender.message(&s("Sorry, but someone we banned for breaking our rules is actively throwing a tantrum right now."));
            sender.message(&cat!("New accounts are not allowed to speak until they've reached ", 0, " total level during this time."));
        }
        if !sender.f().speak_tongues.get() {
            message = DataConversions::upper_case_all_first(&DataConversions::strip_bad_characters(&message));
        } else {
            message = DataConversions::speak_tongues(&message);
        }
        let mut chat_message: ChatMessage = null();
        if !sender.get_possessing().is_null() {
            if sender.get_possessing().is::<Player>() && sender.is_admin() {
                chat_message = ChatMessage::new_player_string_boolean(&sender.get_possessing().cast::<Player>(), &message, muted_chat);
                if !chat_message.get_message_string().trim().starts_with(&s("::")) {
                    sender.get_possessing().get_update_flags().set_chat_message(&chat_message);
                }
            } else if sender.get_possessing().is::<Npc>() {
                chat_message = ChatMessage::new_mob_string_mob(&sender.get_possessing().cast::<Npc>(), &message, &null());
                sender.get_possessing().get_update_flags().set_chat_message(&chat_message);
            }
        }
        if chat_message.is_null() {
            chat_message = ChatMessage::new_player_string_boolean(sender, &message, muted_chat);
            sender.get_update_flags().set_chat_message(&chat_message);
            sender.get_update_flags().set_plugin_chat_message(false);
        }
        if muted_chat {
            if sender.is_muted() {
            }
            return;
        }
        sender.get_world().add_entry_to_snapshots(&Chatlog::new(&sender.get_username(), &chat_message.get_message_string()));
    }
}
