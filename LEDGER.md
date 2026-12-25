# What the comparisons reach

Written by `oracle/server/cover.sh`; do not edit. It plays every script of `oracle/server/diff.sh` and notes which
translated code runs. What ran in a script whose output is the same as the original's is right at least there.
What never ran is only known to compile. The functions that never ran are in `target/cover/never.txt`.

| Part | Functions | Lines | |
|---|---|---|---|
| **rsc-content** | 3634 of 4193 | 58873 of 69635 | 84% |
| rsc-content . | 1 of 1 | 385 of 385 | 100% |
| rsc-content defaults | 52 of 90 | 1258 of 1654 | 76% |
| rsc-content itemactions | 132 of 151 | 1958 of 2383 | 82% |
| rsc-content minigames/barcrawl | 9 of 10 | 100 of 109 | 91% |
| rsc-content minigames/fishingtrawler | 34 of 36 | 382 of 417 | 91% |
| rsc-content minigames/gnomeball | 58 of 61 | 519 of 564 | 92% |
| rsc-content minigames/gnomebar | 35 of 38 | 565 of 632 | 89% |
| rsc-content minigames/gnomerestaurant | 47 of 50 | 829 of 945 | 87% |
| rsc-content minigames/kittencare | 39 of 44 | 364 of 418 | 87% |
| rsc-content minigames/mage_arena | 53 of 60 | 741 of 878 | 84% |
| rsc-content misc | 221 of 250 | 2093 of 2690 | 77% |
| rsc-content npcs | 60 of 85 | 646 of 1093 | 59% |
| rsc-content npcs/alkharid | 58 of 68 | 729 of 812 | 89% |
| rsc-content npcs/ardougne/east | 67 of 84 | 563 of 684 | 82% |
| rsc-content npcs/ardougne/west | 40 of 44 | 662 of 749 | 88% |
| rsc-content npcs/barbarian | 14 of 16 | 126 of 141 | 89% |
| rsc-content npcs/brimhaven | 28 of 32 | 252 of 280 | 90% |
| rsc-content npcs/catherby | 27 of 35 | 331 of 380 | 87% |
| rsc-content npcs/draynor | 10 of 11 | 291 of 438 | 66% |
| rsc-content npcs/dwarvenmine | 19 of 23 | 150 of 215 | 69% |
| rsc-content npcs/edgeville | 10 of 14 | 77 of 130 | 59% |
| rsc-content npcs/entrana | 14 of 18 | 121 of 141 | 85% |
| rsc-content npcs/falador | 39 of 47 | 348 of 424 | 82% |
| rsc-content npcs/gnomevillage | 6 of 8 | 52 of 61 | 85% |
| rsc-content npcs/grandtree | 44 of 56 | 396 of 458 | 86% |
| rsc-content npcs/gutanoth | 10 of 14 | 60 of 78 | 76% |
| rsc-content npcs/hemenster | 5 of 7 | 28 of 36 | 77% |
| rsc-content npcs/karamja | 12 of 14 | 100 of 112 | 89% |
| rsc-content npcs/khazard | 13 of 15 | 97 of 110 | 88% |
| rsc-content npcs/lostcity | 18 of 22 | 118 of 141 | 83% |
| rsc-content npcs/lumbridge | 23 of 25 | 256 of 278 | 92% |
| rsc-content npcs/portsarim | 62 of 81 | 608 of 914 | 66% |
| rsc-content npcs/rimmington | 4 of 4 | 18 of 19 | 94% |
| rsc-content npcs/seers | 21 of 21 | 265 of 272 | 97% |
| rsc-content npcs/shilo | 52 of 63 | 627 of 753 | 83% |
| rsc-content npcs/taverly | 19 of 25 | 119 of 150 | 79% |
| rsc-content npcs/tutorial | 81 of 88 | 626 of 782 | 80% |
| rsc-content npcs/varrock | 142 of 165 | 1718 of 2242 | 76% |
| rsc-content npcs/wilderness/banditcamp | 11 of 15 | 84 of 102 | 82% |
| rsc-content npcs/yanille | 54 of 61 | 491 of 569 | 86% |
| rsc-content quests/free | 258 of 314 | 4684 of 5497 | 85% |
| rsc-content quests/members | 544 of 622 | 12690 of 14276 | 88% |
| rsc-content quests/members/digsite | 75 of 82 | 1558 of 1736 | 89% |
| rsc-content quests/members/grandtree | 29 of 31 | 1256 of 1438 | 87% |
| rsc-content quests/members/legendsquest/mechanism | 47 of 47 | 608 of 674 | 90% |
| rsc-content quests/members/legendsquest/npcs | 119 of 139 | 2517 of 2961 | 85% |
| rsc-content quests/members/legendsquest/npcs/shop | 10 of 14 | 62 of 80 | 77% |
| rsc-content quests/members/legendsquest/obstacles | 48 of 49 | 1507 of 1677 | 89% |
| rsc-content quests/members/shilovillage | 60 of 63 | 1675 of 1810 | 92% |
| rsc-content quests/members/touristtrap | 120 of 145 | 3232 of 3659 | 88% |
| rsc-content quests/members/undergroundpass/mechanism | 17 of 17 | 190 of 218 | 87% |
| rsc-content quests/members/undergroundpass/npcs | 57 of 58 | 810 of 849 | 95% |
| rsc-content quests/members/undergroundpass/obstacles | 113 of 113 | 1526 of 1638 | 93% |
| rsc-content quests/members/watchtower | 91 of 94 | 1594 of 1755 | 90% |
| rsc-content shared | 25 of 39 | 343 of 442 | 77% |
| rsc-content shared/constants | 62 of 64 | 257 of 270 | 95% |
| rsc-content shared/model | 11 of 11 | 40 of 40 | 100% |
| rsc-content skills/agility | 34 of 37 | 700 of 1053 | 66% |
| rsc-content skills/cooking | 20 of 20 | 398 of 452 | 88% |
| rsc-content skills/crafting | 47 of 50 | 943 of 1332 | 70% |
| rsc-content skills/firemaking | 14 of 20 | 97 of 229 | 42% |
| rsc-content skills/fishing | 17 of 19 | 227 of 332 | 68% |
| rsc-content skills/fletching | 22 of 22 | 395 of 454 | 87% |
| rsc-content skills/herblaw | 15 of 19 | 450 of 671 | 67% |
| rsc-content skills/mining | 24 of 28 | 359 of 465 | 77% |
| rsc-content skills/prayer | 4 of 4 | 38 of 42 | 90% |
| rsc-content skills/smithing | 42 of 44 | 673 of 894 | 75% |
| rsc-content skills/thieving | 41 of 48 | 634 of 718 | 88% |
| rsc-content skills/woodcutting | 24 of 28 | 257 of 334 | 76% |
| **rsc-server** | 2915 of 3405 | 29475 of 37028 | 79% |
| rsc-server . | 57 of 61 | 1050 of 1422 | 73% |
| rsc-server constants | 120 of 123 | 6141 of 6234 | 98% |
| rsc-server content | 24 of 31 | 168 of 245 | 68% |
| rsc-server content/minigame/fishingtrawler | 33 of 38 | 335 of 427 | 78% |
| rsc-server database | 68 of 101 | 546 of 776 | 70% |
| rsc-server database/struct_ | 24 of 37 | 87 of 143 | 60% |
| rsc-server event | 10 of 12 | 35 of 47 | 74% |
| rsc-server event/custom | 7 of 27 | 46 of 264 | 17% |
| rsc-server event/rsc | 53 of 55 | 245 of 280 | 87% |
| rsc-server event/rsc/handler | 18 of 18 | 89 of 104 | 85% |
| rsc-server event/rsc/impl_ | 26 of 28 | 361 of 383 | 94% |
| rsc-server event/rsc/impl_/combat | 32 of 33 | 375 of 444 | 84% |
| rsc-server event/rsc/impl_/combat/scripts | 16 of 21 | 90 of 150 | 60% |
| rsc-server event/rsc/impl_/combat/scripts/all | 53 of 60 | 367 of 487 | 75% |
| rsc-server event/rsc/impl_/projectile | 67 of 81 | 602 of 827 | 72% |
| rsc-server external | 226 of 241 | 1016 of 1091 | 93% |
| rsc-server io | 8 of 8 | 305 of 477 | 63% |
| rsc-server login | 43 of 72 | 285 of 646 | 44% |
| rsc-server model | 203 of 247 | 1603 of 2175 | 73% |
| rsc-server model/action | 21 of 22 | 87 of 94 | 92% |
| rsc-server model/container | 138 of 157 | 1129 of 1585 | 71% |
| rsc-server model/entity | 195 of 228 | 1132 of 1411 | 80% |
| rsc-server model/entity/npc | 93 of 106 | 863 of 1003 | 86% |
| rsc-server model/entity/player | 414 of 473 | 2389 of 3053 | 78% |
| rsc-server model/entity/update | 59 of 63 | 228 of 241 | 94% |
| rsc-server model/snapshot | 6 of 6 | 22 of 22 | 100% |
| rsc-server model/states | 4 of 8 | 56 of 81 | 69% |
| rsc-server model/struct_ | 6 of 12 | 28 of 57 | 49% |
| rsc-server model/world | 88 of 101 | 605 of 767 | 78% |
| rsc-server model/world/region | 38 of 44 | 246 of 290 | 84% |
| rsc-server net | 22 of 27 | 204 of 258 | 79% |
| rsc-server net/rsc | 85 of 95 | 1226 of 1554 | 78% |
| rsc-server net/rsc/enums | 0 of 2 | 0 of 199 | 0% |
| rsc-server net/rsc/generators/impl_ | 5 of 7 | 397 of 448 | 88% |
| rsc-server net/rsc/handlers | 139 of 159 | 3398 of 4308 | 78% |
| rsc-server net/rsc/parsers/impl_ | 6 of 10 | 331 of 523 | 63% |
| rsc-server net/rsc/struct_ | 3 of 3 | 8 of 8 | 100% |
| rsc-server net/rsc/struct_/incoming | 56 of 58 | 230 of 238 | 96% |
| rsc-server net/rsc/struct_/outgoing | 102 of 108 | 464 of 488 | 95% |
| rsc-server plugins | 143 of 161 | 1111 of 1495 | 74% |
| rsc-server plugins/menu | 0 of 9 | 0 of 55 | 0% |
| rsc-server plugins/triggers | 56 of 68 | 224 of 340 | 65% |
| rsc-server service | 33 of 36 | 263 of 320 | 82% |
| rsc-server util | 25 of 35 | 318 of 580 | 54% |
| rsc-server util/checked | 0 of 1 | 0 of 5 | 0% |
| rsc-server util/languages | 5 of 5 | 28 of 29 | 96% |
| rsc-server util/rsc | 85 of 107 | 742 of 954 | 77% |

