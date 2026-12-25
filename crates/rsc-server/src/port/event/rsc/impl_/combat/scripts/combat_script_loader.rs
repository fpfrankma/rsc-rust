// Translated from com.openrsc.server.event.rsc.impl.combat.scripts.CombatScriptLoader by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub CombatScriptLoader(CombatScriptLoaderFields): Obj, "com.openrsc.server.event.rsc.impl.combat.scripts.CombatScriptLoader" [] {
        combat_scripts: Map<Str, CombatScript>,
        combat_start_scripts: Map<Str, OnCombatStartScript>,
        combat_aggro_scripts: Map<Str, CombatAggroScript>,
        combat_side_effect_scripts: Map<Str, CombatSideEffectScript>,
        server: Server,
        loader: PluginJarLoader,
    }
    methods {
    }
}

impl CombatScriptLoader {
    pub fn new(server: &Server) -> Self {
        let this = Self::create();
        this.init(server);
        this
    }
    pub fn init(&self, server: &Server) {
        self.f().combat_scripts.set(Map::<Str, CombatScript>::new());
        self.f().combat_start_scripts.set(Map::<Str, OnCombatStartScript>::new());
        self.f().combat_aggro_scripts.set(Map::<Str, CombatAggroScript>::new());
        self.f().combat_side_effect_scripts.set(Map::<Str, CombatSideEffectScript>::new());
        self.f().server.set(server.clone());
        self.f().loader.set(PluginJarLoader::new());
    }
    pub fn load_combat_scripts(&self) {
        load_combat_scripts(self)
    }
    pub fn check_and_execute_combat_script(&self, attacker: &Mob, victim: &Mob) {
        for script in self.f().combat_scripts.get().values().each() {
            if script.should_execute(attacker, victim) {
                script.execute_script(attacker, victim);
            }
        }
    }
    pub fn check_and_execute_on_start_combat_script(&self, attacker: &Mob, victim: &Mob) {
        let result1: Result<Flow<()>, Throwable> = attempt(|| {
            for script in self.f().combat_start_scripts.get().values().each() {
                if script.should_execute(attacker, victim) {
                    script.execute_script(attacker, victim);
                }
            }
            Flow::Next
        });
        match result1 {
            Ok(Flow::Next) => {}
            Ok(_) => unreachable!(),
            Err(thrown) => {
                {
                    let e = thrown;
                }
            }
        }
    }
    pub fn check_and_execute_combat_side_effect_script(&self, attacker: &Mob, victim: &Mob) {
        for script in self.f().combat_side_effect_scripts.get().values().each() {
            if script.should_execute(attacker, victim) {
                script.execute_script(attacker, victim);
            }
        }
    }
    pub fn check_and_execute_combat_aggro_script_npc_player(&self, npc: &Npc, player: &Player) {
        let result1: Result<Flow<()>, Throwable> = attempt(|| {
            for script in self.f().combat_aggro_scripts.get().values().each() {
                if script.should_execute(npc, player) {
                    script.execute_script(npc, player);
                }
            }
            Flow::Next
        });
        match result1 {
            Ok(Flow::Next) => {}
            Ok(_) => unreachable!(),
            Err(thrown) => {
                {
                    let e = thrown;
                }
            }
        }
    }
    pub fn check_and_execute_combat_aggro_script(&self, npc: &Npc, mob: &Mob) {
        let result1: Result<Flow<()>, Throwable> = attempt(|| {
            for script in self.f().combat_aggro_scripts.get().values().each() {
                if script.should_execute(npc, mob) {
                    script.execute_script(npc, mob);
                }
            }
            Flow::Next
        });
        match result1 {
            Ok(Flow::Next) => {}
            Ok(_) => unreachable!(),
            Err(thrown) => {
                {
                    let e = thrown;
                }
            }
        }
    }
    pub fn load(&self) {
        let result1: Result<Flow<()>, Throwable> = attempt(|| {
            self.load_combat_scripts();
            Flow::Next
        });
        match result1 {
            Ok(Flow::Next) => {}
            Ok(_) => unreachable!(),
            Err(thrown) => {
                if thrown.is_a("ClassNotFoundException") || thrown.is_a("InstantiationException") || thrown.is_a("IllegalAccessException") {
                    let e = thrown;
                } else if thrown.is_a("NoSuchMethodException") || thrown.is_a("InvocationTargetException") {
                    let e = thrown;
                } else { throw(thrown) }
            }
        }
    }
    pub fn unload(&self) {
        self.f().combat_scripts.get().clear();
        self.f().combat_start_scripts.get().clear();
        self.f().combat_aggro_scripts.get().clear();
        self.f().combat_side_effect_scripts.get().clear();
    }
    pub fn get_server(&self) -> Server {
        return self.f().server.get();
    }
}
