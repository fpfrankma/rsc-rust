// Translated from com.openrsc.server.plugins.authentic.minigames.kittencare.KittenMessageSolver by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub KittenMessageSolver(KittenMessageSolverFields): Obj, "com.openrsc.server.plugins.authentic.minigames.kittencare.KittenMessageSolver" [] {
    }
    methods {
    }
}

impl KittenMessageSolver {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn messages_combined(hunger_gauge: i32, loneliness_gauge: i32) -> List<Str> {
        let messages: List<Str> = List::<Str>::new();
        let hunger_messages: List<Str> = KittenMessageSolver::messages_hunger(hunger_gauge);
        let loneliness_messages: List<Str> = KittenMessageSolver::messages_loneliness(loneliness_gauge);
        if hunger_gauge >= 4 * KittenToCat::BASE_FACTOR {
            return hunger_messages.clone();
        } else if loneliness_gauge >= 4 * KittenToCat::BASE_FACTOR {
            return loneliness_messages.clone();
        }
        messages.add(&hunger_messages.get(0));
        for message in loneliness_messages.each() {
            messages.add(&message);
        }
        for message in hunger_messages.sub_list(1, hunger_messages.size()).each() {
            messages.add(&message);
        }
        return messages.clone();
    }
    pub fn messages_hunger(hunger_gauge: i32) -> List<Str> {
        let messages: List<Str> = List::<Str>::new();
        let hunger_enum: KittenIndicator = KittenMessageSolver::resolve_hunger(hunger_gauge);
        if hunger_enum.get_signal().is_present() {
            messages.add(&hunger_enum.get_signal().get());
        }
        if hunger_enum.get_interpretation().is_present() {
            messages.add_all(&Arrays::as_list(&hunger_enum.get_interpretation().get()));
        }
        return messages.clone();
    }
    pub fn messages_loneliness(loneliness_gauge: i32) -> List<Str> {
        let messages: List<Str> = List::<Str>::new();
        let loneliness_enum: KittenIndicator = KittenMessageSolver::resolve_loneliness(loneliness_gauge);
        if loneliness_enum.get_signal().is_present() {
            messages.add(&loneliness_enum.get_signal().get());
        }
        if loneliness_enum.get_interpretation().is_present() {
            messages.add_all(&Arrays::as_list(&loneliness_enum.get_interpretation().get()));
        }
        return messages.clone();
    }
    pub fn resolve_loneliness(loneliness_gauge: i32) -> KittenIndicator {
        let mut loneliness_enum: KittenIndicator = null();
        if loneliness_gauge < KittenToCat::BASE_FACTOR {
            loneliness_enum = KittenIndicator::KITTEN_NONE;
        } else if loneliness_gauge < 2 * KittenToCat::BASE_FACTOR {
            loneliness_enum = KittenIndicator::KITTEN_LONELINESS_1;
        } else if loneliness_gauge < 3 * KittenToCat::BASE_FACTOR {
            loneliness_enum = KittenIndicator::KITTEN_LONELINESS_2;
        } else if loneliness_gauge < 4 * KittenToCat::BASE_FACTOR {
            loneliness_enum = KittenIndicator::KITTEN_LONELINESS_3;
        } else {
            loneliness_enum = KittenIndicator::KITTEN_LONELINESS_4;
        }
        return loneliness_enum;
    }
    pub fn resolve_hunger(hunger_gauge: i32) -> KittenIndicator {
        let mut hunger_enum: KittenIndicator = null();
        if hunger_gauge < KittenToCat::BASE_FACTOR {
            hunger_enum = KittenIndicator::KITTEN_NONE;
        } else if hunger_gauge < 2 * KittenToCat::BASE_FACTOR {
            hunger_enum = KittenIndicator::KITTEN_HUNGER_1;
        } else if hunger_gauge < 3 * KittenToCat::BASE_FACTOR {
            hunger_enum = KittenIndicator::KITTEN_HUNGER_2;
        } else if hunger_gauge < 4 * KittenToCat::BASE_FACTOR {
            hunger_enum = KittenIndicator::KITTEN_HUNGER_3;
        } else {
            hunger_enum = KittenIndicator::KITTEN_HUNGER_4;
        }
        return hunger_enum;
    }
}
