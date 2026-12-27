pub const SETS_DATA: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/sets.bin"));

pub use postcard::Result;
use theme_set::Sets;

pub fn load_sets() -> Result<Sets> {
    postcard::from_bytes(SETS_DATA)
}

#[cfg(test)]
mod tests {
    use crate::load_sets;

    #[test]
    fn test_load_themes() {
        let themes = load_sets().expect("themes loaded");

        let _light = themes.get_light_theme();
        let _dark = themes.get_dark_theme();
        let _json = themes.get_json();
    }
}
