use syntect::{
    highlighting::{Theme, ThemeSet},
    parsing::{SyntaxReference, SyntaxSet},
};

const TS_DATA: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/themes.bin"));
const SS_DATA: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/syntaxes.bin"));

pub use postcard::Result;

pub struct Sets {
    pub themes: ThemeSet,
    pub syntax: SyntaxSet,
}

impl Sets {
    pub fn load() -> Result<Self> {
        let ts: ThemeSet = postcard::from_bytes(TS_DATA)?;
        let ps: SyntaxSet = postcard::from_bytes(SS_DATA)?;

        Ok(Self {
            themes: ts,
            syntax: ps,
        })
    }

    pub fn get_light_theme(&self) -> &Theme {
        self.themes.themes.get("Catppuccin Latte").unwrap()
    }

    pub fn get_dark_theme(&self) -> &Theme {
        self.themes.themes.get("Catppuccin Mocha").unwrap()
    }

    pub fn get_json(&self) -> &SyntaxReference {
        self.syntax.find_syntax_by_extension("json").unwrap()
    }
}

#[cfg(test)]
mod tests {
    use crate::Sets;

    #[test]
    fn test_load_themes() {
        let themes = Sets::load().expect("themes loaded");

        let _light = themes.get_light_theme();
        let _dark = themes.get_dark_theme();
        let _json = themes.get_json();
    }
}
