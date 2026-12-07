use syntect::{dumps, highlighting::ThemeSet, parsing::SyntaxSet};

const TS_DATA: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/themes.bin"));
const SS_DATA: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/syntaxes.bin"));

pub use bincode::Result;

pub fn load_themes() -> Result<ThemeSet> {
    let ts: ThemeSet = dumps::from_binary(TS_DATA);
    Ok(ts)
}

pub fn load_syntaxes() -> Result<SyntaxSet> {
    let ps: SyntaxSet = dumps::from_uncompressed_data(SS_DATA)?;
    Ok(ps)
}
