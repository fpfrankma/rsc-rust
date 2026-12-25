// Translated from com.openrsc.server.plugins.menu.Menu by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub Menu(MenuFields): Obj, "com.openrsc.server.plugins.menu.Menu" [] {
        options: List<MenuOption>,
    }
    methods {
    }
}

impl Menu {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        self.f().options.set(List::<MenuOption>::new());
    }
    pub fn add_option(&self, option: &MenuOption) -> Menu {
        self.f().options.get().add(option);
        return self.clone();
    }
    pub fn show_menu<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            let option: Array<Str> = Array::<Str>::new(self.f().options.get().size());
            let mut i: i32 = 0;
            for opt in self.f().options.get().each() {
                option.set(i, opt.get_option());
                i += 1;
            }
            player.set_menu(self);
            ActionSender::send_menu(player, &option);
            let start: i64 = System::current_time_millis();
            while System::current_time_millis() - start <= 19500 && !player.get_menu().is_null() && player.get_option() == -1 {
                Functions::delay().await;
            }
            self.do_reply(player).await;
        })
    }
    pub fn do_reply<'a>(&'a self, player: &'a Player) -> Later<'a, ()> {
        Box::pin(async move {
            let i: i32 = player.get_option();
            if i >= 0 && i <= self.f().options.get().size() {
                let option: MenuOption = self.f().options.get().get(i);
                if !option.is_null() {
                    Functions::say_3(player, &null(), &arr!([option.get_option()])).await;
                    option.action();
                }
            }
        })
    }
    pub fn handle_reply(&self, player: &Player, i: i32) {
        player.set_option(i);
        player.reset_menu_handler();
    }
}