## Each script

| Script | Functions | Lines | |
|---|---|---|---|
| defaults/default | 34 of 72 | 207 of 364 | 56% |
| defaults/door_action | 13 of 13 | 867 of 1068 | 81% |
| defaults/ladders | 5 of 5 | 184 of 222 | 82% |
| itemactions/arrav_inv_use_on_player | 3 of 4 | 11 of 29 | 37% |
| itemactions/cactus | 4 of 7 | 33 of 70 | 47% |
| itemactions/cow | 4 of 4 | 24 of 24 | 100% |
| itemactions/drinkables | 28 of 29 | 538 of 599 | 89% |
| itemactions/eating | 9 of 10 | 278 of 359 | 77% |
| itemactions/event_party_chest | 3 of 8 | 12 of 69 | 17% |
| itemactions/inv_action | 39 of 40 | 611 of 638 | 95% |
| itemactions/inv_item_poisoning | 6 of 6 | 55 of 64 | 85% |
| itemactions/inv_use_on_item | 8 of 8 | 183 of 198 | 92% |
| itemactions/pot_flour | 6 of 7 | 37 of 72 | 51% |
| itemactions/refill | 6 of 6 | 51 of 53 | 96% |
| itemactions/sand_pit | 5 of 5 | 35 of 38 | 92% |
| itemactions/seers_party_chest | 3 of 7 | 15 of 57 | 26% |
| itemactions/soil_mound | 3 of 5 | 11 of 43 | 25% |
| itemactions/spinning_wheel | 5 of 5 | 64 of 70 | 91% |
| minigames/barcrawl/alfred_grimhand_bar_crawl | 9 of 10 | 100 of 109 | 91% |
| minigames/fishingtrawler/bailing_bucket | 4 of 4 | 20 of 27 | 74% |
| minigames/fishingtrawler/exit_barrel | 4 of 4 | 24 of 24 | 100% |
| minigames/fishingtrawler/fill_hole | 4 of 4 | 21 of 23 | 91% |
| minigames/fishingtrawler/inspect_net | 4 of 4 | 37 of 37 | 100% |
| minigames/fishingtrawler/murphy | 12 of 14 | 172 of 196 | 87% |
| minigames/fishingtrawler/trawler_catch | 6 of 6 | 108 of 110 | 98% |
| minigames/gnomeball/gnome_ball | 26 of 28 | 234 of 252 | 92% |
| minigames/gnomeball/gnome_field | 6 of 7 | 49 of 60 | 81% |
| minigames/gnomeball/gnome_npcs | 26 of 26 | 236 of 252 | 93% |
| minigames/gnomebar/drink_mixing | 7 of 7 | 90 of 108 | 83% |
| minigames/gnomebar/gnome_bar | 18 of 21 | 363 of 401 | 90% |
| minigames/gnomebar/gnome_bartending | 10 of 10 | 112 of 123 | 91% |
| minigames/gnomerestaurant/gnome_cooking | 12 of 12 | 172 of 190 | 90% |
| minigames/gnomerestaurant/gnome_mixing | 7 of 7 | 83 of 109 | 76% |
| minigames/gnomerestaurant/gnome_restaurant | 18 of 21 | 451 of 507 | 88% |
| minigames/gnomerestaurant/gnome_slice | 4 of 4 | 81 of 95 | 85% |
| minigames/gnomerestaurant/swamp_toads | 6 of 6 | 42 of 44 | 95% |
| minigames/kittencare/kitten_indicator | 3 of 3 | 19 of 19 | 100% |
| minigames/kittencare/kitten_message_solver | 5 of 7 | 62 of 77 | 80% |
| minigames/kittencare/kitten_state | 11 of 12 | 56 of 61 | 91% |
| minigames/kittencare/kitten_to_cat | 20 of 22 | 227 of 261 | 86% |
| minigames/mage_arena/chamber_guardian | 5 of 7 | 59 of 68 | 86% |
| minigames/mage_arena/gundai | 7 of 7 | 68 of 97 | 70% |
| minigames/mage_arena/lundail | 5 of 7 | 31 of 40 | 77% |
| minigames/mage_arena/mage_arena | 36 of 39 | 583 of 673 | 86% |
| misc/bones | 8 of 10 | 81 of 134 | 60% |
| misc/cannon | 18 of 18 | 229 of 253 | 90% |
| misc/casket | 4 of 4 | 49 of 57 | 85% |
| misc/christmas_cracker | 5 of 10 | 24 of 70 | 34% |
| misc/coal_trucks | 7 of 7 | 53 of 55 | 96% |
| misc/crystal_chest | 6 of 6 | 83 of 90 | 92% |
| misc/cut_web | 6 of 7 | 39 of 73 | 53% |
| misc/dead_tree | 4 of 4 | 20 of 20 | 100% |
| misc/disk_of_returning | 4 of 5 | 21 of 28 | 75% |
| misc/dragonstone_amulet | 7 of 7 | 122 of 133 | 91% |
| misc/dummy | 4 of 4 | 46 of 48 | 95% |
| misc/exit_portal | 4 of 5 | 31 of 119 | 26% |
| misc/halloween_cracker | 4 of 17 | 15 of 108 | 13% |
| misc/hopper | 6 of 6 | 38 of 52 | 73% |
| misc/lady_of_the_waves | 5 of 5 | 53 of 55 | 96% |
| misc/leafy_palm_tree | 4 of 4 | 23 of 24 | 95% |
| misc/magic_guild_portals | 5 of 5 | 30 of 31 | 96% |
| misc/magical_pool | 4 of 4 | 31 of 34 | 91% |
| misc/magical_pool_custom | 3 of 4 | 11 of 71 | 15% |
| misc/muddy_chest | 6 of 6 | 45 of 47 | 95% |
| misc/necromancer | 15 of 18 | 70 of 94 | 74% |
| misc/panning | 12 of 12 | 156 of 164 | 95% |
| misc/pick | 6 of 6 | 39 of 45 | 86% |
| misc/pick_from_tree | 9 of 10 | 70 of 93 | 75% |
| misc/random_objects | 4 of 4 | 139 of 179 | 77% |
| misc/salarin_the_twisted_mage_ai | 4 of 4 | 27 of 30 | 90% |
| misc/sewer_valve | 4 of 4 | 92 of 97 | 94% |
| misc/sheep | 5 of 5 | 36 of 37 | 97% |
| misc/sinister_chest | 6 of 6 | 47 of 49 | 95% |
| misc/sleeping | 6 of 6 | 36 of 37 | 97% |
| misc/spirit_trees | 8 of 8 | 125 of 133 | 93% |
| misc/strange_barrels | 15 of 16 | 124 of 134 | 92% |
| misc/zamorak | 13 of 13 | 88 of 96 | 91% |
| npcs/alkharid/border_guard | 7 of 7 | 63 of 65 | 96% |
| npcs/alkharid/gem_trader | 5 of 7 | 41 of 51 | 80% |
| npcs/alkharid/kebab_seller | 4 of 4 | 34 of 35 | 97% |
| npcs/alkharid/louie_legs | 6 of 8 | 43 of 52 | 82% |
| npcs/alkharid/ranael_skirt | 5 of 7 | 39 of 48 | 81% |
| npcs/alkharid/shantay_pass_npcs | 18 of 20 | 383 of 418 | 91% |
| npcs/alkharid/silk_trader | 4 of 4 | 52 of 58 | 89% |
| npcs/alkharid/tanner | 4 of 4 | 36 of 38 | 94% |
| npcs/alkharid/zeke_scimitars | 5 of 7 | 38 of 47 | 80% |
| npcs/ardougne/east/ardougne_general_shop | 5 of 7 | 31 of 40 | 77% |
| npcs/ardougne/east/baker_merchant | 5 of 7 | 28 of 36 | 77% |
| npcs/ardougne/east/bartender_flying_horse_inn | 4 of 4 | 31 of 32 | 96% |
| npcs/ardougne/east/captain_barnaby | 7 of 7 | 56 of 66 | 84% |
| npcs/ardougne/east/combat_guards | 4 of 4 | 27 of 28 | 96% |
| npcs/ardougne/east/doctor_orbon | 4 of 5 | 86 of 115 | 74% |
| npcs/ardougne/east/fur_merchant | 5 of 7 | 38 of 48 | 79% |
| npcs/ardougne/east/gem_merchant | 5 of 7 | 45 of 54 | 83% |
| npcs/ardougne/east/gunnjorn | 4 of 4 | 19 of 20 | 95% |
| npcs/ardougne/east/king_lathas_keeper | 5 of 7 | 30 of 38 | 78% |
| npcs/ardougne/east/silk_merchant | 4 of 4 | 59 of 65 | 90% |
| npcs/ardougne/east/silver_merchant | 5 of 7 | 39 of 48 | 81% |
| npcs/ardougne/east/spice_merchant | 5 of 7 | 43 of 54 | 79% |
| npcs/ardougne/east/zenesha | 5 of 7 | 31 of 40 | 77% |
| npcs/ardougne/west/chadwell | 5 of 7 | 34 of 42 | 80% |
| npcs/ardougne/west/citizens | 4 of 4 | 68 of 76 | 89% |
| npcs/ardougne/west/civillians | 8 of 9 | 115 of 131 | 87% |
| npcs/ardougne/west/dark_mage | 4 of 4 | 51 of 54 | 94% |
| npcs/ardougne/west/mourner | 12 of 12 | 315 of 340 | 92% |
| npcs/ardougne/west/spirit_of_scorpius | 7 of 8 | 79 of 106 | 74% |
| npcs/bankers | 8 of 17 | 84 of 297 | 28% |
| npcs/barbarian/barbarians | 4 of 4 | 48 of 49 | 97% |
| npcs/barbarian/oracle | 5 of 5 | 48 of 53 | 90% |
| npcs/barbarian/peksa_helmets | 5 of 7 | 30 of 39 | 76% |
| npcs/brimhaven/alfonse_the_waiter | 5 of 7 | 38 of 47 | 80% |
| npcs/brimhaven/boat_from_brimhaven | 7 of 7 | 71 of 76 | 93% |
| npcs/brimhaven/brim_haven_bartender | 6 of 6 | 76 of 78 | 97% |
| npcs/brimhaven/charlie_the_cook | 5 of 5 | 35 of 38 | 92% |
| npcs/brimhaven/davon_shop | 5 of 7 | 32 of 41 | 78% |
| npcs/catherby/arhein_general_shop | 6 of 8 | 65 of 77 | 84% |
| npcs/catherby/candle_maker_shop | 5 of 7 | 58 of 67 | 86% |
| npcs/catherby/chef | 6 of 6 | 145 of 154 | 94% |
| npcs/catherby/harrys_fishing_shack | 5 of 7 | 30 of 39 | 76% |
| npcs/catherby/hickton_archery_shop | 5 of 7 | 33 of 43 | 76% |
| npcs/certer | 13 of 17 | 147 of 293 | 50% |
| npcs/crafting_equipment_shops | 8 of 10 | 69 of 79 | 87% |
| npcs/draynor/aggie | 5 of 6 | 192 of 317 | 60% |
| npcs/draynor/ned | 5 of 5 | 99 of 121 | 81% |
| npcs/dwarvenmine/boot | 4 of 4 | 35 of 35 | 100% |
| npcs/dwarvenmine/drogo | 5 of 7 | 35 of 44 | 79% |
| npcs/dwarvenmine/nurmof_pickaxe | 5 of 7 | 37 of 47 | 78% |
| npcs/dwarvenmine/thordur | 5 of 5 | 43 of 89 | 48% |
| npcs/edgeville/brother_jered | 5 of 7 | 48 of 93 | 51% |
| npcs/edgeville/oziachs_rune_plate_shop | 5 of 7 | 29 of 37 | 78% |
| npcs/entrana/frincos_vial_shop_entrana | 5 of 7 | 28 of 36 | 77% |
| npcs/entrana/high_priest_of_entrana | 5 of 7 | 75 of 86 | 87% |
| npcs/entrana/silicius | 4 of 4 | 18 of 19 | 94% |
| npcs/falador/barmaid | 7 of 7 | 93 of 96 | 96% |
| npcs/falador/cassie_shields | 6 of 8 | 36 of 45 | 80% |
| npcs/falador/flynn_maces | 5 of 7 | 30 of 39 | 76% |
| npcs/falador/herquin_gems | 6 of 8 | 36 of 45 | 80% |
| npcs/falador/make_over_mage | 5 of 5 | 32 of 34 | 94% |
| npcs/falador/waynes_chains | 6 of 8 | 58 of 101 | 57% |
| npcs/falador/wyson_the_gardener | 4 of 4 | 63 of 64 | 98% |
| npcs/general_store | 7 of 9 | 80 of 91 | 87% |
| npcs/gnomevillage/bolkoy_general_store | 6 of 8 | 52 of 61 | 85% |
| npcs/grandtree/blurberry_barman | 5 of 7 | 32 of 41 | 78% |
| npcs/grandtree/brimstail | 6 of 6 | 36 of 36 | 100% |
| npcs/grandtree/gnome_waiter | 5 of 7 | 30 of 39 | 76% |
| npcs/grandtree/gnomes | 4 of 4 | 141 of 147 | 95% |
| npcs/grandtree/gulluck | 5 of 7 | 32 of 42 | 76% |
| npcs/grandtree/heckel_funch_groceries | 5 of 7 | 30 of 39 | 76% |
| npcs/grandtree/hudo_glenfad_groceries | 5 of 7 | 30 of 39 | 76% |
| npcs/grandtree/rometti | 5 of 7 | 33 of 42 | 78% |
| npcs/grandtree/trainers | 4 of 4 | 32 of 33 | 96% |
| npcs/gutanoth/gruds_herblaw_stall | 5 of 7 | 30 of 39 | 76% |
| npcs/gutanoth/ogre_trader | 5 of 7 | 30 of 39 | 76% |
| npcs/hemenster/fishing_guild_shop | 5 of 7 | 28 of 36 | 77% |
| npcs/karamja/boat_from_karamja | 7 of 7 | 72 of 76 | 94% |
| npcs/karamja/zambo_rum | 5 of 7 | 28 of 36 | 77% |
| npcs/khazard/docky | 4 of 4 | 39 of 42 | 92% |
| npcs/khazard/fishing_trawler_general_store | 5 of 7 | 29 of 37 | 78% |
| npcs/khazard/khazard_bartender | 4 of 4 | 29 of 31 | 93% |
| npcs/lostcity/fairy_lunderwin | 4 of 4 | 35 of 37 | 94% |
| npcs/lostcity/fairy_queen | 4 of 4 | 23 of 25 | 92% |
| npcs/lostcity/irksol | 5 of 7 | 31 of 41 | 75% |
| npcs/lostcity/jakut | 5 of 7 | 29 of 38 | 76% |
| npcs/lumbridge/bobs_axes | 5 of 7 | 32 of 42 | 76% |
| npcs/lumbridge/duke_of_lumbridge | 4 of 4 | 44 of 48 | 91% |
| npcs/lumbridge/hans | 4 of 4 | 25 of 25 | 100% |
| npcs/lumbridge/priest | 4 of 4 | 70 of 73 | 95% |
| npcs/lumbridge/urhney | 6 of 6 | 85 of 90 | 94% |
| npcs/man | 4 of 4 | 82 of 84 | 97% |
| npcs/monk_healer | 4 of 4 | 36 of 38 | 94% |
| npcs/pirate | 4 of 4 | 67 of 71 | 94% |
| npcs/portsarim/bartender | 4 of 4 | 61 of 62 | 98% |
| npcs/portsarim/bettys_magic_emporium | 6 of 13 | 40 of 234 | 17% |
| npcs/portsarim/brians_battle_axes | 5 of 7 | 30 of 39 | 76% |
| npcs/portsarim/gerrants_fishing_gear | 5 of 7 | 47 of 56 | 83% |
| npcs/portsarim/grums_gold_shop | 5 of 7 | 30 of 39 | 76% |
| npcs/portsarim/klarense | 7 of 7 | 76 of 82 | 92% |
| npcs/portsarim/monk_of_entrana | 8 of 8 | 71 of 83 | 85% |
| npcs/portsarim/ned_in_ship | 4 of 4 | 94 of 97 | 96% |
| npcs/portsarim/port_sarim_sailor | 7 of 7 | 58 of 59 | 98% |
| npcs/portsarim/worm_brain | 3 of 7 | 11 of 62 | 17% |
| npcs/portsarim/wydins_grocery | 8 of 10 | 90 of 101 | 89% |
| npcs/rimmington/master_crafter | 4 of 4 | 18 of 19 | 94% |
| npcs/seers/brother_galahad | 9 of 9 | 128 of 131 | 97% |
| npcs/seers/seers_bartender | 8 of 8 | 104 of 105 | 99% |
| npcs/seers/stankers | 4 of 4 | 33 of 36 | 91% |
| npcs/shilo/cart_driver | 8 of 8 | 107 of 119 | 89% |
| npcs/shilo/fernahei | 5 of 7 | 30 of 40 | 75% |
| npcs/shilo/jiminua | 5 of 7 | 30 of 39 | 76% |
| npcs/shilo/jungle_forester | 8 of 12 | 187 of 220 | 85% |
| npcs/shilo/kaleb | 4 of 4 | 51 of 59 | 86% |
| npcs/shilo/obli | 5 of 7 | 30 of 40 | 75% |
| npcs/shilo/serevel | 4 of 4 | 25 of 30 | 83% |
| npcs/shilo/yanni | 6 of 6 | 101 of 104 | 97% |
| npcs/shilo/yohnus | 7 of 8 | 66 of 102 | 64% |
| npcs/task_plugin | 4 of 12 | 15 of 69 | 21% |
| npcs/taverly/gaius_two_handler_shop | 5 of 7 | 30 of 39 | 76% |
| npcs/taverly/helemos_shop | 5 of 7 | 32 of 41 | 78% |
| npcs/taverly/jatix_herblaw_shop | 5 of 7 | 28 of 36 | 77% |
| npcs/taverly/lady | 4 of 4 | 29 of 34 | 85% |
| npcs/tutorial/bank_assistant | 4 of 4 | 26 of 32 | 81% |
| npcs/tutorial/boatman | 7 of 7 | 47 of 48 | 97% |
| npcs/tutorial/combat_instructor | 10 of 10 | 89 of 94 | 94% |
| npcs/tutorial/community_instructor | 7 of 8 | 63 of 108 | 58% |
| npcs/tutorial/controls_guide | 4 of 4 | 22 of 22 | 100% |
| npcs/tutorial/cooking_instructor | 4 of 4 | 42 of 43 | 97% |
| npcs/tutorial/fatigue_expert | 4 of 4 | 29 of 29 | 100% |
| npcs/tutorial/financial_advisor | 4 of 4 | 22 of 22 | 100% |
| npcs/tutorial/fishing_instructor | 4 of 4 | 32 of 34 | 94% |
| npcs/tutorial/guide | 4 of 4 | 26 of 27 | 96% |
| npcs/tutorial/iron_man | 9 of 15 | 35 of 118 | 29% |
| npcs/tutorial/magic_instructor | 5 of 5 | 56 of 64 | 87% |
| npcs/tutorial/mining_instructor | 4 of 4 | 52 of 52 | 100% |
| npcs/tutorial/quest_advisor | 4 of 4 | 33 of 34 | 97% |
| npcs/tutorial/wilderness_guide | 7 of 7 | 52 of 55 | 94% |
| npcs/varrock/apothecary | 5 of 7 | 92 of 189 | 48% |
| npcs/varrock/auburys_runes | 6 of 9 | 40 of 59 | 67% |
| npcs/varrock/auctioneers | 8 of 8 | 83 of 118 | 70% |
| npcs/varrock/baraek | 6 of 6 | 146 of 155 | 94% |
| npcs/varrock/bartender | 6 of 6 | 83 of 87 | 95% |
| npcs/varrock/curator | 6 of 6 | 102 of 108 | 94% |
| npcs/varrock/dancing_donkey_inn_bartender | 6 of 6 | 49 of 52 | 94% |
| npcs/varrock/guildmaster | 4 of 4 | 35 of 37 | 94% |
| npcs/varrock/head_chef | 4 of 4 | 17 of 17 | 100% |
| npcs/varrock/horvik_the_armourer | 5 of 7 | 29 of 37 | 78% |
| npcs/varrock/jolly_boar_inn_bartender | 6 of 6 | 76 of 79 | 96% |
| npcs/varrock/king | 4 of 4 | 48 of 49 | 97% |
| npcs/varrock/lowes_archery | 5 of 7 | 33 of 43 | 76% |
| npcs/varrock/man_phoenix | 8 of 8 | 163 of 174 | 93% |
| npcs/varrock/reldo | 8 of 8 | 182 of 196 | 92% |
| npcs/varrock/scavvo | 6 of 8 | 40 of 49 | 81% |
| npcs/varrock/tailor | 5 of 7 | 32 of 41 | 78% |
| npcs/varrock/tea_seller | 7 of 9 | 49 of 60 | 81% |
| npcs/varrock/thessalias_clothes | 8 of 10 | 124 of 268 | 46% |
| npcs/varrock/thrander | 9 of 9 | 156 of 244 | 63% |
| npcs/varrock/tramp | 4 of 4 | 44 of 59 | 74% |
| npcs/varrock/valaine | 5 of 7 | 29 of 37 | 78% |
| npcs/varrock/varrock_swords | 5 of 7 | 32 of 42 | 76% |
| npcs/varrock/zaffs_staffs | 6 of 8 | 34 of 42 | 80% |
| npcs/weapon_master | 8 of 8 | 66 of 71 | 92% |
| npcs/wilderness/banditcamp/fat_tony | 6 of 8 | 52 of 60 | 86% |
| npcs/wilderness/banditcamp/noterazzo | 5 of 7 | 32 of 42 | 76% |
| npcs/yanille/bartender_dragon_inn | 4 of 4 | 39 of 41 | 95% |
| npcs/yanille/colonel_radick | 4 of 4 | 30 of 31 | 96% |
| npcs/yanille/frenita | 5 of 7 | 30 of 38 | 78% |
| npcs/yanille/head_wizard | 3 of 4 | 11 of 16 | 68% |
| npcs/yanille/magic_store_owner | 5 of 7 | 30 of 38 | 78% |
| npcs/yanille/sidney_smith | 25 of 27 | 310 of 361 | 85% |
| npcs/yanille/sigbert_the_adventurer | 4 of 4 | 23 of 25 | 92% |
| npcs/yanille/wizard_frumscone | 4 of 4 | 18 of 19 | 94% |
| quests/free/black_knights_fortress | 18 of 19 | 197 of 239 | 82% |
| quests/free/cooks_assistant | 9 of 12 | 118 of 136 | 86% |
| quests/free/demon_slayer | 22 of 31 | 732 of 866 | 84% |
| quests/free/dorics | 9 of 10 | 94 of 100 | 94% |
| quests/free/dragon_slayer | 18 of 22 | 324 of 380 | 85% |
| quests/free/ernest_the_chicken | 27 of 32 | 430 of 479 | 89% |
| quests/free/goblin_diplomacy | 8 of 9 | 126 of 135 | 93% |
| quests/free/imp_catcher | 8 of 9 | 90 of 99 | 90% |
| quests/free/knights_sword | 15 of 19 | 268 of 336 | 79% |
| quests/free/pirates_treasure | 14 of 17 | 249 of 281 | 88% |
| quests/free/prince_ali_rescue | 21 of 30 | 684 of 781 | 87% |
| quests/free/romeo_and_juliet | 12 of 13 | 223 of 243 | 91% |
| quests/free/sheep_shearer | 9 of 12 | 133 of 151 | 88% |
| quests/free/shield_of_arrav | 21 of 24 | 400 of 442 | 90% |
| quests/free/the_restless_ghost | 15 of 18 | 254 of 288 | 88% |
| quests/free/vampire_slayer | 17 of 18 | 216 of 231 | 93% |
| quests/free/witches_potion | 15 of 19 | 146 of 310 | 47% |
| quests/members/bio_hazard | 19 of 20 | 815 of 868 | 93% |
| quests/members/clock_tower | 18 of 19 | 290 of 342 | 84% |
| quests/members/digsite/digsite_dig_areas | 19 of 19 | 298 of 335 | 88% |
| quests/members/digsite/digsite_examiner | 5 of 7 | 306 of 338 | 90% |
| quests/members/digsite/digsite_expert | 10 of 11 | 161 of 185 | 87% |
| quests/members/digsite/digsite_guide | 4 of 4 | 22 of 23 | 95% |
| quests/members/digsite/digsite_miscs | 4 of 4 | 45 of 46 | 97% |
| quests/members/digsite/digsite_objects | 10 of 10 | 233 of 248 | 93% |
| quests/members/digsite/digsite_students | 7 of 11 | 271 of 313 | 86% |
| quests/members/digsite/digsite_winch | 8 of 8 | 116 of 120 | 96% |
| quests/members/digsite/digsite_workman | 8 of 8 | 106 of 128 | 82% |
| quests/members/druidic_ritual | 13 of 16 | 216 of 244 | 88% |
| quests/members/dwarf_cannon | 18 of 20 | 586 of 632 | 92% |
| quests/members/family_crest | 24 of 28 | 424 of 556 | 76% |
| quests/members/fight_arena | 14 of 15 | 405 of 444 | 91% |
| quests/members/fishing_contest | 23 of 26 | 512 of 572 | 89% |
| quests/members/gertrudes_cat | 21 of 22 | 365 of 387 | 94% |
| quests/members/grandtree/gnome_glider | 6 of 6 | 154 of 158 | 97% |
| quests/members/grandtree/grand_tree | 23 of 25 | 1102 of 1280 | 86% |
| quests/members/hazeel_cult | 14 of 15 | 866 of 903 | 95% |
| quests/members/heros_quest | 30 of 38 | 478 of 597 | 80% |
| quests/members/jungle_potion | 16 of 21 | 638 of 729 | 87% |
| quests/members/legendsquest/mechanism/legends_quest_bull_roarer | 13 of 13 | 132 of 144 | 91% |
| quests/members/legendsquest/mechanism/legends_quest_holy_water | 14 of 14 | 130 of 131 | 99% |
| quests/members/legendsquest/mechanism/legends_quest_inv_action | 6 of 6 | 169 of 198 | 85% |
| quests/members/legendsquest/mechanism/legends_quest_map_jungle | 10 of 10 | 150 of 174 | 86% |
| quests/members/legendsquest/mechanism/legends_quest_on_drop | 4 of 4 | 27 of 27 | 100% |
| quests/members/legendsquest/npcs/legends_quest_echned_zekin | 7 of 9 | 280 of 320 | 87% |
| quests/members/legendsquest/npcs/legends_quest_guild_guard | 8 of 10 | 171 of 196 | 87% |
| quests/members/legendsquest/npcs/legends_quest_gujuo | 12 of 14 | 643 of 785 | 81% |
| quests/members/legendsquest/npcs/legends_quest_irvig_senay | 12 of 13 | 99 of 112 | 88% |
| quests/members/legendsquest/npcs/legends_quest_nezikchened | 13 of 14 | 183 of 218 | 83% |
| quests/members/legendsquest/npcs/legends_quest_ranalph_devere | 11 of 13 | 93 of 112 | 83% |
| quests/members/legendsquest/npcs/legends_quest_san_tojalon | 11 of 13 | 93 of 112 | 83% |
| quests/members/legendsquest/npcs/legends_quest_sir_radimus_erkle | 16 of 21 | 273 of 330 | 82% |
| quests/members/legendsquest/npcs/legends_quest_ungadulu | 16 of 19 | 562 of 650 | 86% |
| quests/members/legendsquest/npcs/legends_quest_viyeldi | 13 of 13 | 120 of 126 | 95% |
| quests/members/legendsquest/npcs/shop/fionella | 5 of 7 | 30 of 39 | 76% |
| quests/members/legendsquest/npcs/shop/siegfried_erkel | 5 of 7 | 32 of 41 | 78% |
| quests/members/legendsquest/obstacles/legends_quest_cave_agility | 5 of 5 | 114 of 140 | 81% |
| quests/members/legendsquest/obstacles/legends_quest_dark_metal_gate | 6 of 6 | 82 of 102 | 80% |
| quests/members/legendsquest/obstacles/legends_quest_game_objects | 25 of 26 | 992 of 1097 | 90% |
| quests/members/legendsquest/obstacles/legends_quest_gates | 4 of 4 | 31 of 34 | 91% |
| quests/members/legendsquest/obstacles/legends_quest_wall_objects | 8 of 8 | 288 of 304 | 94% |
| quests/members/lost_city | 20 of 22 | 318 of 355 | 89% |
| quests/members/merlins_crystal | 22 of 23 | 431 of 482 | 89% |
| quests/members/monks_friend | 10 of 11 | 165 of 175 | 94% |
| quests/members/murder_mystery | 24 of 25 | 1101 of 1224 | 89% |
| quests/members/observatory | 15 of 16 | 425 of 478 | 88% |
| quests/members/plague_city | 13 of 14 | 514 of 561 | 91% |
| quests/members/scorpion_catcher | 17 of 20 | 370 of 410 | 90% |
| quests/members/sea_slug | 15 of 16 | 437 of 489 | 89% |
| quests/members/sheep_herder | 67 of 86 | 675 of 855 | 78% |
| quests/members/shilovillage/shilo_village_mosol_rei | 5 of 7 | 103 of 118 | 87% |
| quests/members/shilovillage/shilo_village_nazastarool | 16 of 16 | 180 of 192 | 93% |
| quests/members/shilovillage/shilo_village_objects | 6 of 6 | 588 of 637 | 92% |
| quests/members/shilovillage/shilo_village_tomb_dolmen | 10 of 11 | 168 of 182 | 92% |
| quests/members/shilovillage/shilo_village_trufitus_inv_use | 10 of 10 | 240 of 258 | 93% |
| quests/members/shilovillage/shilo_village_utils | 13 of 13 | 396 of 423 | 93% |
| quests/members/temple_of_ikov | 31 of 38 | 486 of 562 | 86% |
| quests/members/the_holy_grail | 19 of 20 | 298 of 320 | 93% |
| quests/members/touristtrap/tourist_trap | 78 of 98 | 2337 of 2632 | 88% |
| quests/members/touristtrap/tourist_trap_mechanism | 42 of 47 | 895 of 1027 | 87% |
| quests/members/tree_gnome_village | 15 of 16 | 567 of 623 | 91% |
| quests/members/tribal_totem | 15 of 16 | 336 of 365 | 92% |
| quests/members/undergroundpass/mechanism/underground_pass_mechanism_map1 | 11 of 11 | 110 of 135 | 81% |
| quests/members/undergroundpass/mechanism/underground_pass_mechanism_map2 | 6 of 6 | 80 of 83 | 96% |
| quests/members/undergroundpass/npcs/underground_pass_demons | 5 of 5 | 37 of 38 | 97% |
| quests/members/undergroundpass/npcs/underground_pass_dwarfs | 4 of 4 | 155 of 161 | 96% |
| quests/members/undergroundpass/npcs/underground_pass_iban | 5 of 5 | 86 of 93 | 92% |
| quests/members/undergroundpass/npcs/underground_pass_iban_disciple | 6 of 6 | 52 of 57 | 91% |
| quests/members/undergroundpass/npcs/underground_pass_kalrag | 4 of 4 | 31 of 32 | 96% |
| quests/members/undergroundpass/npcs/underground_pass_kardia_the_witch | 13 of 13 | 130 of 135 | 96% |
| quests/members/undergroundpass/npcs/underground_pass_koftik | 9 of 10 | 196 of 206 | 95% |
| quests/members/undergroundpass/npcs/underground_pass_paladin | 7 of 7 | 77 of 78 | 98% |
| quests/members/undergroundpass/npcs/underground_pass_slaves | 4 of 4 | 46 of 49 | 93% |
| quests/members/undergroundpass/obstacles/underground_pass_agility_obstacles | 10 of 10 | 162 of 182 | 89% |
| quests/members/undergroundpass/obstacles/underground_pass_dungeon_floor | 13 of 13 | 127 of 135 | 94% |
| quests/members/undergroundpass/obstacles/underground_pass_obstacles_map1 | 22 of 22 | 329 of 359 | 91% |
| quests/members/undergroundpass/obstacles/underground_pass_obstacles_map2 | 20 of 20 | 265 of 278 | 95% |
| quests/members/undergroundpass/obstacles/underground_pass_obstacles_map3 | 10 of 10 | 166 of 187 | 88% |
| quests/members/undergroundpass/obstacles/underground_pass_orbs | 18 of 18 | 313 of 330 | 94% |
| quests/members/undergroundpass/obstacles/underground_pass_puzzle | 12 of 12 | 93 of 94 | 98% |
| quests/members/undergroundpass/obstacles/underground_pass_smear_doll_of_iban | 4 of 4 | 38 of 39 | 97% |
| quests/members/undergroundpass/obstacles/underground_pass_well | 4 of 4 | 33 of 34 | 97% |
| quests/members/watchtower/watch_tower_dialogues | 16 of 19 | 662 of 738 | 89% |
| quests/members/watchtower/watch_tower_gate_obstacles | 11 of 11 | 127 of 149 | 85% |
| quests/members/watchtower/watch_tower_gorad | 8 of 8 | 60 of 63 | 95% |
| quests/members/watchtower/watch_tower_mechanism | 13 of 13 | 227 of 237 | 95% |
| quests/members/watchtower/watch_tower_obstacles | 37 of 37 | 447 of 495 | 90% |
| quests/members/watchtower/watch_tower_shaman | 6 of 6 | 71 of 73 | 97% |
| quests/members/waterfall_quest | 25 of 28 | 634 of 713 | 88% |
| quests/members/witches_house | 26 of 31 | 338 of 390 | 86% |
| scripts | 1 of 1 | 385 of 385 | 100% |
| shared/attack_player | 1 of 4 | 4 of 21 | 19% |
| shared/constants/quest | 62 of 62 | 257 of 263 | 97% |
| shared/constants/quests | 0 of 2 | 0 of 7 | 0% |
| shared/drop_object | 1 of 3 | 38 of 67 | 56% |
| shared/escape_npc | 3 of 4 | 11 of 16 | 68% |
| shared/mage_player | 3 of 4 | 11 of 16 | 68% |
| shared/model/quest_reward | 5 of 5 | 18 of 18 | 100% |
| shared/model/xp_reward | 6 of 6 | 22 of 22 | 100% |
| shared/player_death | 2 of 4 | 7 of 16 | 43% |
| shared/player_login | 3 of 4 | 11 of 16 | 68% |
| shared/player_logout | 3 of 4 | 11 of 16 | 68% |
| shared/quest_reward_registrar | 3 of 4 | 228 of 242 | 94% |
| shared/range_player | 3 of 4 | 11 of 16 | 68% |
| shared/server_startup | 3 of 4 | 11 of 16 | 68% |
| skills/agility/agility_shortcuts | 9 of 9 | 335 of 607 | 55% |
| skills/agility/agility_utils | 2 of 5 | 17 of 49 | 34% |
| skills/agility/barbarian_agility_course | 9 of 9 | 109 of 131 | 83% |
| skills/agility/gnome_agility_course | 6 of 6 | 106 of 110 | 96% |
| skills/agility/wilderness_agility_course | 8 of 8 | 133 of 156 | 85% |
| skills/cooking/inv_cooking | 9 of 9 | 181 of 213 | 84% |
| skills/cooking/object_cooking | 11 of 11 | 217 of 239 | 90% |
| skills/crafting/battlestaff_crafting | 7 of 8 | 62 of 88 | 70% |
| skills/crafting/crafting | 38 of 40 | 871 of 1234 | 70% |
| skills/crafting/mould | 2 of 2 | 10 of 10 | 100% |
| skills/firemaking/firemaking | 14 of 20 | 97 of 229 | 42% |
| skills/fishing/fishing | 17 of 19 | 227 of 332 | 68% |
| skills/fletching/fletching | 22 of 22 | 395 of 454 | 87% |
| skills/herblaw/herblaw | 15 of 19 | 450 of 671 | 67% |
| skills/mining/gem_mining | 13 of 15 | 141 of 183 | 77% |
| skills/mining/mining | 11 of 13 | 218 of 282 | 77% |
| skills/prayer/prayer | 4 of 4 | 38 of 42 | 90% |
| skills/smithing/smelting | 18 of 18 | 234 of 321 | 72% |
| skills/smithing/smithing | 24 of 26 | 439 of 573 | 76% |
| skills/thieving/loot_item | 0 of 6 | 0 of 25 | 0% |
| skills/thieving/thieving | 41 of 42 | 634 of 693 | 91% |
| skills/woodcutting/woodcut_jungle | 15 of 17 | 143 of 186 | 76% |
| skills/woodcutting/woodcutting | 9 of 11 | 114 of 148 | 77% |
