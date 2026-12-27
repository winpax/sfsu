const TS_DATA: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/themes.bin"));
const SS_DATA: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/syntaxes.bin"));

pub use postcard::Result;
use theme_set::Sets;

pub fn load_sets() -> Result<Sets> {
    let ts = postcard::from_bytes(TS_DATA)?;
    let ps = postcard::from_bytes(SS_DATA)?;

    Ok(Sets {
        themes: ts,
        syntax: ps,
    })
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
