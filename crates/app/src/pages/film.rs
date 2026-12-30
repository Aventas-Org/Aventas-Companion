//! A replayed round as a video to post elsewhere: the map with everything that
//! happens on it, and what it comes to beside it.

use aventas_core::model::Match;
use aventas_core::replay::{Happened, moments};
use aventas_core::rounds::{Lobby, Side};
use eframe::egui::{self, Align2, Color32, Rect, Stroke, StrokeKind, TextureHandle, Ui, UiBuilder, Vec2, pos2, vec2};

use super::replay::{self, AFTER, Scene, clock, corners, dead, fallen, name, side_color};
use crate::state::Replay;
use crate::theme::{self, BG, EDGE, LINE, LOSS, MUTED, SOFT, TEXT, WIN};
use crate::widgets::{paint_display, paint_fitted, result_color};
use crate::{art, format, stage};

/// Full HD, drawn half as large again as on screen so it reads on a phone.
pub const SIZE: Vec2 = vec2(1280.0, 720.0);
pub const DENSITY: f32 = 1.5;
pub const RATE: u32 = 30;
/// Round time shown before the first thing happens, in milliseconds.
const LEAD: f32 = 8_000.0;
/// How long the last picture stays, in seconds.
const HOLD: f32 = 1.5;

/// The round being filmed, and how it is looked at.
#[derive(Debug, Clone)]
pub struct Reel {
    pub player: String,
    pub game: Match,
    pub lobby: Lobby,
    pub round: usize,
    pub view: Replay,
}

impl Reel {
    fn span(&self) -> (f32, f32) {
        let all = self.lobby.rounds.get(self.round).map(|round| moments(&self.lobby, round)).unwrap_or_default();
        let at = |m: Option<&aventas_core::replay::Moment>| m.map_or(0.0, |m| m.at as f32);
        ((at(all.first()) - LEAD).max(0.0), at(all.last()) + AFTER)
    }

    /// How many pictures the whole video has.
    pub fn frames(&self) -> u32 {
        let (start, end) = self.span();
        ((end - start) / 1_000.0 / self.view.speed * RATE as f32 + HOLD * RATE as f32) as u32
    }

    fn at(&self, frame: u32) -> f32 {
        let (start, end) = self.span();
        (start + frame as f32 * 1_000.0 * self.view.speed / RATE as f32).min(end)
    }

    /// What the file is called, without its ending.
    pub fn title(&self) -> String {
        let name = format!("Round {} on {} {}", self.round + 1, self.game.map, self.game.id);
        // Names come from the server; keep to what any file system takes.
        name.chars().filter(|c| c.is_ascii_alphanumeric() || *c == ' ' || *c == '-').take(80).collect()
    }

    /// Fills the whole of `ui` with one picture of the video.
    pub fn draw(&self, ui: &mut Ui, logo: &TextureHandle, frame: u32) {
        let all = ui.max_rect();
        ui.painter().rect_filled(all, 0, BG);
        let Some(round) = self.lobby.rounds.get(self.round) else { return };
        let light = art::agent_light(ui, &self.game.agent);
        stage::glow(ui, pos2(all.right() - 130.0, all.top() + 40.0), vec2(620.0, 420.0), light, 0.32);
        let at = self.at(frame);
        // Playing, so kills are shown for a while and not only on their moment.
        let view = Replay { at: Some(at), playing: true, close: false, ..self.view };
        let scene = Scene::new(&self.lobby, &self.game, self.round, &view, moments(&self.lobby, round), at as u32);

        let map = Rect::from_min_size(all.min + Vec2::splat(20.0), Vec2::splat(all.height() - 40.0));
        let mut unused = view;
        replay::plan(&mut ui.new_child(UiBuilder::new().max_rect(map)), &scene, map.width(), &mut unused);

        let side = Rect::from_min_max(pos2(map.right() + 36.0, all.top() + 30.0), all.max - vec2(36.0, 24.0));
        let mark = Rect::from_min_size(side.min, vec2(48.0, 32.0));
        egui::Image::new(logo).paint_at(ui, mark);
        let who = pos2(side.right(), mark.center().y);
        ui.painter().text(who, Align2::RIGHT_CENTER, &self.player, theme::semibold(18.0), TEXT);

        let heading = pos2(side.left(), side.top() + 58.0);
        let heading = paint_fitted(
            ui,
            heading,
            Align2::LEFT_TOP,
            &format!("Round {} on {}", self.round + 1, self.game.map),
            40.0,
            side.width(),
            TEXT,
        );
        let (word, color) = if round.won { ("Won", WIN) } else { ("Lost", LOSS) };
        let below = pos2(side.left(), heading.bottom() + 2.0);
        let word = paint_display(ui, below, Align2::LEFT_TOP, word, 26.0, color);
        let half = if round.attacking { "attacking" } else { "defending" };
        let line = format!("{half}, by {}", round.outcome.words());
        let beside = pos2(word.right() + 10.0, word.center().y);
        ui.painter().text(beside, Align2::LEFT_CENTER, line, theme::body(16.0), SOFT);

        self.teams(ui, &scene, side.with_min_y(word.bottom() + 18.0));
        self.feed(ui, &scene, side.with_min_y(word.bottom() + 142.0));
        self.foot(ui, &scene, side);
    }

