// Translated from com.openrsc.server.net.rsc.handlers.SleepHandler by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub SleepHandler(SleepHandlerFields): Obj, "com.openrsc.server.net.rsc.handlers.SleepHandler" [PayloadProcessor] {
    }
    methods {
        PAYLOAD_PROCESSOR_PROCESS_ABSTRACTSTRUCT_PLAYER: fn(&Obj, &AbstractStruct, &Player) = |this, payload, player| SleepHandler::of(this).process_abstractstruct_player(&payload.cast(), player);
    }
}

impl SleepHandler {
    pub fn process_abstractstruct_player(&self, payload: &SleepStruct, player: &Player) {
        if !player.is_sleeping() {
            return;
        }
        let mut sleep_word: Str = null();
        sleep_word = payload.f().sleep_word.get().trim();
        if sleep_word.equals_ignore_case(&s("-null-")) {
            player.increment_sleep_tries();
            player.get_world().get_server().get_game_event_handler().add(&SleepHandlerSingleEvent1::new(self, &player.get_world(), player, player.get_incorrect_sleep_times() * 1000, &s("Guess Sleep Word")));
        } else {
            let mut correct_word: Str = null();
            let mut know_correct_word: bool = true;
            let mut cur_sleepword: PrerenderedSleepword = null();
            if !player.f().queued_sleepword.get().is_null() {
                cur_sleepword = player.f().queued_sleepword.get();
            } else {
                if CaptchaGenerator::usingPrerenderedSleepwords().get() {
                    cur_sleepword = CaptchaGenerator::prerenderedSleepwords().get().get(player.get_prerendered_sleepword_index());
                } else {
                    know_correct_word = false;
                }
            }
            if know_correct_word && (CaptchaGenerator::usingPrerenderedSleepwords().get() || !player.f().queued_sleepword.get().is_null() && CaptchaGenerator::usingPrerenderedSleepwordsSpecial().get()) {
                know_correct_word = cur_sleepword.f().know_the_correct_word.get();
                if know_correct_word {
                    correct_word = cur_sleepword.f().correct_word.get();
                } else {
                    correct_word = s("-null-");
                }
            } else {
                correct_word = player.get_sleepword();
            }
            if sleep_word.equals_ignore_case(&correct_word) || !know_correct_word {
                if !player.f().queued_sleepword.get().is_null() {
                    let result1: Result<Flow<()>, Throwable> = attempt(|| {
                        player.f().queued_sleepword_sender.get().message(&cat!("@whi@", player.get_username(), " correctly guessed @cya@", sleep_word, "@whi@ for sleepword @cya@", cur_sleepword.f().filename.get()));
                        Flow::Next
                    });
                    match result1 {
                        Ok(Flow::Next) => {}
                        Ok(_) => unreachable!(),
                        Err(thrown) => {
                            {
                                let ex = thrown;
                            }
                        }
                    }
                    player.f().queued_sleepword.set(null());
                }
                ActionSender::send_wake_up(player, true, false);
                player.reset_sleep_tries();
                if player.get_cache().has_key(&s("tutorial")) && player.get_cache().get_int(&s("tutorial")) == 85 {
                    player.get_cache().set(&s("tutorial"), 86);
                }
            } else {
                if !player.f().queued_sleepword.get().is_null() {
                    let result2: Result<Flow<()>, Throwable> = attempt(|| {
                        player.f().queued_sleepword_sender.get().message(&cat!("@whi@", player.get_username(), " incorrectly guessed @cya@", sleep_word, "@whi@ for sleepword @cya@", cur_sleepword.f().filename.get()));
                        Flow::Next
                    });
                    match result2 {
                        Ok(Flow::Next) => {}
                        Ok(_) => unreachable!(),
                        Err(thrown) => {
                            {
                                let ex = thrown;
                            }
                        }
                    }
                    if player.get_incorrect_sleep_times() > 2 {
                        player.f().queued_sleepword.set(null());
                        ActionSender::send_wake_up(player, true, false);
                        player.reset_sleep_tries();
                        return;
                    }
                }
                ActionSender::send_incorrect_sleepword(player);
                player.increment_sleep_tries();
                if player.get_incorrect_sleep_times() > 5 {
                    player.get_world().send_mod_announcement(&cat!(player.get_username(), " has failed sleeping captcha ", player.get_incorrect_sleep_times(), " times!"));
                }
                player.get_world().get_server().get_game_event_handler().add(&SleepHandlerSingleEvent2::new(self, &player.get_world(), player, player.get_incorrect_sleep_times() * 1000, &s("Guess Sleep Word")));
            }
        }
    }
}

class! {
    pub SleepHandlerSingleEvent1(SleepHandlerSingleEvent1Fields): SingleEvent, "com.openrsc.server.net.rsc.handlers.SleepHandler$1" [] {
        outer: SleepHandler,
    }
    methods {
        SINGLE_EVENT_ACTION: fn(&Obj) = |this| SleepHandlerSingleEvent1::of(this).action();
    }
}

impl SleepHandlerSingleEvent1 {
    pub fn new(outer: &SleepHandler, world: &World, owner: &Player, delay: i32, descriptor: &Str) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.init(world, owner, delay, descriptor);
        this
    }
    pub fn init(&self, world: &World, owner: &Player, delay: i32, descriptor: &Str) {
        SingleEvent::init(self, world, owner, delay, descriptor);
    }
    pub fn action(&self) {
        ActionSender::send_enter_sleep(&self.get_owner());
    }
}

class! {
    pub SleepHandlerSingleEvent2(SleepHandlerSingleEvent2Fields): SingleEvent, "com.openrsc.server.net.rsc.handlers.SleepHandler$2" [] {
        outer: SleepHandler,
    }
    methods {
        SINGLE_EVENT_ACTION: fn(&Obj) = |this| SleepHandlerSingleEvent2::of(this).action();
    }
}

impl SleepHandlerSingleEvent2 {
    pub fn new(outer: &SleepHandler, world: &World, owner: &Player, delay: i32, descriptor: &Str) -> Self {
        let this = Self::create();
        this.f().outer.set(outer.clone());
        this.init(world, owner, delay, descriptor);
        this
    }
    pub fn init(&self, world: &World, owner: &Player, delay: i32, descriptor: &Str) {
        SingleEvent::init(self, world, owner, delay, descriptor);
    }
    pub fn action(&self) {
        ActionSender::send_enter_sleep(&self.get_owner());
    }
}
