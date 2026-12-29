//! Player and general UI settings bounds.

pub const MIN_ENGINE: i32 = 0;
pub const MAX_ENGINE: i32 = 1;
pub const MIN_RENDER: i32 = 0;
pub const MAX_RENDER: i32 = 1;
pub const MIN_SIZE: i32 = 0;
pub const MAX_SIZE: i32 = 3;
pub const MIN_SCALE: i32 = 0;
pub const MAX_SCALE: i32 = 4;
pub const MIN_BACKGROUND: i32 = 0;
pub const MAX_BACKGROUND: i32 = 2;
pub const MIN_BUFFER: i32 = 1;
pub const MAX_BUFFER: i32 = 10;
pub const MIN_WALL: i32 = 0;
pub const MAX_WALL: i32 = 4;
pub const MIN_WALL_TYPE: i32 = 0;
pub const MAX_WALL_TYPE: i32 = 2;
pub const MIN_SITE_MODE: i32 = 0;
pub const MAX_SITE_MODE: i32 = 1;
pub const MIN_SYNC_MODE: i32 = 0;
pub const MAX_SYNC_MODE: i32 = 2;

pub fn engine(value: i32) -> i32 {
    value.clamp(MIN_ENGINE, MAX_ENGINE)
}

pub fn render(value: i32) -> i32 {
    value.clamp(MIN_RENDER, MAX_RENDER)
}

pub fn player_size(value: i32) -> i32 {
    value.clamp(MIN_SIZE, MAX_SIZE)
}

pub fn scale(value: i32) -> i32 {
    value.clamp(MIN_SCALE, MAX_SCALE)
}

pub fn background(value: i32) -> i32 {
    value.clamp(MIN_BACKGROUND, MAX_BACKGROUND)
}

pub fn buffer(value: i32) -> i32 {
    value.clamp(MIN_BUFFER, MAX_BUFFER)
}

pub fn wall(value: i32) -> i32 {
    value.clamp(MIN_WALL, MAX_WALL)
}

pub fn wall_type(value: i32) -> i32 {
    value.clamp(MIN_WALL_TYPE, MAX_WALL_TYPE)
}

pub fn site_mode(value: i32) -> i32 {
    value.clamp(MIN_SITE_MODE, MAX_SITE_MODE)
}

pub fn sync_mode(value: i32) -> i32 {
    value.clamp(MIN_SYNC_MODE, MAX_SYNC_MODE)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn player_engine_and_render_select_the_known_backends() {
        assert_eq!(0, engine(-1));
        assert_eq!(1, engine(1));
        assert_eq!(1, engine(9));
        assert_eq!(0, render(-1));
        assert_eq!(1, render(9));
    }

    #[test]
    fn player_layout_and_memory_settings_are_bounded() {
        assert_eq!(0, player_size(-1));
        assert_eq!(3, player_size(9));
        assert_eq!(0, scale(-1));
        assert_eq!(4, scale(9));
        assert_eq!(0, background(-1));
        assert_eq!(2, background(9));
        assert_eq!(1, buffer(-1));
        assert_eq!(10, buffer(99));
    }

    #[test]
    fn wall_and_sync_settings_are_bounded() {
        assert_eq!(0, wall(-1));
        assert_eq!(4, wall(9));
        assert_eq!(0, wall_type(-1));
        assert_eq!(2, wall_type(9));
        assert_eq!(0, site_mode(-1));
        assert_eq!(1, site_mode(9));
        assert_eq!(0, sync_mode(-1));
        assert_eq!(2, sync_mode(9));
    }
}
