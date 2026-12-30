//! Turns a match, a session or a week into a picture to post elsewhere. The
//! picture is drawn away from the screen, always at the same size.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError, mpsc};
use std::time::{Duration, Instant};
use std::{fs, io};

use aventas_core::model::{Dashboard, Match, MatchResult, RankRef};
use aventas_core::rank;
use aventas_core::recap::{Recap, Span};
use eframe::egui::{
    self, Align2, Color32, ColorImage, CornerRadius, Pos2, RawInput, Rect, TextureHandle, TexturesDelta, Ui, Vec2,
    ViewportId, pos2, vec2,
};
use eframe::egui_wgpu::{RenderState, Renderer, RendererOptions, ScreenDescriptor, wgpu};
use egui_system_font_provider::SystemFontProvider;

use crate::art::{self, Art};
use crate::foil::Finish;
#[cfg(windows)]
use crate::pages::FILM_RATE;
use crate::pages::{FILM_DENSITY, FILM_SIZE, Reel};
use crate::theme::{self, BG, LOSS, SOFT, TEXT, WIN};
use crate::video::VideoError;
use crate::widgets::{paint_display, paint_fitted, result_color, rr};
use crate::{format, stage};

/// Four by five, the tallest shape Instagram shows whole.
pub const SIZE: Vec2 = vec2(540.0, 675.0);
/// Pictures are 1080 by 1350 pixels.
const DENSITY: f32 = 2.0;
/// How long to wait for game art before going without it.
const PATIENCE: Duration = Duration::from_secs(8);
const PAD: f32 = 36.0;

#[derive(Debug, Clone, PartialEq)]
pub enum Subject {
    Match(Box<Match>),
    Recap(Box<Recap>),
    Player(Box<Face>),
}

/// An agent or a map on the back of a player's card.
#[derive(Debug, Clone, PartialEq)]
pub struct Row {
    pub name: String,
    pub games: u32,
    pub win_rate: f64,
}

