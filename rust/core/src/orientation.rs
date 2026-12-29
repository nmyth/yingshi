//! Playback orientation decisions. Android maps these semantic codes to ActivityInfo constants.

pub const UNSPECIFIED: i32 = 0;
pub const PORTRAIT: i32 = 1;
pub const LANDSCAPE: i32 = 2;
pub const REVERSE_LANDSCAPE: i32 = 3;
pub const USER_PORTRAIT: i32 = 4;
pub const SENSOR_LANDSCAPE: i32 = 5;
pub const FULL_USER: i32 = 6;

pub fn screen(portrait: bool, landscape: bool, rotation_90: bool) -> i32 {
    if portrait {
        PORTRAIT
    } else if landscape && rotation_90 {
        LANDSCAPE
    } else if landscape {
        REVERSE_LANDSCAPE
    } else {
        UNSPECIFIED
    }
}

pub fn rotate(landscape: bool) -> i32 {
    if landscape {
        USER_PORTRAIT
    } else {
        SENSOR_LANDSCAPE
    }
}

pub fn enter_fullscreen(portrait_video: bool) -> i32 {
    if portrait_video {
        USER_PORTRAIT
    } else {
        SENSOR_LANDSCAPE
    }
}

pub fn exit_fullscreen(portrait_mode: bool) -> i32 {
    if portrait_mode {
        USER_PORTRAIT
    } else {
        FULL_USER
    }
}

pub fn player(rotate: bool, allow_full_user: bool, landscape: bool) -> i32 {
    if !rotate && allow_full_user {
        FULL_USER
    } else if rotate || !landscape {
        USER_PORTRAIT
    } else {
        SENSOR_LANDSCAPE
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn screen_maps_configuration_and_rotation() {
        assert_eq!(PORTRAIT, screen(true, false, false));
        assert_eq!(LANDSCAPE, screen(false, true, true));
        assert_eq!(REVERSE_LANDSCAPE, screen(false, true, false));
        assert_eq!(UNSPECIFIED, screen(false, false, false));
    }

    #[test]
    fn rotate_and_enter_fullscreen_follow_landscape_or_portrait_video() {
        assert_eq!(USER_PORTRAIT, rotate(true));
        assert_eq!(SENSOR_LANDSCAPE, rotate(false));
        assert_eq!(USER_PORTRAIT, enter_fullscreen(true));
        assert_eq!(SENSOR_LANDSCAPE, enter_fullscreen(false));
    }

    #[test]
    fn exit_fullscreen_uses_full_user_for_landscape() {
        assert_eq!(USER_PORTRAIT, exit_fullscreen(true));
        assert_eq!(FULL_USER, exit_fullscreen(false));
    }

    #[test]
    fn player_allows_full_user_only_when_not_rotating() {
        assert_eq!(FULL_USER, player(false, true, true));
        assert_eq!(FULL_USER, player(false, true, false));
        assert_eq!(USER_PORTRAIT, player(true, true, true));
        assert_eq!(USER_PORTRAIT, player(false, false, false));
        assert_eq!(SENSOR_LANDSCAPE, player(false, false, true));
    }
}
