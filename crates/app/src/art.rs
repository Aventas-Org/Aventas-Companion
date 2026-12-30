//! Game art as textures. Pages ask by name on every frame; the first ask
//! starts a background load and returns nothing until it is ready, so every
//! caller also draws something sensible without art.

use std::collections::HashMap;
use std::io::Cursor;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use aventas_core::art::{self as art_index, Index, Store};
use aventas_core::model::RankRef;
use aventas_core::plan::{self, Floor, MapPlan, Spot};
use aventas_core::rank;
use eframe::egui::{
    self, Align2, Color32, ColorImage, CornerRadius, Id, Image, Mesh, Pos2, Rect, Shape, TextureHandle, TextureOptions,
    Ui, lerp, pos2, vec2,
};
use image::imageops::{self, FilterType};
use image::{ImageFormat, ImageReader, Limits, RgbaImage};

use crate::theme::{self, BG, MUTED, PANEL};

const WORKERS: usize = 4;
const RETRY: Duration = Duration::from_secs(60);
/// The largest texture every graphics card takes.
const MAX_SIDE: u32 = 2048;
const FADE: f32 = 0.18;

/// What to do with a downloaded picture before keeping it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Fit {
    Whole,
    /// Maps lose some colour, so they sit behind words and results.
    Scene,
    /// Portraits float in a large transparent square; cut it away.
    Trimmed,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct Wanted {
    url: String,
    fit: Fit,
    /// Height in physical pixels, so pictures are never minified on screen.
    height: u32,
}

enum Slot<T> {
    Loading,
    Ready(T, Instant),
    Failed(Instant),
}

enum Job {
    Index,
    Picture(Wanted),
    Plan(MapPlan),
}

/// A map from above, ready to draw on.
pub struct Plan {
    picture: TextureHandle,
    pub map: MapPlan,
    pub floor: Floor,
    /// Each bomb site's letter and middle.
    pub sites: Vec<(String, Spot)>,
}

impl Plan {
    pub fn paint(&self, ui: &Ui, rect: Rect) {
        Image::new(&self.picture).paint_at(ui, rect);
    }
}

pub enum Found<T> {
    Yes(T),
    Soon,
    No,
}

struct Shared {
    store: Store,
    ctx: egui::Context,
    index: Mutex<Option<Slot<Arc<Index>>>>,
    pictures: Mutex<HashMap<Wanted, Slot<TextureHandle>>>,
    plans: Mutex<HashMap<String, Slot<Arc<Plan>>>>,
    jobs: Mutex<Receiver<Job>>,
    unfinished: AtomicUsize,
}