/// One side of a player's own card.
#[derive(Debug, Clone, PartialEq)]
pub struct Face {
    pub back: bool,
    pub name: String,
    pub level: u32,
    pub rank: RankRef,
    pub peak: RankRef,
    pub figures: [(String, &'static str); 4],
    /// Most played first.
    pub agents: Vec<Row>,
    pub maps: Vec<Row>,
}

impl Face {
    /// The front of the player's card, once they have played.
    pub fn of(dashboard: &Dashboard) -> Option<Self> {
        let (player, s) = (&dashboard.player, &dashboard.statistics);
        let rows = |from: &[aventas_core::model::Breakdown]| -> Vec<Row> {
            let row =
                |b: &aventas_core::model::Breakdown| Row { name: b.name.clone(), games: b.games, win_rate: b.win_rate };
            from.iter().take(3).map(row).collect()
        };
        (!dashboard.agents.is_empty()).then(|| Self {
            back: false,
            name: player.riot_id.clone(),
            level: player.account_level,
            rank: player.current_rank.clone(),
            peak: player.peak_rank.clone(),
            figures: [
                (format::percent(s.win_rate), "Win rate"),
                (format::ratio(s.kd), "K/D"),
                (format::int(s.acs), "Combat score"),
                (format::percent(s.headshot_percent), "Headshots"),
            ],
            agents: rows(&dashboard.agents),
            maps: rows(&dashboard.maps),
        })
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Card {
    pub player: String,
    /// The title a Pro member picked.
    pub title: Option<String>,
    pub accent: Color32,
    pub subject: Subject,
    pub now: i64,
}

impl Card {
    /// What the saved file is called, without the ending.
    fn file_name(&self) -> String {
        let name = match &self.subject {
            Subject::Match(game) => format!("{} on {} {}", format::result(game.result), game.map, game.id),
            Subject::Recap(recap) => {
                let what = if recap.span == Span::Week { "Week" } else { "Session" };
                format!("{what} {}", format::date(self.now, 0))
            }
            Subject::Player(face) => format!("Card {}", face.name),
        };
        // Names come from the server; keep to what any file system takes.
        name.chars().filter(|c| c.is_ascii_alphanumeric() || *c == ' ' || *c == '-').take(80).collect()
    }
}

struct Words {
    heading: String,
    big: String,
    color: Color32,
    line: String,
    figures: [(String, &'static str); 3],
}

fn tally(recap: &Recap) -> String {
    format!("{} won, {} lost", recap.count(MatchResult::Victory), recap.count(MatchResult::Defeat))
}

fn words(card: &Card) -> Option<Words> {
    Some(match &card.subject {
        Subject::Match(game) => {
            let (change, _) = rr(game);
            let last = if game.competitive() && game.rr_change.is_some() {
                (change.trim_end_matches(" RR").to_owned(), "RR")
            } else {
                (format::percent(game.headshot_percent), "Headshots")
            };
            Words {
                heading: format::result(game.result).into(),
                big: format::score(game),
                color: if game.result == MatchResult::Other { TEXT } else { result_color(game.result) },
                line: format!("{} on {}, {}", game.agent, game.map, format::date(game.played_at, card.now)),
                figures: [
                    (format!("{}/{}/{}", game.kills, game.deaths, game.assists), "K/D/A"),
                    (format::int(game.acs), "Combat score"),
                    last,
                ],
            }
        }
        Subject::Recap(recap) => {
            let (big, color) = match recap.rr {
                Some(rr) => {
                    let change = format::signed(f64::from(rr), 0, " RR").unwrap_or_else(|| "0 RR".into());
                    (change, if rr < 0 { LOSS } else { WIN })
                }
                None => (tally(recap), TEXT),
            };
            let line = recap.best.as_ref().map_or_else(
                || format!("Last played {} on {}", recap.agent, recap.map),
                |best| format!("Best agent {}, {} of {} won", best.name, best.won, best.games),
            );
            Words {
                heading: if recap.span == Span::Week { "My week" } else { "My session" }.into(),
                big,
                color,
                line,
                figures: [
                    (tally(recap).replace(" won, ", "\u{2013}").replace(" lost", ""), "Won and lost"),
                    (format::ratio(recap.kd), "K/D"),
                    (format::int(recap.acs), "Combat score"),
                ],
            }
        }
        Subject::Player(_) => return None,
    })
}

/// The stuff a player's card is made of, behind everything on it.
fn stock(ui: &Ui, all: Rect, finish: Finish) {
    ui.painter().rect_filled(all, 0, BG);
    art::wash_down(ui, all, finish.color.gamma_multiply(0.5), finish.color.gamma_multiply(0.08));
}

fn edge(ui: &Ui, all: Rect, finish: Finish) {
    let line = egui::Stroke::new(5.0, finish.color.gamma_multiply(0.75));
    ui.painter().rect_stroke(all, CornerRadius::same(30), line, egui::StrokeKind::Inside);
}

fn front(ui: &mut Ui, logo: &TextureHandle, card: &Card, face: &Face) {
    let all = ui.max_rect();
    let finish = Finish::of(&face.rank);
    let agent = &face.agents[0].name;
    stock(ui, all, finish);
    let mut wall = ui.new_child(egui::UiBuilder::new().max_rect(all));
    wall.multiply_opacity(0.3);
    if let Some(map) = face.maps.first() {
        art::map_splash(&wall, all, &map.name, CornerRadius::ZERO);
    }
    let light = art::agent_light(ui, agent);
    stage::glow(ui, pos2(all.center().x + 30.0, all.top() + 230.0), vec2(330.0, 340.0), light, 0.6);
    let word = agent.to_uppercase();
    let behind = pos2(all.center().x, all.top() + 74.0);
    paint_fitted(ui, behind, Align2::CENTER_TOP, &word, 210.0, all.width() - 64.0, Color32::from_white_alpha(46));
    art::agent_figure(ui, all, agent, all.center().x + 14.0, all.top() + 62.0, 800.0, 1.0);
    let lower = all.with_min_y(all.top() + 330.0);
    art::wash_down(ui, lower.with_max_y(all.top() + 540.0), Color32::TRANSPARENT, BG.gamma_multiply(0.93));
    ui.painter().rect_filled(all.with_min_y(all.top() + 540.0), 0, BG.gamma_multiply(0.93));

    let (left, right) = (all.left() + PAD, all.right() - PAD);
    egui::Image::new(logo).paint_at(ui, Rect::from_min_size(all.min + vec2(PAD, PAD), vec2(48.0, 32.0)));
    let emblem = Rect::from_min_size(pos2(right - 84.0, all.top() + 26.0), Vec2::splat(92.0));
    art::rank_emblem(ui, emblem, &face.rank);
    let at = |y: f32| pos2(left, all.top() + y);
    let standing = match rank::label(&face.rank) {
        label if label == "Unranked" => label,
        label => format!("{label}, {} RR", face.rank.rr),
    };
    let line = ui.painter().text(at(558.0), Align2::LEFT_BOTTOM, standing, theme::semibold(21.0), finish.color);
    if let Some(title) = &card.title {
        let beside = pos2(right, line.bottom());
        ui.painter().text(beside, Align2::RIGHT_BOTTOM, title, theme::medium(17.0), card.accent);
    }
    paint_fitted(ui, at(536.0), Align2::LEFT_BOTTOM, &face.name, 72.0, right - left, TEXT);
    let column = (right - left) / 4.0;
    for (index, (value, label)) in face.figures.iter().enumerate() {
        let corner = at(580.0) + vec2(column * index as f32, 0.0);
        let value = paint_display(ui, corner, Align2::LEFT_TOP, value, 28.0, TEXT);
        ui.painter().text(value.left_bottom() + vec2(0.0, 3.0), Align2::LEFT_TOP, *label, theme::body(14.0), SOFT);
    }
    edge(ui, all, finish);
}

fn reverse(ui: &Ui, logo: &TextureHandle, face: &Face) {
    let all = ui.max_rect();
    let finish = Finish::of(&face.rank);
    stock(ui, all, finish);
    stage::glow(ui, pos2(all.center().x, all.top() + 150.0), vec2(300.0, 260.0), finish.color, 0.5);
    let emblem = Rect::from_center_size(pos2(all.center().x, all.top() + 136.0), Vec2::splat(176.0));
    art::rank_emblem(ui, emblem, &face.rank);
    let middle = |y: f32| pos2(all.center().x, all.top() + y);
    let label = rank::label(&face.rank);
    paint_fitted(ui, middle(232.0), Align2::CENTER_TOP, &label, 44.0, all.width() - PAD * 2.0, TEXT);
    let peak = format!("Peak {}, account level {}", rank::label(&face.peak), face.level);
    ui.painter().text(middle(284.0), Align2::CENTER_TOP, peak, theme::medium(17.0), SOFT);

    let (left, right) = (all.left() + PAD, all.right() - PAD);
    for (part, (heading, rows)) in
        [("Most played agents", &face.agents), ("Most played maps", &face.maps)].iter().enumerate()
    {
        let left = if part == 0 { left } else { all.center().x + 12.0 };
        let right = if part == 0 { all.center().x - 12.0 } else { right };
        let top = all.top() + 344.0;
        ui.painter().text(pos2(left, top), Align2::LEFT_TOP, *heading, theme::medium(16.0), SOFT);
        for (index, row) in rows.iter().enumerate() {
            let y = top + 34.0 + 68.0 * index as f32;
            let picture = Rect::from_min_size(pos2(left, y), Vec2::splat(52.0));
            if part == 0 {
                art::agent_icon(ui, picture, &row.name);
            } else {
                art::map_splash(ui, picture, &row.name, theme::CARD);
            }
            let x = picture.right() + 12.0;
            let name = pos2(x, y + 2.0);
            paint_fitted(ui, name, Align2::LEFT_TOP, &row.name, 23.0, right - x, TEXT);
            let words = format!("{} ranked, {} won", row.games, format::percent(row.win_rate));
            ui.painter().text(pos2(x, y + 29.0), Align2::LEFT_TOP, words, theme::body(14.0), SOFT);
        }
    }
    let foot = pos2(right, all.bottom() - 34.0);
    ui.painter().text(foot, Align2::RIGHT_CENTER, "aventasgaming.com", theme::medium(15.0), SOFT);
    egui::Image::new(logo).paint_at(ui, Rect::from_min_size(pos2(left, foot.y - 14.0), vec2(42.0, 28.0)));
    edge(ui, all, finish);
}

/// Fills the whole of `ui` with `card`.
pub fn draw(ui: &mut Ui, logo: &TextureHandle, card: &Card) {
    let all = ui.max_rect();
    let (map, agent) = match &card.subject {
        Subject::Player(face) if face.back => return reverse(ui, logo, face),
        Subject::Player(face) => return front(ui, logo, card, face),
        Subject::Match(game) => (&game.map, &game.agent),
        Subject::Recap(recap) => (&recap.map, recap.best.as_ref().map_or(&recap.agent, |b| &b.name)),
    };
    art::map_splash(ui, all, map, CornerRadius::ZERO);
    ui.painter().rect_filled(all, 0, BG.gamma_multiply(0.45));
    let light = art::agent_light(ui, agent);
    stage::glow(ui, all.center() + vec2(40.0, -70.0), vec2(380.0, 380.0), light, 0.5);
    let figure = Rect::from_min_max(pos2(all.left() + 120.0, all.top() + 56.0), pos2(all.right() + 60.0, all.bottom()));
    art::agent_portrait(ui, figure, agent, 1.35, CornerRadius::ZERO);
    art::wash_down(ui, all.with_max_y(all.top() + 130.0), BG.gamma_multiply(0.8), Color32::TRANSPARENT);
    let lower = all.top() + 260.0;
    art::wash_down(
        ui,
        Rect::from_min_max(pos2(all.left(), lower), pos2(all.right(), lower + 200.0)),
        Color32::TRANSPARENT,
        BG.gamma_multiply(0.92),
    );
    ui.painter().rect_filled(all.with_min_y(lower + 200.0), 0, BG.gamma_multiply(0.92));

    let painter = ui.painter();
    let (left, right) = (all.left() + PAD, all.right() - PAD);
    let mark = Rect::from_min_size(pos2(left, all.top() + PAD), vec2(48.0, 32.0));
    egui::Image::new(logo).paint_at(ui, mark);
    let name =
        painter.text(pos2(right, mark.center().y), Align2::RIGHT_CENTER, &card.player, theme::semibold(20.0), TEXT);
    if let Some(title) = &card.title {
        let below = pos2(right, name.bottom() + 2.0);
        painter.text(below, Align2::RIGHT_TOP, title, theme::medium(15.0), card.accent);
    }

    let Some(words) = words(card) else { return };
    let at = |y: f32| Pos2::new(left, all.top() + y);
    paint_display(ui, at(376.0), Align2::LEFT_TOP, &words.heading, 30.0, TEXT);
    // Long tallies shrink rather than run off the edge.
    let size = if words.big.chars().count() > 9 { 64.0 } else { 96.0 };
    paint_display(ui, at(512.0), Align2::LEFT_BOTTOM, &words.big, size, words.color);
    painter.text(at(516.0), Align2::LEFT_TOP, &words.line, theme::medium(18.0), TEXT);
    let column = (right - left) / 3.0;
    for (index, (value, label)) in words.figures.iter().enumerate() {
        let corner = at(558.0) + vec2(column * index as f32, 0.0);
        let value = paint_display(ui, corner, Align2::LEFT_TOP, value, 28.0, TEXT);
        painter.text(pos2(corner.x, value.bottom()), Align2::LEFT_TOP, label, theme::body(14.0), SOFT);
    }
    let foot = pos2(right, all.bottom() - 18.0);
    painter.text(foot, Align2::RIGHT_BOTTOM, "aventasgaming.com", theme::medium(14.0), SOFT);
    painter.rect_filled(all.with_min_y(all.bottom() - 6.0), 0, card.accent);
}

/// Draws cards with the window's graphics card but out of sight.
pub struct Studio {
    state: RenderState,
    ctx: egui::Context,
    renderer: Mutex<Renderer>,
    art: Option<Art>,
    logo: TextureHandle,
}

impl Studio {
    pub fn new(state: &RenderState, art: Option<PathBuf>) -> Self {
        let ctx = egui::Context::default();
        theme::install(&ctx);
        // The window gets this from eframe: player names use every script.
        ctx.add_font_provider(Arc::new(SystemFontProvider::new()));
        ctx.all_styles_mut(|style| style.animation_time = 0.0);
        let renderer = Renderer::new(&state.device, FORMAT, RendererOptions::default());
        Self {
            logo: theme::logo(&ctx),
            art: art.map(|dir| Art::install(&ctx, dir)),
            renderer: Mutex::new(renderer),
            state: state.clone(),
            ctx,
        }
    }

    /// Takes as long as game art takes to arrive, so call it off the UI thread.
    pub fn picture(&self, card: &Card) -> Option<ColorImage> {
        self.paint(SIZE, DENSITY, true, |ui| draw(ui, &self.logo, card))
    }

    /// One picture of a video. Later ones need little art that is new.
    pub fn frame(&self, reel: &Reel, frame: u32) -> Option<ColorImage> {
        self.paint(FILM_SIZE, FILM_DENSITY, frame == 0, |ui| reel.draw(ui, &self.logo, frame))
    }

    /// Films the whole of `reel` into `dir`. `tell` hears how much is done and
    /// says whether to go on. A video that isn't finished leaves no file.
    #[cfg(windows)]
    pub fn film(&self, reel: &Reel, dir: &Path, tell: impl Fn(f32) -> bool) -> Result<PathBuf, VideoError> {
        fs::create_dir_all(dir).map_err(|_| VideoError::NotSaved)?;
        let path = free(dir, &reel.title(), "mp4").map_err(|_| VideoError::NotSaved)?;
        let [width, height] = [FILM_SIZE.x, FILM_SIZE.y].map(|side| (side * FILM_DENSITY) as u32);
        let made = (|| {
            let mut video = crate::video::Mp4::create(&path, width, height, FILM_RATE)?;
            let frames = reel.frames();
            for frame in 0..frames {
                if frame % 10 == 0 && !tell(frame as f32 / frames as f32) {
                    return Err(VideoError::Stopped);
                }
                video.add(self.frame(reel, frame).ok_or(VideoError::NotSaved)?.as_raw())?;
            }
            video.finish()
        })();
        if made.is_err() {
            let _ = fs::remove_file(&path);
        }
        made.map(|()| path)
    }

    /// Only Windows has the encoder.
    #[cfg(not(windows))]
    pub fn film(&self, _: &Reel, _: &Path, _: impl Fn(f32) -> bool) -> Result<PathBuf, VideoError> {
        Err(VideoError::NoEncoder)
    }

    fn paint(&self, size: Vec2, density: f32, thorough: bool, mut draw: impl FnMut(&mut Ui)) -> Option<ColorImage> {
        let renderer = &mut *self.renderer.lock().unwrap_or_else(PoisonError::into_inner);
        let input = || {
            let mut input = RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)), ..Default::default() };
            input.viewports.entry(ViewportId::ROOT).or_default().native_pixels_per_point = Some(density);
            input
        };
        let mut pass = || {
            let mut output = self.ctx.run_ui(input(), &mut draw);
            self.keep_textures(renderer, &mut output.textures_delta);
            output
        };
        let started = Instant::now();
        // Art is found in steps, so one quiet moment isn't the end of it.
        let mut calm = if thorough { 0 } else { 2 };
        while calm < 3 && started.elapsed() < PATIENCE {
            pass();
            if self.art.as_ref().is_none_or(Art::settled) {
                calm += 1;
            } else {
                calm = 0;
                std::thread::sleep(Duration::from_millis(30));
            }
        }
        let output = pass();
        self.render(renderer, output.shapes, size * density, density)
    }

    fn keep_textures(&self, renderer: &mut Renderer, delta: &mut TexturesDelta) {
        for (id, images) in delta.set.drain() {
            for image in images {
                renderer.update_texture(&self.state.device, &self.state.queue, id, &image);
            }
        }
        for id in delta.free.drain() {
            renderer.free_texture(&id);
        }
    }

    fn render(
        &self,
        renderer: &mut Renderer,
        shapes: Vec<egui::epaint::ClippedShape>,
        pixels: Vec2,
        density: f32,
    ) -> Option<ColorImage> {
        let (device, queue) = (&self.state.device, &self.state.queue);
        let (width, height) = (pixels.x as u32, pixels.y as u32);
        let size = wgpu::Extent3d { width, height, depth_or_array_layers: 1 };
        let screen = ScreenDescriptor { size_in_pixels: [width, height], pixels_per_point: density };
        let shapes = self.ctx.tessellate(shapes, density);
        let mut encoder = device.create_command_encoder(&Default::default());
        let mut commands = renderer.update_buffers(device, queue, &mut encoder, &shapes, &screen);
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("share card"),
            size,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: FORMAT,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let view = texture.create_view(&Default::default());
        {
            let pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                    depth_slice: None,
                })],
                ..Default::default()
            });
            renderer.render(&mut pass.forget_lifetime(), &shapes, &screen);
        }

        // Rows of a buffer must start on a fixed step.
        let row = width * 4;
        let step = row.next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
        let buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("share card"),
            size: u64::from(step) * u64::from(height),
            usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let layout = wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(step), rows_per_image: None };
        encoder.copy_texture_to_buffer(
            texture.as_image_copy(),
            wgpu::TexelCopyBufferInfo { buffer: &buffer, layout },
            size,
        );
        commands.push(encoder.finish());
        let submission = queue.submit(commands);
        let (sender, mapped) = mpsc::channel();
        buffer.slice(..).map_async(wgpu::MapMode::Read, move |result| drop(sender.send(result)));
        let wait = wgpu::PollType::Wait { submission_index: Some(submission), timeout: Some(PATIENCE) };
        device.poll(wait).ok()?;
        mapped.recv_timeout(PATIENCE).ok()?.ok()?;
        let data = buffer.slice(..).get_mapped_range().ok()?;
        let rows: Vec<u8> = data.chunks_exact(step as usize).flat_map(|r| &r[..row as usize]).copied().collect();
        Some(ColorImage::from_rgba_premultiplied([width as usize, height as usize], &rows))
    }
}

