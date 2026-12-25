// Translated from com.openrsc.server.plugins.authentic.skills.agility.AgilityUtils by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub AgilityUtils(AgilityUtilsFields): Obj, "com.openrsc.server.plugins.authentic.skills.agility.AgilityUtils" [] {
    }
    methods {
    }
}

impl AgilityUtils {
    pub fn new() -> Self {
        let this = Self::create();
        this.init();
        this
    }
    pub fn init(&self) {
    }
    pub fn completed_obstacle(player: &Player, id: i32, obstacles: &Set<Option<i32>>, last_obstacle: Option<i32>, bonus: i32) {
        if player.get_attribute::<Object>(&s("obstaclesDone")).is_null() {
            if id == last_obstacle.unwrap() {
                player.set_attribute(&s("obstaclesDone"), &Set::<Option<i32>>::new().obj());
            } else {
                player.set_attribute(&s("obstaclesDone"), &Set::<Option<i32>>::new_collection(&Arrays::as_list(&arr!([Some(id)]))).obj());
            }
        } else {
            let obstacles_done: Set<Option<i32>> = player.get_attribute_2(&s("obstaclesDone"), &Set::<Option<i32>>::new());
            if obstacles.contains(&Some(id)) {
                obstacles_done.add(&Some(id));
                player.set_attribute(&s("obstaclesDone"), &obstacles_done.obj());
            } else if id == last_obstacle.unwrap() && obstacles_done.contains_all(&obstacles.list()) {
                player.inc_exp(Skill::AGILITY().get().id().unwrap(), bonus, true);
                player.set_attribute(&s("obstaclesDone"), &Set::<Option<i32>>::new().obj());
            }
        }
    }
    pub fn has_done_obstacle(player: &Player, id: i32, obstacles: &Set<Option<i32>>) -> bool {
        return !player.get_attribute::<Object>(&s("obstaclesDone")).is_null() && player.get_attribute_2(&s("obstaclesDone"), &Set::<Option<i32>>::new()).contains(&Some(id));
    }
    pub fn set_next_obstacle(player: &Player, id: i32, obstacle_order: &Array<i32>, bonus: i32) {
        if player.get_attribute_2(&s("nextObstacle"), &Some(-1)).unwrap() == -1 {
            if id == obstacle_order.at(0) {
                player.set_attribute(&s("nextObstacle"), &obstacle_order.at(1).obj());
            } else {
                player.set_attribute(&s("nextObstacle"), &obstacle_order.at(0).obj());
            }
        } else {
            if player.get_attribute::<Object>(&s("nextObstacle")).cast::<Option<i32>>().unwrap() != id {
                player.set_attribute(&s("nextObstacle"), &obstacle_order.at(0).obj());
            } else {
                {
                    let mut i: i32 = 0;
                    while i < obstacle_order.len() {
                        if obstacle_order.at(i) == id {
                            if i == obstacle_order.len() - 1 {
                                player.inc_exp(Skill::AGILITY().get().id().unwrap(), bonus, true);
                                player.set_attribute(&s("nextObstacle"), &obstacle_order.at(0).obj());
                                break;
                            }
                            player.set_attribute(&s("nextObstacle"), &obstacle_order.at(i + 1).obj());
                            break;
                        }
                        i += 1;
                    }
                }
            }
        }
    }
}
