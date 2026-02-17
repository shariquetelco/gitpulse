use crate::{app::App, theme::Theme};
use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{
        canvas::{Canvas, Line as CanvasLine},
        Block, BorderType, Borders, Gauge, Paragraph, Wrap,
    },
    Frame,
};

pub fn render(f: &mut Frame, app: &mut App) {
    let size = f.area();

    // ── Outer vertical layout ────────────────────────────────────────────
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(5),  // header
            Constraint::Min(10),    // canvas + side panels
            Constraint::Length(7),  // commit log
            Constraint::Length(1),  // help bar
        ])
        .split(size);

    render_header(f, app, rows[0]);

    // ── Middle: side panels + canvas ─────────────────────────────────────
    let cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(22),
            Constraint::Percentage(56),
            Constraint::Percentage(22),
        ])
        .split(rows[1]);

    render_branches(f, app, cols[0]);
    render_canvas(f, app, cols[1]);
    render_contributors(f, app, cols[2]);

    render_commit_log(f, app, rows[2]);
    render_help(f, app, rows[3]);
}

// ─────────────────────────────────────────────────────────────────────────────
// HEADER
// ─────────────────────────────────────────────────────────────────────────────
fn render_header(f: &mut Frame, app: &App, area: Rect) {
    let gd = &app.git_data;
    let al = app.animation.activity_level;

    let mode_label = if app.animation.day_mode {
        Span::styled("☀ ACTIVE", Style::default().fg(Color::Rgb(255, 220, 0)).add_modifier(Modifier::BOLD))
    } else {
        Span::styled("☽ QUIET", Style::default().fg(Color::Rgb(100, 120, 200)).add_modifier(Modifier::BOLD))
    };

    let conflict_badge = if gd.has_conflicts {
        Span::styled("  ⚠ CONFLICTS", Style::default().fg(Theme::conflict_red()).add_modifier(Modifier::BOLD))
    } else {
        Span::raw("")
    };

    // ASCII logo row
    let logo = vec![
        Span::styled("⚡", Style::default().fg(Color::Rgb(255, 215, 0)).add_modifier(Modifier::BOLD)),
        Span::styled(" GITPULSE", Style::default().fg(Theme::git_green()).add_modifier(Modifier::BOLD)),
        Span::styled("  │  ", Theme::dim_style()),
        Span::styled("repo: ", Theme::dim_style()),
        Span::styled(&gd.repo_name, Style::default().fg(Theme::commit_gold()).add_modifier(Modifier::BOLD)),
        Span::styled("  branch: ", Theme::dim_style()),
        Span::styled(&gd.current_branch, Style::default().fg(Theme::branch_blue()).add_modifier(Modifier::BOLD)),
        Span::styled("  │  ", Theme::dim_style()),
        mode_label,
        conflict_badge,
    ];

    // Stats row
    let commits_hr_label = format!("{:.0} commits/hr", gd.commit_rate);
    let stats_row = vec![
        Span::styled("commits: ", Theme::dim_style()),
        Span::styled(gd.total_commits.to_string(), Style::default().fg(Theme::neon_green())),
        Span::styled("  merges: ", Theme::dim_style()),
        Span::styled(gd.merge_count.to_string(), Style::default().fg(Theme::merge_cyan())),
        Span::styled("  branches: ", Theme::dim_style()),
        Span::styled(gd.branches.len().to_string(), Style::default().fg(Theme::branch_blue())),
        Span::styled("  contributors: ", Theme::dim_style()),
        Span::styled(gd.contributors.len().to_string(), Style::default().fg(Theme::hot_pink())),
        Span::styled("  │  ", Theme::dim_style()),
        Span::styled(commits_hr_label, Style::default().fg(Theme::activity_color(al))),
    ];

    // Activity gauge
    let gauge = Gauge::default()
        .block(Block::default())
        .gauge_style(
            Style::default()
                .fg(Theme::gauge_color(al))
                .bg(Color::Rgb(20, 25, 30)),
        )
        .ratio(al)
        .label(Span::styled(
            format!("ACTIVITY {:.0}%", al * 100.0),
            Style::default()
                .fg(Color::Rgb(220, 220, 220))
                .add_modifier(Modifier::BOLD),
        ));

    let header_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
        ])
        .split(area);

    let border_line = "═".repeat(area.width as usize);
    let border = Paragraph::new(Line::from(Span::styled(border_line, Style::default().fg(Color::Rgb(0, 80, 50)))));

    f.render_widget(Paragraph::new(Line::from(logo)), header_layout[0]);
    f.render_widget(Paragraph::new(Line::from(stats_row)), header_layout[1]);
    f.render_widget(gauge, header_layout[2]);
    f.render_widget(border.clone(), header_layout[3]);
    // skip [4] — used as padding
    let _ = border;
}