const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

/// A path in `dir` that isn't taken yet.
fn free(dir: &Path, name: &str, ending: &str) -> io::Result<PathBuf> {
    (1..1000)
        .map(|n| dir.join(if n == 1 { format!("{name}.{ending}") } else { format!("{name} ({n}).{ending}") }))
        .find(|path| !path.exists())
        .ok_or(io::ErrorKind::AlreadyExists.into())
}

/// Writes `picture` into `dir` under a name that isn't taken yet.
pub fn save(picture: &ColorImage, card: &Card, dir: &Path) -> io::Result<PathBuf> {
    fs::create_dir_all(dir)?;
    let path = free(dir, &card.file_name(), "png")?;
    let [width, height] = picture.resolution().map(|side| side as u32);
    image::save_buffer(&path, picture.as_raw(), width, height, image::ColorType::Rgba8).map_err(io::Error::other)?;
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saving_never_replaces_a_picture() {
        let card = Card {
            player: "Nova".into(),
            title: None,
            accent: TEXT,
            subject: Subject::Recap(Box::new(Recap::example())),
            now: 1_800_000_000_000,
        };
        let dir = std::env::temp_dir().join(format!("aventas-share-{}", std::process::id()));
        let picture = ColorImage::filled([4, 5], BG);
        let first = save(&picture, &card, &dir).unwrap();
        let second = save(&picture, &card, &dir).unwrap();
        assert_ne!(first, second);
        assert_eq!(image::open(&second).unwrap().to_rgba8().dimensions(), (4, 5));
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn file_names_hold_nothing_a_server_could_misuse() {
        let sample = aventas_core::api::Api::new(aventas_core::demo::Demo::default());
        let mut found = sample.matches(0, 1).unwrap().matches.remove(0);
        found.id = r"..\..\evil:/".into();
        let subject = Subject::Match(Box::new(found));
        let card = Card { player: String::new(), title: None, accent: TEXT, subject, now: 0 };
        assert_eq!(card.file_name(), "Win on Bind evil");
    }
}