#[derive(Clone)]
pub struct Art {
    shared: Arc<Shared>,
    queue: Sender<Job>,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    // A worker that panicked mid-write leaves nothing half-done that matters.
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Shrinks with premultiplied alpha, which keeps dark fringes off the edges.
fn prepare(bytes: Vec<u8>, wanted: &Wanted) -> Option<Vec<u8>> {
    let mut reader = ImageReader::with_format(Cursor::new(bytes), ImageFormat::Png);
    let mut limits = Limits::default();
    limits.max_image_width = Some(4096);
    limits.max_image_height = Some(4096);
    reader.limits(limits);
    let mut picture = reader.decode().ok()?.to_rgba8();
    for pixel in picture.pixels_mut() {
        let alpha = u16::from(pixel[3]);
        for channel in &mut pixel.0[..3] {
            *channel = (u16::from(*channel) * alpha / 255) as u8;
        }
    }
    if wanted.fit == Fit::Trimmed {
        picture = trim(&picture)?;
    }
    if wanted.fit == Fit::Scene {
        for pixel in picture.pixels_mut() {
            let [r, g, b, _] = pixel.0.map(f32::from);
            let grey = 0.299 * r + 0.587 * g + 0.114 * b;
            for channel in &mut pixel.0[..3] {
                *channel = (grey + (f32::from(*channel) - grey) * 0.75) as u8;
            }
        }
    }
    // Wide pictures on dense screens would pass what a graphics card accepts.
    let height = wanted.height.min(picture.height() * MAX_SIDE / picture.width().max(1)).clamp(1, MAX_SIDE);
    if picture.height() > height {
        let width = (picture.width() * height / picture.height()).max(1);
        picture = imageops::resize(&picture, width, height, FilterType::CatmullRom);
    }
    let mut png = Vec::new();
    picture.write_to(&mut Cursor::new(&mut png), ImageFormat::Png).ok()?;
    Some(png)
}

/// Riot's plan is mid grey. Bring it to the app's black, warm the bomb sites
/// and give the floor an edge, so the map stands off the page.
fn relight(picture: &mut RgbaImage) {
    const EDGE: u32 = 10;
    for pixel in picture.pixels_mut() {
        let [r, g, b, a] = pixel.0;
        let grey = f32::from(r);
        let ink = if g > r.saturating_add(40) {
            [38.0, 74.0, 66.0]
        } else if r.saturating_sub(b) > 20 {
            [grey * 0.52, grey * 0.47, grey * 0.33]
        } else if grey > 225.0 {
            [142.0, 142.0, 137.0]
        } else {
            [((grey - 118.0) * 0.5 + 45.0).max(24.0); 3]
        };
        let alpha = f32::from(a) / 255.0;
        pixel.0 = [(ink[0] * alpha) as u8, (ink[1] * alpha) as u8, (ink[2] * alpha) as u8, a];
    }
    for x in 0..picture.width() {
        // Up from the bottom, so an edge is never taken for floor.
        for y in (1..picture.height()).rev() {
            if picture.get_pixel(x, y)[3] > 0 {
                continue;
            }
            let floor = (1..=EDGE.min(y)).find(|up| picture.get_pixel(x, y - up)[3] > 200);
            if let Some(up) = floor {
                let shade = 34 - 2 * up as u8;
                picture.put_pixel(x, y, image::Rgba([shade, shade, shade, 255]));
            }
        }
    }
}

fn trim(picture: &RgbaImage) -> Option<RgbaImage> {
    let solid = picture.enumerate_pixels().filter(|(_, _, p)| p[3] > 12);
    let (left, top, right, bottom) =
        solid.fold((u32::MAX, u32::MAX, 0, 0), |(l, t, r, b), (x, y, _)| (l.min(x), t.min(y), r.max(x), b.max(y)));
    (left <= right && top <= bottom)
        .then(|| imageops::crop_imm(picture, left, top, right - left + 1, bottom - top + 1).to_image())
}

impl Shared {
    fn load(&self, wanted: &Wanted) -> Option<TextureHandle> {
        let variant = format!("{:?}-{}", wanted.fit, wanted.height);
        let bytes = self.store.picture(&wanted.url, &variant, |bytes| prepare(bytes, wanted))?;
        let picture = image::load_from_memory_with_format(&bytes, ImageFormat::Png).ok()?.to_rgba8();
        let size = [picture.width() as usize, picture.height() as usize];
        let pixels = ColorImage::from_rgba_premultiplied(size, &picture);
        Some(self.ctx.load_texture(&wanted.url, pixels, TextureOptions::LINEAR))
    }

    fn load_plan(&self, map: MapPlan) -> Option<Plan> {
        let bytes = self.store.picture(&map.picture, "original", Some)?;
        let mut reader = ImageReader::with_format(Cursor::new(bytes), ImageFormat::Png);
        let mut limits = Limits::default();
        limits.max_image_width = Some(MAX_SIDE);
        limits.max_image_height = Some(MAX_SIDE);
        reader.limits(limits);
        let mut picture = reader.decode().ok()?.to_rgba8();
        let width = picture.width() as usize;
        let floor = Floor::read(&picture, width);
        let sites = plan::sites(&picture, width, &map);
        relight(&mut picture);
        let pixels = ColorImage::from_rgba_premultiplied([width, picture.height() as usize], &picture);
        let options = TextureOptions { mipmap_mode: Some(egui::TextureFilter::Linear), ..TextureOptions::LINEAR };
        let picture = self.ctx.load_texture(&map.picture, pixels, options);
        Some(Plan { picture, map, floor, sites })
    }