// ─────────────────────────────────────────────────────────────────────────────
// BRANCHES panel
// ─────────────────────────────────────────────────────────────────────────────
fn render_branches(f: &mut Frame, app: &App, area: Rect) {
    let gd = &app.git_data;

    let mut lines: Vec<Line> = Vec::new();
    let total = gd.branches.len();

    for (i, branch) in gd.branches.iter().enumerate() {
        let is_last = i == total - 1;
        let prefix = if branch.is_head {
            if is_last { "  └◉ " } else { "  ├◉ " }
        } else {
            if is_last { "  └○ " } else { "  ├○ " }
        };

        let name_style = if branch.is_head {
            Theme::branch_head_style()
        } else {
            Theme::branch_other_style()
        };

        let head_tag = if branch.is_head {
            Span::styled(" HEAD", Style::default().fg(Theme::commit_gold()).add_modifier(Modifier::BOLD))
        } else {
            Span::raw("")
        };

        lines.push(Line::from(vec![
            Span::styled(prefix, Theme::dim_style()),
            Span::styled(branch.name.clone(), name_style),
            head_tag,
        ]));

        // Draw connector for non-last items
        if !is_last {
            lines.push(Line::from(Span::styled("  │", Theme::dim_style())));
        }
    }

    // Scroll pulse — animate a small indicator on current branch
    let pulse_chars = ['◉', '◎', '●', '◎'];
    let pulse = pulse_chars[(app.tick_count / 8) as usize % pulse_chars.len()];
    lines.push(Line::from(Span::raw("")));
    lines.push(Line::from(vec![
        Span::styled(format!("  {} WATCHING", pulse), Style::default().fg(Theme::neon_green())),
    ]));

    let block = Block::default()
        .title(Span::styled(
            " BRANCHES ",
            Style::default().fg(Theme::branch_blue()).add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(Color::Rgb(0, 60, 120)));

    f.render_widget(
        Paragraph::new(lines)
            .block(block)
            .wrap(Wrap { trim: true }),
        area,
    );
}

// ─────────────────────────────────────────────────────────────────────────────
// ANIMATION CANVAS
// ─────────────────────────────────────────────────────────────────────────────
fn render_canvas(f: &mut Frame, app: &mut App, area: Rect) {
    // Keep animation dimensions in sync with actual terminal size
    let inner_w = area.width.saturating_sub(2) as u16;
    let inner_h = area.height.saturating_sub(2) as u16;
    app.animation.canvas_width = inner_w;
    app.animation.canvas_height = inner_h;

    let cw = inner_w as f64;
    let ch = inner_h as f64;

    // Snapshot data needed for the closure
    let particles: Vec<_> = app.animation.particles.clone();
    let lightning_bolts: Vec<_> = app.animation.lightning_bolts.clone();
    let day_mode = app.animation.day_mode;
    let frame = app.animation.frame;
    let has_conflicts = app.git_data.has_conflicts;
    let merge_count = app.git_data.merge_count;

    let bg_color = if day_mode {
        Color::Rgb(2, 6, 10)
    } else {
        Color::Rgb(1, 3, 8)
    };

    // Title for the canvas block
    let canvas_title = if has_conflicts {
        Span::styled(" ⛈  CONFLICT STORM ", Style::default().fg(Theme::conflict_red()).add_modifier(Modifier::BOLD))
    } else if merge_count > 3 {
        Span::styled(" ⚡ HIGH MERGE ACTIVITY ", Style::default().fg(Theme::merge_cyan()).add_modifier(Modifier::BOLD))
    } else if day_mode {
        Span::styled(" ☀ LIVE ACTIVITY ", Style::default().fg(Theme::commit_gold()).add_modifier(Modifier::BOLD))
    } else {
        Span::styled(" ☽ QUIET NIGHT ", Style::default().fg(Color::Rgb(80, 100, 180)).add_modifier(Modifier::BOLD))
    };

    let block = Block::default()
        .title(canvas_title)
        .borders(Borders::ALL)
        .border_type(BorderType::Double)
        .border_style(if has_conflicts {
            Style::default().fg(Theme::conflict_red())
        } else if day_mode {
            Style::default().fg(Theme::git_green())
        } else {
            Style::default().fg(Color::Rgb(0, 50, 80))
        })
        .style(Style::default().bg(bg_color));

    let canvas = Canvas::default()
        .block(block)
        .x_bounds([0.0, cw])
        .y_bounds([0.0, ch])
        .background_color(bg_color)
        .paint(move |ctx| {
            // Draw branch tree in background (faint ASCII art)
            draw_branch_tree_bg(ctx, cw, ch, frame);

            // Draw particles
            for p in &particles {
                let draw_y = ch - p.y;
                if draw_y >= 0.0 && draw_y <= ch {
                    ctx.print(
                        p.x,
                        draw_y,
                        Line::from(Span::styled(
                            p.ch.to_string(),
                            Style::default().fg(p.color),
                        )),
                    );
                }
            }

            // Draw lightning bolts
            for bolt in &lightning_bolts {
                for i in 0..bolt.segments.len().saturating_sub(1) {
                    let (x1, y1) = bolt.segments[i];
                    let (x2, y2) = bolt.segments[i + 1];
                    ctx.draw(&CanvasLine {
                        x1,
                        y1: ch - y1,
                        x2,
                        y2: ch - y2,
                        color: bolt.color,
                    });
                }
                // Draw a bright midpoint flash
                if let Some(&(mx, my)) = bolt.segments.get(bolt.segments.len() / 2) {
                    ctx.print(
                        mx,
                        ch - my,
                        Line::from(Span::styled(
                            "⚡".to_string(),
                            Style::default().fg(bolt.color).add_modifier(Modifier::BOLD),
                        )),
                    );
                }
            }
        });

    f.render_widget(canvas, area);
}

/// Draws a subtle, slowly-animated branch tree pattern in the canvas background
fn draw_branch_tree_bg(
    ctx: &mut ratatui::widgets::canvas::Context,
    cw: f64,
    ch: f64,
    frame: u64,
) {
    let tree_x = cw * 0.75;
    let sway = ((frame as f64 * 0.03).sin() * 1.5) as i32;

    let trunk_col = Color::Rgb(20, 60, 20);
    let branch_col = Color::Rgb(15, 80, 30);
    let leaf_col = Color::Rgb(10, 100, 40);

    // Trunk
    for row in 0..8u32 {
        let y = ch * 0.15 + row as f64 * 1.5;
        ctx.print(
            tree_x,
            ch - y,
            Line::from(Span::styled("│", Style::default().fg(trunk_col))),
        );
    }

    // Left branch
    ctx.print(
        tree_x - 4.0 + sway as f64 * 0.3,
        ch - ch * 0.3,
        Line::from(Span::styled("╱──◉", Style::default().fg(branch_col))),
    );

    // Right branch
    ctx.print(
        tree_x + 1.0 + sway as f64 * 0.2,
        ch - ch * 0.42,
        Line::from(Span::styled("╲──○", Style::default().fg(branch_col))),
    );

    // Upper left branch
    ctx.print(
        tree_x - 6.0,
        ch - ch * 0.55,
        Line::from(Span::styled("╱─○", Style::default().fg(leaf_col))),
    );

    // Upper right branch
    ctx.print(
        tree_x + 2.0,
        ch - ch * 0.60,
        Line::from(Span::styled("╲─○", Style::default().fg(leaf_col))),
    );

    // Crown
    ctx.print(
        tree_x - 1.0 + sway as f64 * 0.1,
        ch - ch * 0.70,
        Line::from(Span::styled("◉", Style::default().fg(Color::Rgb(0, 80, 0)))),
    );
}

// ─────────────────────────────────────────────────────────────────────────────
// CONTRIBUTORS panel
// ─────────────────────────────────────────────────────────────────────────────
fn render_contributors(f: &mut Frame, app: &App, area: Rect) {
    let gd = &app.git_data;
    let max_commits = gd
        .contributors
        .iter()
        .map(|c| c.commit_count)
        .max()
        .unwrap_or(1) as f64;

    let mut lines: Vec<Line> = Vec::new();

    for (i, contrib) in gd.contributors.iter().enumerate() {
        let color = Theme::contributor_color(i);
        let bar_len = (contrib.commit_count as f64 / max_commits * 8.0) as usize;
        let bar = "█".repeat(bar_len) + &"░".repeat(8 - bar_len);

        // Truncate long names
        let name = if contrib.name.len() > 12 {
            format!("{:.12}", contrib.name)
        } else {
            format!("{:<12}", contrib.name)
        };

        let avatar = ['◉', '◎', '●', '○', '◐', '◑', '◒', '◓', '◔', '◕'][i % 10];

        lines.push(Line::from(vec![
            Span::styled(format!(" {avatar} "), Style::default().fg(color).add_modifier(Modifier::BOLD)),
            Span::styled(name, Style::default().fg(color)),
            Span::styled(format!(" {:>3}", contrib.commit_count), Style::default().fg(Theme::commit_gold())),
        ]));
        lines.push(Line::from(vec![
            Span::styled("    ", Style::default()),
            Span::styled(bar, Style::default().fg(color)),
        ]));
    }

    if gd.contributors.is_empty() {
        lines.push(Line::from(Span::styled(
            "  No commits yet",
            Theme::dim_style(),
        )));
    }

    let block = Block::default()
        .title(Span::styled(
            " CONTRIBUTORS ",
            Style::default().fg(Theme::hot_pink()).add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(Color::Rgb(100, 0, 80)));

    f.render_widget(
        Paragraph::new(lines)
            .block(block)
            .wrap(Wrap { trim: true }),
        area,
    );
}

// ─────────────────────────────────────────────────────────────────────────────
// COMMIT LOG
// ─────────────────────────────────────────────────────────────────────────────
fn render_commit_log(f: &mut Frame, app: &App, area: Rect) {
    let gd = &app.git_data;
    let now = chrono::Utc::now();

    let mut lines: Vec<Line> = Vec::new();

    for commit in gd.commits.iter().take(5) {
        let age = now.signed_duration_since(commit.timestamp);
        let age_str = if age.num_seconds() < 60 {
            format!("{}s ago", age.num_seconds())
        } else if age.num_minutes() < 60 {
            format!("{}m ago", age.num_minutes())
        } else if age.num_hours() < 24 {
            format!("{}h ago", age.num_hours())
        } else {
            format!("{}d ago", age.num_days())
        };

        let (icon, style) = if commit.is_merge {
            ("⇌", Theme::merge_style())
        } else {
            ("●", Theme::commit_style())
        };

        // Truncate message
        let msg = if commit.message.len() > 50 {
            format!("{:.50}…", commit.message)
        } else {
            commit.message.clone()
        };

        // Author — truncate
        let author = if commit.author.len() > 12 {
            format!("{:.12}", commit.author)
        } else {
            format!("{:<12}", commit.author)
        };

        lines.push(Line::from(vec![
            Span::styled(format!(" {icon} "), style),
            Span::styled(commit.id.clone(), Style::default().fg(Color::Rgb(150, 100, 200))),
            Span::styled("  ", Style::default()),
            Span::styled(msg, Style::default().fg(Color::Rgb(200, 200, 200))),
            Span::styled(format!("  {author}"), Style::default().fg(Theme::neon_green())),
            Span::styled(format!("  {age_str}"), Theme::dim_style()),
        ]));
    }

    if gd.commits.is_empty() {
        lines.push(Line::from(Span::styled(
            "  No commits found",
            Theme::dim_style(),
        )));
    }

    let block = Block::default()
        .title(Span::styled(
            " RECENT COMMITS ",
            Style::default().fg(Theme::commit_gold()).add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(Color::Rgb(80, 60, 0)));

    f.render_widget(Paragraph::new(lines).block(block), area);
}

// ─────────────────────────────────────────────────────────────────────────────
// HELP BAR
// ─────────────────────────────────────────────────────────────────────────────
fn render_help(f: &mut Frame, app: &App, area: Rect) {
    let al = app.animation.activity_level;
    let speed = app.speed_multiplier;

    let line = Line::from(vec![
        Span::styled(" [q] quit", Theme::dim_style()),
        Span::styled("  [r] refresh", Theme::dim_style()),
        Span::styled("  [+/-] speed", Theme::dim_style()),
        Span::styled(format!("  speed: {:.1}x", speed), Style::default().fg(Theme::commit_gold())),
        Span::styled("  │  ", Theme::dim_style()),
        Span::styled(
            format!("activity: {:.0}%", al * 100.0),
            Style::default().fg(Theme::activity_color(al)),
        ),
        Span::styled("  │  github.com/shariquetelco/gitpulse", Theme::dim_style()),
    ]);

    f.render_widget(Paragraph::new(line), area);
}