    fn teams(&self, ui: &mut Ui, scene: &Scene, area: Rect) {
        for (index, side) in [Side::Ally, Side::Enemy].into_iter().enumerate() {
            let left = area.left() + index as f32 * area.width() / 2.0;
            let team = (0..self.lobby.players.len()).filter(|p| self.lobby.side(*p) == Some(side));
            let mut alive = 0;
            for (slot, player) in team.enumerate() {
                let face = Rect::from_min_size(pos2(left + 2.0 + slot as f32 * 43.0, area.top()), Vec2::splat(36.0));
                let up = !dead(scene, player);
                alive += u32::from(up);
                let round = corners(side, 36.0);
                art::agent_face(ui, face, &self.lobby.players[player].agent, round, if up { 1.0 } else { 0.25 });
                let color = match (up, player == scene.follow) {
                    (false, _) => EDGE,
                    (_, true) => TEXT,
                    _ => side_color(side),
                };
                ui.painter().rect_stroke(face, round, Stroke::new(2.0, color), StrokeKind::Outside);
                if !up {
                    fallen(ui, face.center(), 7.0, MUTED);
                }
            }
            let words = if side == Side::Ally { "Your team" } else { "Other team" };
            let at = pos2(left, area.top() + 46.0);
            ui.painter().text(at, Align2::LEFT_TOP, format!("{words}, {alive} alive"), theme::medium(15.0), SOFT);
        }
    }

    /// The latest few kills, newest first, as in the game.
    fn feed(&self, ui: &mut Ui, scene: &Scene, area: Rect) {
        const ROW: f32 = 44.0;
        let past = scene.all.iter().filter(|m| m.at <= scene.at).rev();
        for (index, moment) in past.take(6).enumerate() {
            let row = Rect::from_min_size(area.min + vec2(0.0, index as f32 * ROW), vec2(area.width(), ROW - 6.0));
            let faded = if index == 0 { 1.0 } else { 0.8 };
            ui.painter().rect_filled(row, theme::RADIUS, Color32::from_white_alpha(if index == 0 { 26 } else { 12 }));
            let person = |player: usize, x: f32| {
                let who = &self.lobby.players[player];
                let face = Rect::from_center_size(pos2(x + 13.0, row.center().y), Vec2::splat(26.0));
                art::agent_face(ui, face, &who.agent, corners(who.side, 26.0), faded);
                let color = side_color(who.side).gamma_multiply(faded);
                let at = pos2(x + 34.0, row.center().y);
                ui.painter().text(at, Align2::LEFT_CENTER, name(&self.lobby, player), theme::semibold(16.0), color);
            };
            let left = row.left() + 10.0;
            match moment.what {
                Happened::Kill(k) => {
                    let kill = &scene.round.kills[k];
                    person(kill.killer, left);
                    let icon =
                        Rect::from_center_size(pos2(row.left() + row.width() * 0.5, row.center().y), vec2(70.0, 22.0));
                    if !art::kill_icon(ui, icon, &self.lobby.players[kill.killer].agent, &kill.weapon) {
                        let font = theme::body(14.0);
                        ui.painter().text(icon.center(), Align2::CENTER_CENTER, &kill.weapon, font, SOFT);
                    }
                    person(kill.victim, row.left() + row.width() * 0.63);
                }
                what => {
                    let plant = what == Happened::Plant;
                    let spike = if plant { &scene.round.plant } else { &scene.round.defuse };
                    let Some(spike) = spike else { continue };
                    person(spike.player, left);
                    let words = if plant { "planted the spike" } else { "defused the spike" };
                    let at = pos2(row.left() + row.width() * 0.4, row.center().y);
                    ui.painter().text(at, Align2::LEFT_CENTER, words, theme::body(16.0), TEXT);
                }
            }
        }
    }

    fn foot(&self, ui: &Ui, scene: &Scene, area: Rect) {
        let end = scene.all.last().map_or(1.0, |m| m.at as f32 + AFTER);
        let bar = Rect::from_min_max(
            pos2(area.left() + 52.0, area.bottom() - 66.0),
            pos2(area.right(), area.bottom() - 62.0),
        );
        let painter = ui.painter();
        let at = pos2(area.left(), bar.center().y);
        painter.text(at, Align2::LEFT_CENTER, clock(scene.at), theme::number(17.0), TEXT);
        painter.rect_filled(bar, 2, LINE);
        let part = (scene.at as f32 / end).clamp(0.0, 1.0);
        painter.rect_filled(bar.with_max_x(bar.left() + bar.width() * part), 2, TEXT);
        for moment in &scene.all {
            let Happened::Kill(kill) = moment.what else { continue };
            let color = side_color(self.lobby.players[scene.round.kills[kill].killer].side);
            let x = bar.left() + bar.width() * moment.at as f32 / end;
            painter.rect_filled(Rect::from_center_size(pos2(x, bar.center().y), vec2(3.0, 14.0)), 1, color);
        }
        let score =
            format!("{} {}\u{2013}{}", format::result(self.game.result), self.game.rounds_won, self.game.rounds_lost);
        painter.text(
            area.left_bottom() - vec2(0.0, 14.0),
            Align2::LEFT_BOTTOM,
            score,
            theme::semibold(16.0),
            result_color(self.game.result),
        );
        let site = area.right_bottom() - vec2(0.0, 14.0);
        painter.text(site, Align2::RIGHT_BOTTOM, "aventasgaming.com", theme::medium(15.0), SOFT);
        let note = "Routes between kills are estimated.";
        painter.text(area.left_bottom() + vec2(0.0, 6.0), Align2::LEFT_BOTTOM, note, theme::body(13.0), MUTED);
    }
}