    fn work(&self) {
        loop {
            let Ok(job) = lock(&self.jobs).recv() else { return };
            let now = Instant::now;
            match job {
                Job::Index => {
                    let index = self.store.index();
                    *lock(&self.index) =
                        Some(index.map_or_else(|| Slot::Failed(now()), |i| Slot::Ready(Arc::new(i), now())));
                }
                Job::Plan(map) => {
                    let url = map.picture.clone();
                    let plan = self.load_plan(map).map(Arc::new);
                    let slot = plan.map_or_else(|| Slot::Failed(now()), |p| Slot::Ready(p, now()));
                    lock(&self.plans).insert(url, slot);
                }
                Job::Picture(wanted) => {
                    let texture = self.load(&wanted);
                    let slot = texture.map_or_else(|| Slot::Failed(now()), |t| Slot::Ready(t, now()));
                    lock(&self.pictures).insert(wanted, slot);
                }
            }
            self.unfinished.fetch_sub(1, Ordering::AcqRel);
            self.ctx.request_repaint();
        }
    }
}

impl Art {
    /// Starts loading art into `ctx`, keeping downloads in `dir`.
    pub fn install(ctx: &egui::Context, dir: PathBuf) -> Self {
        let (queue, jobs) = channel();
        let shared = Arc::new(Shared {
            store: Store::new(dir),
            ctx: ctx.clone(),
            index: Mutex::default(),
            pictures: Mutex::default(),
            plans: Mutex::default(),
            jobs: Mutex::new(jobs),
            unfinished: AtomicUsize::new(0),
        });
        for _ in 0..WORKERS {
            let shared = shared.clone();
            std::thread::spawn(move || shared.work());
        }
        let art = Self { shared, queue };
        ctx.data_mut(|data| data.insert_temp(Id::NULL, art.clone()));
        art
    }

    /// Nothing is loading. Screenshots wait for this.
    pub fn settled(&self) -> bool {
        self.shared.unfinished.load(Ordering::Acquire) == 0
    }

    fn enqueue(&self, job: Job) {
        self.shared.unfinished.fetch_add(1, Ordering::AcqRel);
        let _ = self.queue.send(job);
    }

    fn index(&self) -> Option<Arc<Index>> {
        let mut slot = lock(&self.shared.index);
        match &*slot {
            Some(Slot::Ready(index, _)) => return Some(index.clone()),
            Some(Slot::Loading) => return None,
            Some(Slot::Failed(at)) if at.elapsed() < RETRY => return None,
            _ => {}
        }
        *slot = Some(Slot::Loading);
        drop(slot);
        self.enqueue(Job::Index);
        None
    }

    fn plan(&self, map: &MapPlan) -> Found<Arc<Plan>> {
        let mut plans = lock(&self.shared.plans);
        match plans.get(&map.picture) {
            Some(Slot::Ready(plan, _)) => return Found::Yes(plan.clone()),
            Some(Slot::Loading) => return Found::Soon,
            Some(Slot::Failed(at)) if at.elapsed() < RETRY => return Found::No,
            _ => {}
        }
        plans.insert(map.picture.clone(), Slot::Loading);
        drop(plans);
        self.enqueue(Job::Plan(map.clone()));
        Found::Soon
    }

    fn picture(&self, wanted: Wanted) -> Option<Picture> {
        let mut pictures = lock(&self.shared.pictures);
        match pictures.get(&wanted) {
            Some(Slot::Ready(texture, at)) => {
                let still = self.shared.ctx.global_style().animation_time == 0.0;
                let shown = if still { 1.0 } else { (at.elapsed().as_secs_f32() / FADE).min(1.0) };
                if shown < 1.0 {
                    self.shared.ctx.request_repaint();
                }
                return Some(Picture { texture: texture.clone(), shown });
            }
            Some(Slot::Loading) => return None,
            Some(Slot::Failed(at)) if at.elapsed() < RETRY => return None,
            _ => {}
        }
        pictures.insert(wanted.clone(), Slot::Loading);
        drop(pictures);
        self.enqueue(Job::Picture(wanted));
        None
    }
}

/// A loaded picture and how far it has faded in.
pub struct Picture {
    texture: TextureHandle,
    shown: f32,
}

impl Picture {
    pub fn aspect(&self) -> f32 {
        self.texture.aspect_ratio()
    }

    fn paint(&self, ui: &Ui, rect: Rect, uv: Rect, corners: CornerRadius, opacity: f32) {
        Image::new(&self.texture)
            .uv(uv)
            .corner_radius(corners)
            .tint(Color32::WHITE.gamma_multiply(self.shown * opacity))
            .paint_at(ui, rect);
    }

