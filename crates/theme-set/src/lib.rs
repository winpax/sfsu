use syntect::{
    highlighting::{Theme, ThemeSet},
    parsing::{SyntaxReference, SyntaxSet},
};

#[derive(Debug, serde_derive::Deserialize, serde_derive::Serialize)]
pub struct Sets {
    pub themes: ThemeSet,
    pub syntax: SyntaxSet,
}

impl Sets {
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
