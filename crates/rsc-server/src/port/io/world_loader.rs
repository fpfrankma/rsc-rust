// Translated from com.openrsc.server.io.WorldLoader by tools/translate. Do not edit.

use crate::prelude::*;

class! {
    pub WorldLoader(WorldLoaderFields): Obj, "com.openrsc.server.io.WorldLoader" [] {
        jag_archive: JContent,
        mem_archive: JContent,
        land_jag_archive: JContent,
        land_mem_archive: JContent,
        tile_archive: ZipFile,
        world: World,
        world_populator: WorldPopulator,
    }
    methods {
    }
}

impl WorldLoader {
    #[allow(non_snake_case)]
    pub fn ALLOWED_WALL_ID_TYPES() -> &'static Field<Array<i32>> {
        static_field!(Array<i32> = arr!([5, 6, 14, 42, 63, 128, 229, 230]))
    }
    pub fn new(world: &World) -> Self {
        let this = Self::create();
        this.init(world);
        this
    }
    pub fn init(&self, world: &World) {
        self.f().world.set(world.clone());
        self.f().world_populator.set(WorldPopulator::new(&self.get_world()));
    }
    pub fn projectile_clip_allowed(wall_id: i32) -> bool {
        for allowed_wall_id_type in WorldLoader::ALLOWED_WALL_ID_TYPES().get().each() {
            if allowed_wall_id_type == wall_id {
                return true;
            }
        }
        return false;
    }
    pub fn load_jag_sector(&self, section_x: i32, section_y: i32, height: i32, alt_format: bool) -> Sector {
        let map_name: Str = cat!("m", height, section_x / 10, section_x % 10, section_y / 10, section_y % 10);
        let size: i32 = Constants::REGION_SIZE * Constants::REGION_SIZE;
        let terrain_height: Array<i8> = Array::<i8>::new(size);
        let terrain_colour: Array<i8> = Array::<i8>::new(size);
        let walls_east_west: Array<i8> = Array::<i8>::new(size);
        let walls_north_south: Array<i8> = Array::<i8>::new(size);
        let walls_diagonal: Array<i32> = Array::<i32>::new(size);
        let walls_roof: Array<i8> = Array::<i8>::new(size);
        let tile_decoration: Array<i8> = Array::<i8>::new(size);
        let tile_direction: Array<i8> = Array::<i8>::new(size);
        let mut last_val: i32 = 0;
        let mut jm_file: JContentFile = self.f().jag_archive.get().unpack(&cat!(map_name, ".jm"));
        let mut dat_file: JContentFile = self.f().jag_archive.get().unpack(&cat!(map_name, ".dat"));
        let mut hei_file: JContentFile = null();
        if !self.f().land_jag_archive.get().is_null() {
            hei_file = self.f().land_jag_archive.get().unpack(&cat!(map_name, ".hei"));
        }
        let loc_file: JContentFile = self.f().jag_archive.get().unpack(&cat!(map_name, ".loc"));
        if !self.f().mem_archive.get().is_null() && self.get_world().get_server().get_config().f().member_world.get() {
            let member_jm: JContentFile = self.f().mem_archive.get().unpack(&cat!(map_name, ".jm"));
            let member_dat: JContentFile = self.f().mem_archive.get().unpack(&cat!(map_name, ".dat"));
            let mut member_hei: JContentFile = null();
            if !self.f().land_mem_archive.get().is_null() {
                member_hei = self.f().land_mem_archive.get().unpack(&cat!(map_name, ".hei"));
            }
            if !member_dat.is_null() {
                dat_file = member_dat.clone();
            }
            if !member_jm.is_null() {
                jm_file = member_jm.clone();
            }
            if !member_hei.is_null() {
                hei_file = member_hei.clone();
            }
        }
        if jm_file.is_null() && dat_file.is_null() {
            return null();
        }
        if !dat_file.is_null() {
            if alt_format {
                {
                    let mut i: i32 = 0;
                    while i < size {
                        let val: i32 = dat_file.read_unsigned_byte();
                        if val < 128 {
                            walls_east_west.set({ let was = i; i += 1; was }, val as i8);
                        } else {
                            {
                                let mut x: i32 = 0;
                                while x < val - 128 {
                                    walls_east_west.set({ let was = i; i += 1; was }, 0);
                                    x += 1;
                                }
                            }
                        }
                    }
                }
                {
                    let mut i: i32 = 0;
                    while i < size {
                        let val: i32 = dat_file.read_unsigned_byte();
                        if val < 128 {
                            walls_north_south.set({ let was = i; i += 1; was }, val as i8);
                        } else {
                            {
                                let mut x: i32 = 0;
                                while x < val - 128 {
                                    walls_north_south.set({ let was = i; i += 1; was }, 0);
                                    x += 1;
                                }
                            }
                        }
                    }
                }
                {
                    let mut i: i32 = 0;
                    while i < size {
                        let val: i32 = dat_file.read_unsigned_byte();
                        if val < 128 {
                            walls_diagonal.set({ let was = i; i += 1; was }, val);
                        } else {
                            {
                                let mut x: i32 = 0;
                                while x < val - 128 {
                                    walls_diagonal.set({ let was = i; i += 1; was }, 0);
                                    x += 1;
                                }
                            }
                        }
                    }
                }
                {
                    let mut i: i32 = 0;
                    while i < size {
                        let val: i32 = dat_file.read_unsigned_byte();
                        if val < 128 {
                            walls_diagonal.set({ let was = i; i += 1; was }, val + 12000);
                        } else {
                            i += val - 128;
                        }
                    }
                }
                {
                    let mut i: i32 = 0;
                    while i < size {
                        let val: i32 = dat_file.read_unsigned_byte();
                        if val < 128 {
                            walls_roof.set({ let was = i; i += 1; was }, val as i8);
                        } else {
                            {
                                let mut x: i32 = 0;
                                while x < val - 128 {
                                    walls_roof.set({ let was = i; i += 1; was }, 0);
                                    x += 1;
                                }
                            }
                        }
                    }
                }
                {
                    let mut i: i32 = 0;
                    while i < size {
                        let val: i32 = dat_file.read_unsigned_byte();
                        if val < 128 {
                            tile_decoration.set({ let was = i; i += 1; was }, val as i8);
                        } else {
                            {
                                let mut x: i32 = 0;
                                while x < val - 128 {
                                    tile_decoration.set({ let was = i; i += 1; was }, 0);
                                    x += 1;
                                }
                            }
                        }
                    }
                }
                {
                    let mut i: i32 = 0;
                    while i < size {
                        let val: i32 = dat_file.read_unsigned_byte();
                        if val < 128 {
                            tile_direction.set({ let was = i; i += 1; was }, val as i8);
                        } else {
                            {
                                let mut x: i32 = 0;
                                while x < val - 128 {
                                    tile_direction.set({ let was = i; i += 1; was }, 0);
                                    x += 1;
                                }
                            }
                        }
                    }
                }
            } else {
                for i in 0..size {
                    walls_east_west.set(i, dat_file.read_byte());
                }
                for i in 0..size {
                    walls_north_south.set(i, dat_file.read_byte());
                }
                for i in 0..size {
                    walls_diagonal.set(i, dat_file.read_unsigned_byte());
                }
                for i in 0..size {
                    let val: i32 = dat_file.read_unsigned_byte();
                    if val > 0 {
                        walls_diagonal.set(i, val + 12000);
                    }
                }
                {
                    let mut tile: i32 = 0;
                    while tile < 2304 {
                        let val: i32 = dat_file.read_unsigned_byte();
                        if val < 128 {
                            walls_roof.set({ let was = tile; tile += 1; was }, val as i8);
                        } else {
                            {
                                let mut i: i32 = 0;
                                while i < val - 128 {
                                    walls_roof.set({ let was = tile; tile += 1; was }, 0);
                                    i += 1;
                                }
                            }
                        }
                    }
                }
                last_val = 0;
                {
                    let mut tile: i32 = 0;
                    while tile < 2304 {
                        let val: i32 = dat_file.read_unsigned_byte();
                        if val < 128 {
                            tile_decoration.set({ let was = tile; tile += 1; was }, val as i8);
                            last_val = val;
                        } else {
                            {
                                let mut i: i32 = 0;
                                while i < val - 128 {
                                    tile_decoration.set({ let was = tile; tile += 1; was }, last_val as i8);
                                    i += 1;
                                }
                            }
                        }
                    }
                }
                {
                    let mut tile: i32 = 0;
                    while tile < 2304 {
                        let val: i32 = dat_file.read_unsigned_byte();
                        if val < 128 {
                            tile_direction.set({ let was = tile; tile += 1; was }, val as i8);
                        } else {
                            {
                                let mut i: i32 = 0;
                                while i < val - 128 {
                                    tile_direction.set({ let was = tile; tile += 1; was }, 0);
                                    i += 1;
                                }
                            }
                        }
                    }
                }
            }
        } else {
            for tile in 0..2304 {
                walls_north_south.set(tile, 0);
                walls_east_west.set(tile, 0);
                walls_diagonal.set(tile, 0);
                walls_roof.set(tile, 0);
                tile_decoration.set(tile, 0);
                if height == 0 {
                    tile_decoration.set(tile, -6);
                }
                if height == 3 {
                    tile_decoration.set(tile, 8);
                }
                tile_direction.set(tile, 0);
            }
            if !loc_file.is_null() {
                {
                    let mut tile: i32 = 0;
                    while tile < size {
                        let val: i32 = loc_file.read_unsigned_byte();
                        if val < 128 {
                            walls_diagonal.set({ let was = tile; tile += 1; was }, val + 48000);
                        } else {
                            tile += val - 128;
                        }
                    }
                }
            }
        }
        if !hei_file.is_null() {
            {
                let mut tile: i32 = 0;
                while tile < 2304 {
                    let val: i32 = hei_file.read_unsigned_byte();
                    if val < 128 {
                        terrain_height.set({ let was = tile; tile += 1; was }, val as i8);
                        last_val = val;
                    }
                    if val >= 128 {
                        {
                            let mut i: i32 = 0;
                            while i < val - 128 {
                                terrain_height.set({ let was = tile; tile += 1; was }, last_val as i8);
                                i += 1;
                            }
                        }
                    }
                }
            }
            last_val = 64;
            for tile_y in 0..48 {
                for tile_x in 0..48 {
                    last_val = (terrain_height.at(tile_x * 48 + tile_y) as i32) + last_val & 127;
                    terrain_height.set(tile_x * 48 + tile_y, (last_val * 2) as i8);
                }
            }
            last_val = 0;
            {
                let mut tile: i32 = 0;
                while tile < 2304 {
                    let val: i32 = hei_file.read_unsigned_byte();
                    if val < 128 {
                        terrain_colour.set({ let was = tile; tile += 1; was }, val as i8);
                        last_val = val;
                    }
                    if val >= 128 {
                        {
                            let mut i: i32 = 0;
                            while i < val - 128 {
                                terrain_colour.set({ let was = tile; tile += 1; was }, last_val as i8);
                                i += 1;
                            }
                        }
                    }
                }
            }
            last_val = 35;
            for tile_y in 0..48 {
                for tile_x in 0..48 {
                    last_val = (terrain_colour.at(tile_x * 48 + tile_y) as i32) + last_val & 127;
                    terrain_colour.set(tile_x * 48 + tile_y, (last_val * 2) as i8);
                }
            }
        } else {
            for tile in 0..2304 {
                terrain_height.set(tile, 0);
                terrain_colour.set(tile, 0);
            }
        }
        if !jm_file.is_null() {
            let mut val: i32 = 0;
            for i in 0..size {
                val = val + jm_file.read_unsigned_byte();
                terrain_height.set(i, val as i8);
            }
            val = 0;
            for i in 0..size {
                val = val + jm_file.read_unsigned_byte();
                terrain_colour.set(i, val as i8);
            }
            for i in 0..size {
                walls_east_west.set(i, jm_file.read_byte());
            }
            for i in 0..size {
                walls_north_south.set(i, jm_file.read_byte());
            }
            for i in 0..size {
                walls_diagonal.set(i, jm_file.read_unsigned_byte() * 256 + jm_file.read_unsigned_byte());
            }
            for i in 0..size {
                walls_roof.set(i, jm_file.read_byte());
            }
            for i in 0..size {
                tile_decoration.set(i, jm_file.read_byte());
            }
            for i in 0..size {
                tile_direction.set(i, jm_file.read_byte());
            }
        }
        let s_: Sector = Sector::new();
        for x in 0..Constants::REGION_SIZE {
            for y in 0..Constants::REGION_SIZE {
                let index: i32 = x * Constants::REGION_SIZE + y;
                let tile: Tile = Tile::new();
                tile.f().ground_elevation.set(terrain_height.at(index));
                tile.f().diagonal_walls.set(walls_diagonal.at(index) as i16);
                tile.f().vertical_wall.set(walls_north_south.at(index));
                tile.f().horizontal_wall.set(walls_east_west.at(index));
                tile.f().roof_texture.set(walls_roof.at(index));
                tile.f().ground_overlay.set(tile_decoration.at(index));
                tile.f().ground_texture.set(terrain_colour.at(index));
                s_.set_tile(index, &tile);
            }
        }
        return s_.clone();
    }
    pub fn load_section(&self, section_x: i32, section_y: i32, height: i32, big_x: i32, big_y: i32) -> bool {
        let mut s_: Sector = null();
        if !self.f().jag_archive.get().is_null() || !self.f().mem_archive.get().is_null() || !self.f().land_jag_archive.get().is_null() || !self.f().land_mem_archive.get().is_null() {
            let use_alt_loader: bool = false;
            s_ = self.load_jag_sector(section_x, section_y, height, use_alt_loader);
            if s_.is_null() {
                return false;
            }
        } else {
            let result1: Result<Flow<bool>, Throwable> = attempt(|| {
                let filename: Str = cat!("h", height, "x", section_x, "y", section_y);
                let e: ZipEntry = self.f().tile_archive.get().get_entry(&filename);
                if e.is_null() {
                    return Flow::Return(false);
                }
                let data: ByteBuffer = DataConversions::stream_to_buffer(&BufferedInputStream::new_inputstream(&self.f().tile_archive.get().get_input_stream(&e)));
                s_ = Sector::unpack(&data);
                Flow::Next
            });
            match result1 {
                Ok(Flow::Next) => {}
                Ok(Flow::Return(value)) => {
                    return value;
                }
                Ok(_) => unreachable!(),
                Err(thrown) => {
                    {
                        let e = thrown;
                    }
                }
            }
        }
        for y in 0..Constants::REGION_SIZE {
            for x in 0..Constants::REGION_SIZE {
                let bx: i32 = big_x + x;
                let by: i32 = big_y + y;
                if !self.get_world().within_world(bx, by) {
                    continue;
                }
                let sector_tile: Tile = s_.get_tile_2(x, y);
                let tile: TileValue = self.get_world().get_tile_2(bx, by);
                tile.f().overlay.set(sector_tile.f().ground_overlay.get());
                tile.f().diag_wall_val.set(sector_tile.f().diagonal_walls.get());
                tile.f().horizontal_wall_val.set(sector_tile.f().horizontal_wall.get());
                tile.f().vertical_wall_val.set(sector_tile.f().vertical_wall.get());
                tile.f().elevation.set(sector_tile.f().ground_elevation.get());
                tile.f().traversal_mask.set(0);
                if (sector_tile.f().ground_overlay.get() as i32) & 255 == 250 {
                    sector_tile.f().ground_overlay.set(2_i8);
                }
                let ground_overlay: i8 = sector_tile.f().ground_overlay.get();
                if (ground_overlay as i32) > 0 && self.get_world().get_server().get_entity_handler().get_tile_def((ground_overlay as i32) - 1).get_object_type() != 0 {
                    tile.f().traversal_mask.set(((tile.f().traversal_mask.get() as i32) | (64)) as i8);
                }
                let vertical_wall: i32 = (sector_tile.f().vertical_wall.get() as i32) & 255;
                if vertical_wall > 0 && self.get_world().get_server().get_entity_handler().get_door_def(vertical_wall - 1).get_unknown() == 0 && self.get_world().get_server().get_entity_handler().get_door_def(vertical_wall - 1).get_door_type() != 0 {
                    self.get_world().get_tile_2(bx, by).f().traversal_mask.set(((self.get_world().get_tile_2(bx, by).f().traversal_mask.get() as i32) | (1)) as i8);
                    self.get_world().get_tile_2(bx, by - 1).f().traversal_mask.set(((self.get_world().get_tile_2(bx, by - 1).f().traversal_mask.get() as i32) | (4)) as i8);
                    if WorldLoader::projectile_clip_allowed(vertical_wall) {
                        tile.f().projectile_allowed.set(true);
                        tile.f().original_projectile_allowed.set(true);
                        self.get_world().get_tile_2(bx, by - 1).f().projectile_allowed.set(true);
                        self.get_world().get_tile_2(bx, by - 1).f().original_projectile_allowed.set(true);
                    }
                }
                let horizontal_wall: i32 = (sector_tile.f().horizontal_wall.get() as i32) & 255;
                if horizontal_wall > 0 && self.get_world().get_server().get_entity_handler().get_door_def(horizontal_wall - 1).get_unknown() == 0 && self.get_world().get_server().get_entity_handler().get_door_def(horizontal_wall - 1).get_door_type() != 0 {
                    tile.f().traversal_mask.set(((tile.f().traversal_mask.get() as i32) | (2)) as i8);
                    self.get_world().get_tile_2(bx - 1, by).f().traversal_mask.set(((self.get_world().get_tile_2(bx - 1, by).f().traversal_mask.get() as i32) | (8)) as i8);
                    if WorldLoader::projectile_clip_allowed(horizontal_wall) {
                        tile.f().projectile_allowed.set(true);
                        tile.f().original_projectile_allowed.set(true);
                        self.get_world().get_tile_2(bx - 1, by).f().projectile_allowed.set(true);
                        self.get_world().get_tile_2(bx - 1, by).f().original_projectile_allowed.set(true);
                    }
                }
                let diagonal_walls: i32 = sector_tile.f().diagonal_walls.get() as i32;
                if diagonal_walls > 0 && diagonal_walls < 12000 && self.get_world().get_server().get_entity_handler().get_door_def(diagonal_walls - 1).get_unknown() == 0 && self.get_world().get_server().get_entity_handler().get_door_def(diagonal_walls - 1).get_door_type() != 0 {
                    tile.f().traversal_mask.set(((tile.f().traversal_mask.get() as i32) | (32)) as i8);
                    if WorldLoader::projectile_clip_allowed(diagonal_walls & 255) {
                        tile.f().projectile_allowed.set(true);
                        tile.f().original_projectile_allowed.set(true);
                    }
                }
                if diagonal_walls > 12000 && diagonal_walls < 24000 && self.get_world().get_server().get_entity_handler().get_door_def(diagonal_walls - 12001).get_unknown() == 0 && self.get_world().get_server().get_entity_handler().get_door_def(diagonal_walls - 12001).get_door_type() != 0 {
                    tile.f().traversal_mask.set(((tile.f().traversal_mask.get() as i32) | (16)) as i8);
                    if WorldLoader::projectile_clip_allowed(diagonal_walls & 255) {
                        tile.f().projectile_allowed.set(true);
                        tile.f().original_projectile_allowed.set(true);
                    }
                }
                if (tile.f().overlay.get() as i32) == 2 || (tile.f().overlay.get() as i32) == 11 {
                    tile.f().projectile_allowed.set(true);
                    tile.f().original_projectile_allowed.set(true);
                }
            }
        }
        return true;
    }
    pub fn load_world(&self) {
        let start: i64 = System::current_time_millis();
        let config: ServerConfiguration = self.get_world().get_server().get_config();
        {
            let use_b_zip2: bool = true;
            let mut f_jag: File = null();
            let mut f_mem: File = null();
            let mut f_land_jag: File = null();
            let mut f_land_mem: File = null();
            {
                let map_fname: Str = cat!("./conf/server/data/maps/maps", 64);
                let land_fname: Str = cat!("./conf/server/data/maps/land", 64);
                f_jag = File::new_string(&cat!(map_fname, ".jag"));
                f_mem = File::new_string(&cat!(map_fname, ".mem"));
                f_land_jag = File::new_string(&cat!(land_fname, ".jag"));
                f_land_mem = File::new_string(&cat!(land_fname, ".mem"));
            }
            if f_jag.exists() {
                self.f().jag_archive.set(JContent::new());
                if !self.f().jag_archive.get().open(&f_jag.get_absolute_path(), use_b_zip2) {
                    self.f().jag_archive.set(null());
                }
            }
            if f_mem.exists() {
                self.f().mem_archive.set(JContent::new());
                if !self.f().mem_archive.get().open(&f_mem.get_absolute_path(), use_b_zip2) {
                    self.f().mem_archive.set(null());
                }
            }
            if f_land_jag.exists() {
                self.f().land_jag_archive.set(JContent::new());
                if !self.f().land_jag_archive.get().open(&f_land_jag.get_absolute_path(), use_b_zip2) {
                    self.f().land_jag_archive.set(null());
                }
            }
            if f_land_mem.exists() {
                self.f().land_mem_archive.set(JContent::new());
                if !self.f().land_mem_archive.get().open(&f_land_mem.get_absolute_path(), use_b_zip2) {
                    self.f().land_mem_archive.set(null());
                }
            }
        }
        if self.f().jag_archive.get().is_null() && self.f().mem_archive.get().is_null() {
            let result1: Result<Flow<()>, Throwable> = attempt(|| {
                let mut archive_file: File = null();
                if config.f().member_world.get() {
                    archive_file = File::new_string(&s("./conf/server/data/Authentic_Landscape.orsc"));
                } else {
                    archive_file = File::new_string(&s("./conf/server/data/F2PLandscape.orsc"));
                }
                self.f().tile_archive.set(ZipFile::new_file(&archive_file));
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
        let mut sectors: i32 = 0;
        let floor_count: i32 = 4;
        let floor_height: i32 = Constants::MAX_HEIGHT / floor_count;
        for lvl in 0..floor_count {
            let wild_x: i32 = 2304;
            let wild_y: i32 = 1776 - lvl * 944;
            {
                let mut sx: i32 = 0;
                while sx <= Constants::MAX_WIDTH - Constants::REGION_SIZE {
                    {
                        let mut sy: i32 = 0;
                        while sy < 944 {
                            let x: i32 = (sx + wild_x) / Constants::REGION_SIZE;
                            let y: i32 = (sy + lvl * 944 + wild_y) / Constants::REGION_SIZE;
                            if self.load_section(x, y, lvl, sx, sy + 944 * lvl) {
                                sectors += 1;
                            }
                            sy += Constants::REGION_SIZE;
                        }
                    }
                    sx += Constants::REGION_SIZE;
                }
            }
        }
        let region_manager: RegionManager = self.get_world().get_region_manager();
        for lvl in 0..4 {
            for sx in 0..20 {
                for sy in 0..20 {
                    let region: Region = region_manager.get_region_2(sx * Constants::REGION_SIZE, sy * Constants::REGION_SIZE + Constants::REGION_SIZE * 20 * lvl);
                    region.check_region_values();
                }
            }
        }
    }
    pub fn get_world(&self) -> World {
        return self.f().world.get();
    }
}
