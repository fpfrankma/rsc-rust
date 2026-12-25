// Translated from com.openrsc.server.net.rsc.handlers.SecuritySettingsHandler by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub SecuritySettingsHandler(SecuritySettingsHandlerFields): Obj, "com.openrsc.server.net.rsc.handlers.SecuritySettingsHandler" [PayloadProcessor] {
    }
    methods {
        PAYLOAD_PROCESSOR_PROCESS_ABSTRACTSTRUCT_PLAYER: fn(&Obj, &AbstractStruct, &Player) = |this, payload, player| SecuritySettingsHandler::of(this).process_abstractstruct_player(&payload.cast(), player);
    }
}

impl SecuritySettingsHandler {
    pub fn process_abstractstruct_player(&self, payload: &SecuritySettingsStruct, player: &Player) {
        let mut player_id: i32 = 0;
        let mut contact_details: PlayerContactDetails = null();
        'cases1: {
            match payload.get_opcode().cast::<OpcodeIn>().checked() {
                OpcodeIn::CHANGE_PASS => {
                    player.get_world().get_server().get_packet_filter().should_allow_login(&player.get_current_ip(), true);
                    if !payload.f().passwords.get().is_null() {
                        let password_change_request: PasswordChangeRequest = PasswordChangeRequest::new(&player.get_world().get_server(), &player.get_channel(), player, &payload.f().passwords.get().at(0), &payload.f().passwords.get().at(1));
                        player.get_world().get_server().get_login_executor().add(&password_change_request);
                    }
                    break 'cases1;
                }
                OpcodeIn::CANCEL_RECOVERY_REQUEST => {
                    player_id = player.get_database_id();
                    if player_id == -1 {
                        return;
                    }
                    let recovery_data: PlayerRecoveryQuestions = player.get_world().get_server().get_database().get_player_change_recovery_data(player.get_id());
                    if recovery_data.is_null() || DataConversions::get_days_since_time(Some(recovery_data.f().date_set.get())) >= 14 {
                        return;
                    }
                    player.get_world().get_server().get_database().cancel_recovery_change_request(player_id);
                    ActionSender::send_message(player, &s("You no longer have pending recovery question changes."));
                }
                OpcodeIn::CHANGE_RECOVERY_REQUEST => {
                    if System::current_time_millis() - player.get_current_login() <= 2000 {
                        return;
                    }
                    let recovery_questions: PlayerRecoveryQuestions = player.get_world().get_server().get_database().get_player_change_recovery_data(player.get_id());
                    if recovery_questions.is_null() || DataConversions::get_days_since_time(Some(recovery_questions.f().date_set.get())) >= 14 {
                        ActionSender::send_recovery_screen(player);
                    } else {
                        ActionSender::send_message(player, &s("You have pending recovery questions to get applied"));
                    }
                }
                OpcodeIn::CHANGE_DETAILS_REQUEST => {
                    contact_details = player.get_world().get_server().get_database().get_contact_details(player.get_id());
                    if contact_details.is_null() || DataConversions::get_days_since_time(Some(contact_details.f().date_modified.get())) >= 1 {
                        ActionSender::send_details_screen(player);
                    } else {
                        ActionSender::send_message(player, &s("You have modified your details within 24 hours"));
                    }
                }
                OpcodeIn::SET_RECOVERY => {
                    if !player.is_changing_recovery() {
                        player.set_suspicious_player(true, &s("player recovery questions packet without changing recovery"));
                        return;
                    }
                    player.set_changing_recovery(false);
                    player.get_world().get_server().get_packet_filter().should_allow_login(&player.get_current_ip(), true);
                    if !payload.f().questions.get().is_null() && !payload.f().answers.get().is_null() {
                        let recovery_change_request: RecoveryChangeRequest = RecoveryChangeRequest::new(&player.get_world().get_server(), &player.get_channel(), player, &payload.f().questions.get(), &payload.f().answers.get());
                        player.get_world().get_server().get_login_executor().add(&recovery_change_request);
                    }
                    break 'cases1;
                }
                OpcodeIn::SET_DETAILS => {
                    if !player.is_changing_details() {
                        player.set_suspicious_player(true, &s("player contact details packet without change details"));
                        return;
                    }
                    player.set_changing_details(false);
                    let mut full_name: Str = null();
                    let mut zip_code: Str = null();
                    let mut country: Str = null();
                    let mut email: Str = null();
                    if payload.f().details.get().is_null() {
                        return;
                    }
                    full_name = payload.f().details.get().at(0);
                    zip_code = payload.f().details.get().at(1);
                    country = payload.f().details.get().at(2);
                    email = DataConversions::max_len_string(&payload.f().details.get().at(3), 255, false);
                    player_id = player.get_database_id();
                    if player_id == -1 {
                        return;
                    }
                    if !email.trim().equals(&s("")) && !DataConversions::is_valid_email_address(&email.trim()) {
                        ActionSender::send_message(player, &s("Could not set details, invalid email!"));
                        return;
                    }
                    contact_details = player.get_world().get_server().get_database().get_contact_details(player_id);
                    if contact_details.is_null() {
                        let new_contact_details: PlayerContactDetails = PlayerContactDetails::new();
                        new_contact_details.f().username.set(player.get_username());
                        new_contact_details.f().full_name.set(DataConversions::max_len_string(&full_name, 100, true));
                        new_contact_details.f().zip_code.set(DataConversions::max_len_string(&zip_code, 10, true));
                        new_contact_details.f().country.set(DataConversions::max_len_string(&country, 100, true));
                        new_contact_details.f().email.set(email.trim());
                        new_contact_details.f().date_modified.set(System::current_time_millis() / 1000);
                        new_contact_details.f().ip.set(player.get_current_ip());
                        player.get_world().get_server().get_database().new_contact_details(player_id, &new_contact_details);
                        ActionSender::send_message(player, &s("Your contact details were successfully set!"));
                    } else {
                        full_name = DataConversions::update_if_empty(&full_name, &contact_details.f().full_name.get());
                        zip_code = DataConversions::update_if_empty(&zip_code, &contact_details.f().zip_code.get());
                        country = DataConversions::update_if_empty(&country, &contact_details.f().country.get());
                        email = DataConversions::update_if_empty(&email, &contact_details.f().email.get());
                        let new_contact_details: PlayerContactDetails = PlayerContactDetails::new();
                        new_contact_details.f().username.set(player.get_username());
                        new_contact_details.f().full_name.set(DataConversions::max_len_string(&full_name, 100, true));
                        new_contact_details.f().zip_code.set(DataConversions::max_len_string(&zip_code, 10, true));
                        new_contact_details.f().country.set(DataConversions::max_len_string(&country, 100, true));
                        new_contact_details.f().email.set(email.trim());
                        new_contact_details.f().date_modified.set(System::current_time_millis() / 1000);
                        new_contact_details.f().ip.set(player.get_current_ip());
                        player.get_world().get_server().get_database().update_contact_details(player_id, &new_contact_details);
                        ActionSender::send_message(player, &s("Your contact details were successfully updated!"));
                    }
                }
                _ => {}
            }
        }
    }
}
