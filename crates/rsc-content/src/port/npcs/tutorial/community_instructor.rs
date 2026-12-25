// Translated from com.openrsc.server.plugins.authentic.npcs.tutorial.CommunityInstructor by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub CommunityInstructor(CommunityInstructorFields): Obj, "com.openrsc.server.plugins.authentic.npcs.tutorial.CommunityInstructor" [TalkNpcTrigger] {
        how_to_communicate: Str,
        are_there_rules: Str,
        goodbye: Str,
        global_chat: Str,
    }
    methods {
        TALK_NPC_TRIGGER_ON_TALK_NPC: for<'b> fn(&'b Obj, &'b Player, &'b Npc) -> Later<'b, ()> = |this, player, n| CommunityInstructor::of(this).on_talk_npc(player, n);
        TALK_NPC_TRIGGER_BLOCK_TALK_NPC: fn(&Obj, &Player, &Npc) -> bool = |this, player, n| CommunityInstructor::of(this).block_talk_npc(player, n);
    }
}

impl CommunityInstructor {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
        self.f().how_to_communicate.set(s("How can I communicate with other players?"));
        self.f().are_there_rules.set(s("Are there rules on ingame behaviour?"));
        self.f().goodbye.set(s("goodbye then"));
        self.f().global_chat.set(s("Is there a global chat?"));
    }
    pub fn on_talk_npc<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::npcsay(player, n, &arr!([s("You're almost ready to go out into the main game area"), s("When you get out there"), s("You will be able to interact with thousands of other players")])).await;
            let options: List<Str> = self.create_multi_menu(&self.f().goodbye.get());
            let menu: i32 = Functions::multi_3(player, n, &options.to_array()).await;
            if menu == 0 {
                self.communicate_dialogue(player, n).await;
            } else if menu == 1 {
                self.behaviour_dialogue(player, n).await;
            } else {
            }
        })
    }
    pub fn communicate_dialogue<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::npcsay(player, n, &arr!([s("typing in the game window will bring up chat"), s("Which players in the nearby area will be able to see"), s("If you want to speak to a particular friend anywhere in the game"), s("You will be able to select the smiley face icon"), s("then click to add a friend, and type in your friend's name"), s("If that player is logged in on the same world as you"), s("their name will go green"), s("If they are logged in on a different world their name will go yellow"), s("clicking on their name will allow you to send a message")])).await;
            let options: List<Str> = self.create_multi_menu(&self.f().how_to_communicate.get());
            let menu: i32 = Functions::multi_3(player, n, &options.to_array()).await;
            if options.get(menu).equals(&self.f().are_there_rules.get()) {
                self.behaviour_dialogue(player, n).await;
            } else if options.get(menu).equals(&self.f().goodbye.get()) {
                Functions::npcsay(player, n, &arr!([s("Good luck")])).await;
                if player.get_cache().has_key(&s("tutorial")) && player.get_cache().get_int(&s("tutorial")) < 100 {
                    player.get_cache().set(&s("tutorial"), 100);
                }
            } else {
            }
        })
    }
    pub fn behaviour_dialogue<'a>(&'a self, player: &'a Player, n: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            Functions::npcsay(player, n, &arr!([s("Yes you should read the rules of conduct on our front page"), s("To make sure you do nothing to get yourself banned"), s("but as general guide always try to be courteous to people in game"), s("Remember the people in the game are real people somewhere"), s("With real feelings"), s("If you go round being abusive or causing trouble"), s("your character could quickly be the one in trouble")])).await;
            let options: List<Str> = self.create_multi_menu(&self.f().are_there_rules.get());
            let menu: i32 = Functions::multi_3(player, n, &options.to_array()).await;
            if options.get(menu).equals(&self.f().how_to_communicate.get()) {
                self.communicate_dialogue(player, n).await;
            } else if options.get(menu).equals(&self.f().goodbye.get()) {
                Functions::npcsay(player, n, &arr!([s("Good luck")])).await;
                if player.get_cache().has_key(&s("tutorial")) && player.get_cache().get_int(&s("tutorial")) < 100 {
                    player.get_cache().set(&s("tutorial"), 100);
                }
            } else {
            }
        })
    }
    pub fn global_chat_dialog<'a>(&'a self, player: &'a Player, npc: &'a Npc) -> Later<'a, ()> {
        Box::pin(async move {
            let global_cooldown_seconds: i32 = 15000 / 1000;
            let minutes: i32 = global_cooldown_seconds / 60;
            let seconds: i32 = global_cooldown_seconds % 60;
            let mut cooldown: Str = s("");
            if global_cooldown_seconds > 0 {
                if minutes > 0 {
                    cooldown = cat!(cooldown, cat!(minutes, " minutes"));
                    if seconds > 0 {
                        cooldown = cat!(cooldown, cat!(" and ", seconds, " seconds"));
                    }
                } else {
                    cooldown = cat!(cooldown, cat!(seconds, " seconds"));
                }
            }
            let global_total_level: i32 = 150;
            Functions::npcsay(player, npc, &arr!([s("Why yes"), s("You can talk to everyone on the server at once"), s("All you have to do is start your message with ::g"), s("There are a couple caveats though"), s("Firstly, you cannot use global chat until you leave this island")])).await;
            if global_total_level > 0 {
                Functions::npcsay(player, npc, &arr!([cat!("Secondly, you must reach a total skill level of ", global_total_level, " to speak in global chat")])).await;
            }
            Functions::npcsay(player, npc, &arr!([s("And lastly, remember that everyone can see your messages!"), s("Make sure that you're following all the rules and behaving yourself"), s("Nobody wants to see spam in global chat either, I'm sure you'll agree")])).await;
            if global_cooldown_seconds > 0 {
                Functions::npcsay(player, npc, &arr!([s("To help alleviate this..."), cat!("...players can only send global chat messages every ", cooldown)])).await;
            }
            let options: List<Str> = self.create_multi_menu(&self.f().global_chat.get());
            let menu: i32 = Functions::multi_3(player, npc, &options.to_array()).await;
            if options.get(menu).equals(&self.f().how_to_communicate.get()) {
                self.communicate_dialogue(player, npc).await;
            } else if options.get(menu).equals(&self.f().are_there_rules.get()) {
                self.behaviour_dialogue(player, npc).await;
            } else if options.get(menu).equals(&self.f().goodbye.get()) {
                Functions::npcsay(player, npc, &arr!([s("Good luck")])).await;
                if player.get_cache().has_key(&s("tutorial")) && player.get_cache().get_int(&s("tutorial")) < 100 {
                    player.get_cache().set(&s("tutorial"), 100);
                }
            }
        })
    }
    pub fn create_multi_menu(&self, just_selected: &Str) -> List<Str> {
        let options: List<Str> = List::<Str>::new();
        options.add(&self.f().how_to_communicate.get());
        options.add(&self.f().are_there_rules.get());
        options.add(&self.f().goodbye.get());
        options.remove(just_selected);
        return options.clone();
    }
    pub fn block_talk_npc(&self, player: &Player, n: &Npc) -> bool {
        return n.get_id() == NpcId::COMMUNITY_INSTRUCTOR.id();
    }
}
