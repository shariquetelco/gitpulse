use ratatui::style::{Color, Modifier, Style};

pub struct Theme;

impl Theme {
    // Core git-inspired palette
    pub fn git_green() -> Color { Color::Rgb(0, 255, 65) }
    pub fn neon_green() -> Color { Color::Rgb(57, 255, 20) }
    pub fn commit_gold() -> Color { Color::Rgb(255, 215, 0) }
    pub fn branch_blue() -> Color { Color::Rgb(30, 144, 255) }
    pub fn merge_cyan() -> Color { Color::Rgb(0, 255, 255) }
    pub fn conflict_red() -> Color { Color::Rgb(255, 50, 50) }
    pub fn hot_pink() -> Color { Color::Rgb(255, 20, 147) }
    pub fn neon_orange() -> Color { Color::Rgb(255, 120, 0) }
    pub fn star_blue() -> Color { Color::Rgb(180, 200, 255) }
    pub fn dim() -> Color { Color::Rgb(70, 80, 90) }
    pub fn muted_green() -> Color { Color::Rgb(80, 160, 80) }

    pub fn header_style() -> Style {
        Style::default()
            .fg(Self::git_green())
            .add_modifier(Modifier::BOLD)
    }

    pub fn title_style() -> Style {
        Style::default()
            .fg(Self::commit_gold())
            .add_modifier(Modifier::BOLD)
    }

    pub fn branch_head_style() -> Style {
        Style::default()
            .fg(Self::neon_green())
            .add_modifier(Modifier::BOLD)
    }

    pub fn branch_other_style() -> Style {
        Style::default().fg(Self::branch_blue())
    }

    pub fn commit_style() -> Style {
        Style::default().fg(Self::commit_gold())
    }

    pub fn merge_style() -> Style {
        Style::default().fg(Self::merge_cyan())
    }

    pub fn conflict_style() -> Style {
        Style::default()
            .fg(Self::conflict_red())
            .add_modifier(Modifier::BOLD)
    }

    pub fn dim_style() -> Style {
        Style::default().fg(Self::dim())
    }

    pub fn contributor_color(index: usize) -> Color {
        [
            Color::Rgb(0, 255, 65),
            Color::Rgb(255, 215, 0),
            Color::Rgb(0, 255, 255),
            Color::Rgb(30, 144, 255),
            Color::Rgb(255, 20, 147),
            Color::Rgb(255, 120, 0),
            Color::Rgb(180, 200, 255),
            Color::Rgb(57, 255, 20),
            Color::Rgb(255, 100, 100),
            Color::Rgb(100, 255, 200),
        ][index % 10]
    }

    pub fn activity_color(level: f64) -> Color {
        if level > 0.8 {
            Color::Rgb(255, 50, 50)
        } else if level > 0.6 {
            Color::Rgb(255, 140, 0)
        } else if level > 0.4 {
            Color::Rgb(255, 215, 0)
        } else if level > 0.2 {
            Color::Rgb(0, 255, 65)
        } else {
            Color::Rgb(0, 100, 40)
        }
    }

    pub fn gauge_color(level: f64) -> Color {
        if level > 0.8 {
            Color::Rgb(255, 60, 60)
        } else if level > 0.5 {
            Color::Rgb(255, 180, 0)
        } else {
            Color::Rgb(0, 220, 60)
        }
    }
}
