use syntect::{
    dumps,
    highlighting::{Theme, ThemeSet},
    parsing::{SyntaxReference, SyntaxSet},
};

const TS_DATA: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/themes.bin"));
const SS_DATA: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/syntaxes.bin"));

pub use bincode::Result;

pub struct Sets {
    pub themes: ThemeSet,
    pub syntax: SyntaxSet,
}

impl Sets {
    pub fn load() -> Result<Self> {
        let ts: ThemeSet = dumps::from_binary(TS_DATA);
        let ps: SyntaxSet = dumps::from_uncompressed_data(SS_DATA)?;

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