    /// Fills `rect`, cropping whatever doesn't fit. `focus` picks the part to
    /// keep: 0 is the top or left, 1 the bottom or right.
    pub fn cover(&self, ui: &Ui, rect: Rect, focus: f32, corners: CornerRadius, opacity: f32) {
        let ratio = rect.aspect_ratio() / self.aspect();
        let size = if ratio > 1.0 { vec2(1.0, 1.0 / ratio) } else { vec2(ratio, 1.0) };
        let min = pos2((1.0 - size.x) * focus, (1.0 - size.y) * focus);
        self.paint(ui, rect, Rect::from_min_size(min, size), corners, opacity);
    }
}

fn find(ui: &Ui, fit: Fit, height: f32, url: impl FnOnce(&Index) -> Option<String>) -> Option<Picture> {
    let art = ui.ctx().data(|data| data.get_temp::<Art>(Id::NULL))?;
    let url = url(&*art.index()?)?;
    let height = (height * ui.ctx().pixels_per_point()).ceil() as u32;
    art.picture(Wanted { url, fit, height })
}

fn agent(ui: &Ui, name: &str) -> Option<aventas_core::art::AgentArt> {
    let art = ui.ctx().data(|data| data.get_temp::<Art>(Id::NULL))?;
    art.index()?.agent(name).cloned()
}

/// "Duelist" and so on, once known.
pub fn role(ui: &Ui, name: &str) -> Option<String> {
    agent(ui, name).map(|a| a.role).filter(|r| !r.is_empty())
}

/// The agent's signature colour, held close to the app's own black.
pub fn agent_tint(ui: &Ui, name: &str) -> Color32 {
    agent(ui, name).map_or(PANEL, |a| {
        let [r, g, b] = a.colors[0];
        PANEL.lerp_to_gamma(Color32::from_rgb(r, g, b), 0.6)
    })
}

/// The same colour as light: as bright as it gets without losing its hue.
pub fn agent_light(ui: &Ui, name: &str) -> Color32 {
    agent(ui, name).map_or(MUTED, |a| {
        // Some agents' first colour is close to black.
        let [r, g, b] = a.colors.into_iter().max_by_key(|c| c.iter().max().copied()).unwrap_or_default();
        let top = f32::from(r.max(g).max(b)).max(1.0);
        let lift = |channel: u8| (f32::from(channel) / top * 214.0 + 36.0) as u8;
        Color32::from_rgb(lift(r), lift(g), lift(b))
    })
}

/// Round head shot, or the agent's initial until it loads.
pub fn agent_icon(ui: &Ui, rect: Rect, name: &str) {
    agent_face(ui, rect, name, CornerRadius::same((rect.height() / 2.0) as u8), 1.0);
}

/// The same with corners of its own, and faded for someone who isn't there.
pub fn agent_face(ui: &Ui, rect: Rect, name: &str, corners: CornerRadius, opacity: f32) {
    ui.painter().rect_filled(rect, corners, if name.is_empty() { PANEL } else { agent_tint(ui, name) });
    if let Some(picture) = find(ui, Fit::Whole, rect.height(), |i| Some(i.agent(name)?.icon.clone())) {
        picture.cover(ui, rect, 0.0, corners, opacity);
    } else if let Some(initial) = name.chars().next() {
        ui.painter().text(rect.center(), Align2::CENTER_CENTER, initial, theme::semibold(rect.height() * 0.45), MUTED);
    }
}

/// The whole agent, `height` tall with its middle at `middle`, cut off by
/// `frame`. Says whether it could be drawn yet.
pub fn agent_figure(ui: &Ui, frame: Rect, name: &str, middle: f32, top: f32, height: f32, opacity: f32) -> bool {
    let stored = if height > 520.0 { 1000.0 } else { 480.0 };
    let Some(picture) = find(ui, Fit::Trimmed, stored, |i| Some(i.agent(name)?.portrait.clone())) else { return false };
    let size = vec2(height * picture.aspect(), height);
    let full = Rect::from_min_size(pos2(middle - size.x / 2.0, top), size);
    let seen = full.intersect(frame);
    if seen.is_positive() {
        let uv = |p: Pos2| pos2((p.x - full.left()) / size.x, (p.y - full.top()) / size.y);
        picture.paint(ui, seen, Rect::from_min_max(uv(seen.min), uv(seen.max)), CornerRadius::ZERO, opacity);
    }
    true
}

/// The agent from the head down, `width` wide, filling `rect` from the top.
/// Anything below the bottom edge is cut off.
pub fn agent_portrait(ui: &Ui, rect: Rect, name: &str, scale: f32, corners: CornerRadius) {
    // One stored size serves every use of portraits.
    let Some(picture) = find(ui, Fit::Trimmed, 720.0, |i| Some(i.agent(name)?.portrait.clone())) else { return };
    let height = rect.height() * scale;
    let width = height * picture.aspect();
    let left = rect.center().x - width / 2.0;
    let full = Rect::from_min_size(pos2(left, rect.top()), vec2(width, height));
    let seen = full.intersect(rect);
    let uv = |p: Pos2| pos2((p.x - full.left()) / width, (p.y - full.top()) / height);
    picture.paint(ui, seen, Rect::from_min_max(uv(seen.min), uv(seen.max)), corners, 1.0);
}

/// A map seen from above.
pub fn map_plan(ui: &Ui, name: &str) -> Found<Arc<Plan>> {
    let Some(art) = ui.ctx().data(|data| data.get_temp::<Art>(Id::NULL)) else { return Found::No };
    let Some(index) = art.index() else {
        let failed = matches!(&*lock(&art.shared.index), Some(Slot::Failed(_)));
        return if failed { Found::No } else { Found::Soon };
    };
    index.map(name).and_then(|m| m.plan.as_ref()).map_or(Found::No, |plan| art.plan(plan))
}

/// The weapon, or the agent's ability, as the kill feed draws it. Says whether
/// it could.
pub fn kill_icon(ui: &Ui, rect: Rect, agent: &str, name: &str) -> bool {
    let found = find(ui, Fit::Whole, rect.height(), |i| {
        let ability =
            || Some(i.agent(agent)?.abilities.iter().find(|a| a.name.eq_ignore_ascii_case(name))?.icon.as_str());
        i.weapon(name).map(|w| w.icon.as_str()).or_else(ability).map(str::to_owned)
    });
    if let Some(picture) = &found {
        let size = vec2(rect.width().min(rect.height() * picture.aspect()), rect.height());
        let size = vec2(size.x, size.x / picture.aspect());
        picture.cover(ui, Rect::from_center_size(rect.center(), size), 0.5, CornerRadius::ZERO, 1.0);
    }
    found.is_some()
}

/// A weapon from the side, as wide as `rect` or as high. Says whether it could
/// be drawn yet.
pub fn weapon(ui: &Ui, rect: Rect, name: &str, opacity: f32) -> bool {
    // One stored size serves the stage and the line-up.
    let Some(picture) = find(ui, Fit::Trimmed, 200.0, |i| Some(i.weapon(name)?.picture.clone())) else { return false };
    let width = rect.width().min(rect.height() * picture.aspect());
    let shown = Rect::from_center_size(rect.center(), vec2(width, width / picture.aspect()));
    picture.cover(ui, shown, 0.5, CornerRadius::ZERO, opacity);
    true
}

/// "Rifles" and so on. Abilities have none.
pub fn weapon_class(ui: &Ui, name: &str) -> Option<String> {
    let art = ui.ctx().data(|data| data.get_temp::<Art>(Id::NULL))?;
    art.index()?.weapon(name).map(|w| w.class.clone()).filter(|c| !c.is_empty())
}

/// The names of an agent's abilities, in the order Riot counts their use.
pub fn abilities(ui: &Ui, agent_name: &str) -> Vec<(art_index::Slot, String)> {
    let found = agent(ui, agent_name).map(|a| a.abilities).unwrap_or_default();
    found.into_iter().map(|a| (a.slot, a.name)).collect()
}

pub fn map_strip(ui: &Ui, rect: Rect, name: &str, corners: CornerRadius) -> bool {
    let found = find(ui, Fit::Whole, 100.0, |i| Some(i.map(name)?.strip.clone()));
    if let Some(picture) = &found {
        picture.cover(ui, rect, 0.5, corners, 1.0);
    }
    found.is_some()
}

pub fn map_splash(ui: &Ui, rect: Rect, name: &str, corners: CornerRadius) {
    ui.painter().rect_filled(rect, corners, PANEL);
    if let Some(picture) =
        find(ui, Fit::Scene, if rect.width() < 420.0 && rect.height() < 260.0 { 260.0 } else { 720.0 }, |i| {
            Some(i.map(name)?.splash.clone())
        })
    {
        picture.cover(ui, rect, 0.5, corners, 1.0);
    }
}

/// Draws the emblem and says whether it could.
pub fn rank_emblem(ui: &Ui, rect: Rect, rank: &RankRef) -> bool {
    let found = find(ui, Fit::Whole, rect.height(), |i| i.rank(&rank::label(rank)).map(str::to_owned));
    if let Some(picture) = &found {
        picture.cover(ui, rect, 0.5, CornerRadius::ZERO, 1.0);
    }
    found.is_some()
}

/// A left-to-right wash from `from` to `to`, for text over pictures.
pub fn wash(ui: &Ui, rect: Rect, from: Color32, to: Color32) {
    gradient(ui, rect, from, to, false);
}

/// The same from top to bottom.
pub fn wash_down(ui: &Ui, rect: Rect, from: Color32, to: Color32) {
    gradient(ui, rect, from, to, true);
}

fn gradient(ui: &Ui, rect: Rect, from: Color32, to: Color32, down: bool) {
    // Several slices, eased, so the edge of the wash can't be seen.
    const SLICES: u32 = 12;
    let mut mesh = Mesh::default();
    for step in 0..=SLICES {
        let t = step as f32 / SLICES as f32;
        let color = from.lerp_to_gamma(to, t * t * (3.0 - 2.0 * t));
        let (a, b) = if down {
            let y = lerp(rect.y_range(), t);
            (pos2(rect.left(), y), pos2(rect.right(), y))
        } else {
            let x = lerp(rect.x_range(), t);
            (pos2(x, rect.top()), pos2(x, rect.bottom()))
        };
        mesh.colored_vertex(a, color);
        mesh.colored_vertex(b, color);
        if step > 0 {
            let i = step * 2;
            mesh.add_triangle(i - 2, i - 1, i);
            mesh.add_triangle(i - 1, i, i + 1);
        }
    }
    ui.painter().add(Shape::mesh(mesh));
}

/// Darkens a strip under the words at its left and fades its right into the page.
pub fn blend_strip(ui: &Ui, rect: Rect) {
    let ground = BG;
    let split = lerp(rect.x_range(), 0.55);
    wash(ui, rect.with_max_x(split), ground.gamma_multiply(0.85), ground.gamma_multiply(0.15));
    wash(ui, rect.with_min_x(split), ground.gamma_multiply(0.15), ground);
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::Rgba;

    #[test]
    fn portraits_are_trimmed_and_shrunk() {
        let mut picture = RgbaImage::new(200, 200);
        for (x, y) in (50..100).flat_map(|x| (20..180).map(move |y| (x, y))) {
            picture.put_pixel(x, y, Rgba([255, 0, 0, 128]));
        }
        let mut png = Vec::new();
        picture.write_to(&mut Cursor::new(&mut png), ImageFormat::Png).unwrap();
        let wanted = Wanted { url: String::new(), fit: Fit::Trimmed, height: 80 };
        let small = image::load_from_memory(&prepare(png, &wanted).unwrap()).unwrap().to_rgba8();
        assert_eq!(small.dimensions(), (25, 80));
        // Premultiplied: half-transparent red is half as bright.
        assert_eq!(small.get_pixel(12, 40), &Rgba([128, 0, 0, 128]));
        let mut wide = Vec::new();
        RgbaImage::new(3000, 100).write_to(&mut Cursor::new(&mut wide), ImageFormat::Png).unwrap();
        let wide = prepare(wide, &Wanted { url: String::new(), fit: Fit::Scene, height: 1440 }).unwrap();
        assert_eq!(image::load_from_memory(&wide).unwrap().to_rgba8().dimensions(), (2040, 68));
        assert!(prepare(b"not a picture".to_vec(), &wanted).is_none());
        assert!(trim(&RgbaImage::new(4, 4)).is_none());
    }
}
