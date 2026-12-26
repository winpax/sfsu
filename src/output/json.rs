use std::{
    io::{BufRead, BufReader, Cursor, Read},
    sync::atomic::Ordering,
};

use syntect::{easy::HighlightLines, highlighting::Style, util::as_24_bit_terminal_escaped};
use termbg::Theme;

use crate::COLOR_ENABLED;

#[derive(Debug, Clone)]
pub struct JsonWriter<R> {
    content: R,
    theme: Theme,
}

impl JsonWriter<Cursor<String>> {
    pub fn from_json(value: &impl serde::Serialize) -> serde_json::Result<Self> {
        Ok(Self {
            content: Cursor::new(serde_json::to_string_pretty(&value)?),
            theme: Theme::Dark,
        })
    }

    pub fn from_string(value: impl Into<String>) -> Self {
        Self {
            content: Cursor::new(value.into()),
            theme: Theme::Dark,
        }
    }
}

impl<R> JsonWriter<R> {
    pub fn set_theme(&mut self, theme: Theme) {
        self.theme = theme;
    }
}

impl<T: Read> JsonWriter<BufReader<T>> {
    pub fn from_reader(r: T) -> Self {
        Self {
            content: BufReader::new(r),
            theme: Theme::Dark,
        }
    }
}

impl<R: BufRead> JsonWriter<R> {
    pub fn write(mut self, mut f: impl std::io::Write) -> std::io::Result<()> {
        if COLOR_ENABLED.load(Ordering::Relaxed) {
            let br = BufReader::new(self.content);

            let theme_data = themes::Sets::load().unwrap();
            let theme = if self.theme == Theme::Light {
                theme_data.get_light_theme()
            } else {
                theme_data.get_dark_theme()
            };

            let syntax = theme_data.get_json();

            let mut highlighter = HighlightLines::new(syntax, theme);

            for line in br.lines().flatten() {
                let line = line + "\n";
                let ranges: Vec<(Style, &str)> = highlighter
                    .highlight_line(&line, &theme_data.syntax)
                    .unwrap();
                write!(f, "{}", as_24_bit_terminal_escaped(&ranges[..], false))?;
            }

            // Clear the formatting
            writeln!(f, "\x1b[0m")?;
        } else {
            let mut buf = String::new();
            let content = self.content.read_to_string(&mut buf).unwrap();
            writeln!(f, "{content}")?;
        }

        Ok(())
    }
}
