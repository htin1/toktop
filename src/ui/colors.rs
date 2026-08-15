use crate::provider::Provider;
use ratatui::style::Color;

pub struct ColorPalette {
    pub primary: Color,
    pub accent: Color,
    pub error: Color,
    pub chart_colors: Vec<Color>,
    pub selected_bg: Color,
    pub selected_fg: Color,
}

impl ColorPalette {
    pub fn for_provider(provider: Provider) -> Self {
        match provider {
            Provider::Anthropic => Self::anthropic(),
            Provider::OpenAI => Self::openai(),
            Provider::OpenRouter => Self::openrouter(),
        }
    }

    fn openrouter() -> Self {
        Self {
            // OpenRouter brand - dark night theme with amber accent
            primary: Color::Rgb(0xF5, 0xBE, 0x43), // Amber
            // Soft teal accent
            accent: Color::LightCyan,
            // Error red
            error: Color::Red,
            // Hue-spread palette: distinct warm/cool alternation so stacked
            // segments (models/keys) are easy to tell apart
            chart_colors: vec![
                Color::Rgb(0xF5, 0xBE, 0x43), // Amber
                Color::Rgb(0x2D, 0xD4, 0xBF), // Teal
                Color::Rgb(0xF8, 0x76, 0x2E), // Orange
                Color::Rgb(0x9B, 0x5D, 0xE5), // Purple
                Color::Rgb(0x38, 0xBD, 0xF8), // Sky blue
                Color::Rgb(0xE0, 0x6C, 0x75), // Rose
                Color::Rgb(0x6B, 0xC9, 0x6B), // Green
                Color::Rgb(0xC0, 0x84, 0xFC), // Violet
            ],
            // Amber for selected background
            selected_bg: Color::Rgb(0xF5, 0xBE, 0x43),
            selected_fg: Color::Black,
        }
    }

    fn anthropic() -> Self {
        Self {
            // Book Cloth - warm reddish-orange
            primary: Color::Rgb(0xCC, 0x78, 0x5C),
            // Focus blue (for accents)
            accent: Color::Rgb(0x61, 0xAA, 0xF2),
            // Error red
            error: Color::Rgb(0xBF, 0x4D, 0x43),
            // Warm brand tint interleaved with cool accents for clear separation
            chart_colors: vec![
                Color::Rgb(0xCC, 0x78, 0x5C), // Book Cloth - reddish-orange
                Color::Rgb(0x61, 0xAA, 0xF2), // Focus blue
                Color::Rgb(0xD4, 0xA2, 0x7F), // Kraft - warm brown
                Color::Rgb(0x6B, 0xC9, 0x6B), // Sage green
                Color::Rgb(0xE0, 0x6C, 0x75), // Rose
                Color::Rgb(0x9B, 0x5D, 0xE5), // Purple
                Color::Rgb(0x2D, 0xD4, 0xBF), // Teal
                Color::Rgb(0xE0, 0xB8, 0x4C), // Mustard
            ],
            // Book Cloth for selected background
            selected_bg: Color::Rgb(0xCC, 0x78, 0x5C),
            selected_fg: Color::Rgb(0xFF, 0xFF, 0xFF), // White text
        }
    }

    fn openai() -> Self {
        Self {
            // Cool blue
            primary: Color::Cyan,
            // Green accent
            accent: Color::Green,
            // Red for errors
            error: Color::Red,
            // Distinct color palette - maximized contrast between adjacent colors
            chart_colors: vec![
                Color::Rgb(0x4A, 0x90, 0xE2), // Bright blue
                Color::Rgb(0x50, 0xC8, 0x78), // Mint green
                Color::Rgb(0xE7, 0x4C, 0x3C), // Coral red
                Color::Rgb(0xF3, 0x9C, 0x12), // Orange
                Color::Rgb(0x9B, 0x59, 0xB6), // Purple
                Color::Rgb(0x1A, 0xBC, 0x9C), // Turquoise
                Color::Rgb(0xE6, 0x7E, 0x22), // Dark orange
                Color::Rgb(0x8E, 0x44, 0xAD), // Deep purple
                Color::Rgb(0x27, 0xAE, 0x60), // Emerald
                Color::Rgb(0xE9, 0x1E, 0x63), // Pink
                Color::Rgb(0x00, 0xBC, 0xD4), // Cyan
                Color::Rgb(0xFF, 0xEB, 0x3B), // Yellow
                Color::Rgb(0x79, 0x55, 0x48), // Brown
                Color::Rgb(0x60, 0x7D, 0x8B), // Blue gray
                Color::Rgb(0xCD, 0xDC, 0x39), // Lime
            ],
            // Cyan for selected background
            selected_bg: Color::Cyan,
            selected_fg: Color::Black,
        }
    }
}
