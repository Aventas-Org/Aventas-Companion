//! Ties state, background work and pages together.

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

use aventas_core::api::{Api, ApiError, Site};
use aventas_core::auth::PendingSignIn;
use aventas_core::demo::Demo;
use aventas_core::discord::{Link, Presence};
use aventas_core::game::{GameEvent, GameWatch, is_running};
use aventas_core::goals::{self, Goal, Kind, Sync};
use aventas_core::model::Match;
use aventas_core::recap::Recap;
use aventas_core::settings::Settings;
use aventas_core::update::{self, Release, UpdateError};
use aventas_core::{SITE, token};
use eframe::egui::{
    self, Align, CentralPanel, Frame, Key, Layout, Rect, ScrollArea, TextureHandle, TextureOptions, Ui, UiBuilder,
    ViewportCommand, vec2,
};
use eframe::egui_wgpu::RenderState;

use crate::art::Art;
use crate::chrome;
use crate::foil;
use crate::format::{now_ms, week_start};
use crate::pages::{self, Note, Picture, Reel, Sharing, SignIn};
use crate::platform::{self, Tray};
use crate::share::{self, Card, Face, Studio};
use crate::stage;
use crate::state::{Action, Data, Fetching, Filming, MatchTab, Page, Play, Replay, Stop, Telling, View};
use crate::tasks::{Event, Poster, Tasks};
use crate::theme::{self, TEXT};
use crate::video::VideoError;
use crate::widgets::{PAGE_TOP, arrive, period_picker, quiet, text};

const MATCH_PAGE: usize = 200;
/// Lines get hard to follow past this; wider windows centre the page.
const PAGE_WIDTH: f32 = 1360.0;
const GAME_POLL: Duration = Duration::from_secs(10);
/// Scores settle on Riot's side shortly after a match; don't refresh too early.
const REFRESH_AFTER_GAME: Duration = Duration::from_secs(90);
/// If the session's matches aren't there yet, look again this often...
const RECAP_RETRY: Duration = Duration::from_secs(180);
/// ...this many times in all.
const RECAP_TRIES: u32 = 4;
/// How often the open Live page looks for matches that have ended.
const LIVE_REFRESH: Duration = Duration::from_secs(180);
/// How often to see whether a new week has begun.
const WEEK_CHECK: Duration = Duration::from_secs(3600);
/// How often to look for a new version while Companion stays open.
const UPDATE_CHECK: Duration = Duration::from_secs(3600);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    SignedOut,
    Sample,
    Member,
}

#[derive(Default)]
pub enum Update {
    #[default]
    Idle,
    Checking,
    Latest,
    Available(Release),
    Downloading,
    Failed(Option<Release>, UpdateError),
}

pub struct App {
    api: Api,
    /// The signed-in session, set aside while sample data is on screen.
    member: Option<Api>,
    mode: Mode,
    data: Data,
    view: View,
    tasks: Tasks,
    settings: Settings,
    settings_path: Option<PathBuf>,
    pending: Option<PendingSignIn>,
    sign_in: SignIn,
    notice: Option<String>,
    update: Update,
    release: Option<Release>,
    /// The version already offered on the desktop.
    update_offered: Option<String>,
    /// When to look for a new version again. `None` in builds that can't update.
    update_at: Option<Instant>,
    /// The version the player chose to install later.
    update_later: Option<String>,
    logo: TextureHandle,
    tray: Option<Tray>,
    game_running: bool,
    refresh_at: Option<Instant>,
    /// When the game was started, until its session has been summed up.
    session_start: Option<i64>,
    recap_tries: u32,
    /// When the current or latest session was first noticed; unlike
    /// `session_start` it stays after the recap.
    played_since: Option<i64>,
    /// When the Live page next looks for finished matches.
    live_at: Option<Instant>,
    /// Goals tried out on sample data; never saved.
    sample_goals: Vec<Goal>,
    /// The account's goals were asked for, or are being replaced.
    goals_asked: bool,
    goals_going: bool,
    /// When to see whether last week can be summed up.
    week_at: Option<Instant>,
    presence: Option<Presence>,
    /// The player may be connecting VALORANT in the browser.
    connecting: bool,
    looked: bool,
    /// Draws pictures to share. Missing until the first one is wanted.
    studio: Option<Arc<Studio>>,
    /// What to draw them with, and where game art is kept.
    graphics: Option<(RenderState, Option<PathBuf>)>,
    sharing: Option<Sharing>,
    quitting: bool,
}

fn site() -> String {
    // Development builds may point at a local website.
    if cfg!(debug_assertions)
        && let Ok(url) = std::env::var("AVENTAS_SITE")
    {
        return url;
    }
    SITE.into()
}

/// Checks for the game on its own thread for as long as the app runs.
fn watch_game(poster: Poster) {
    std::thread::spawn(move || {
        let mut watch = GameWatch::default();
        loop {
            if let Some(event) = is_running().and_then(|running| watch.observe(running)) {
                poster.post(Event::Game(event));
            }
            std::thread::sleep(GAME_POLL);
        }
    });
}

/// What the player should know, or do, about their Discord status.
pub fn discord_words(playing: bool, link: &Link) -> String {
    match link {
        _ if !playing => "VALORANT isn't open, so Discord shows nothing.".into(),
        Link::Idle | Link::Connecting => "Connecting to Discord\u{2026}".into(),
        Link::Missing => "Can't reach Discord. Open the Discord desktop app; Companion tries again every 30 seconds.".into(),
        Link::Refused(why) => format!("Discord said no: {why}."),
        Link::Shown => {
            "Discord has your status. If your profile doesn't show it, turn on activity sharing in Discord's settings, under Activity Privacy.".into()
        }
    }
}

fn sample_goals() -> Vec<Goal> {
    let set_at = now_ms() - 21 * 86_400_000;
    vec![
        Goal { kind: Kind::Rank, target: 1800.0, start: 1612.0, set_at },
        Goal { kind: Kind::Headshots, target: 27.0, start: 22.0, set_at },
    ]
}

/// The way out of sample data: back to the member's session, or into one.
fn leave_sample(has_session: bool) -> (&'static str, Action) {
    if has_session { ("Back to my account", Action::LeaveSample) } else { ("Sign in with browser", Action::SignIn) }
}

impl App {
    /// The app over `api`, with no saved state, tray or background threads.
    pub fn with_api(ctx: &egui::Context, api: Api, mode: Mode) -> Self {
        theme::install(ctx);
        Self {
            api,
            member: None,
            mode,
            data: Data::default(),
            view: View::default(),
            tasks: Tasks::new(ctx.clone(), true),
            settings: Settings::default(),
            settings_path: None,
            pending: None,
            sign_in: SignIn::Idle,
            notice: None,
            update: Update::Idle,
            release: None,
            update_offered: None,
            update_at: None,
            update_later: None,
            logo: theme::logo(ctx),
            tray: None,
            game_running: false,
            refresh_at: None,
            session_start: None,
            recap_tries: 0,
            played_since: None,
            live_at: None,
            sample_goals: sample_goals(),
            goals_asked: false,
            goals_going: false,
            week_at: None,
            presence: None,
            connecting: false,
            looked: false,
            studio: None,
            graphics: None,
            sharing: None,
            quitting: false,
        }
    }

    /// The real app. `inbox` delivers links from later launches.
    pub fn launch(ctx: &egui::Context, graphics: Option<RenderState>, inbox: Option<platform::Inbox>) -> Self {
        let session = token::load();
        let mode = if session.is_some() { Mode::Member } else { Mode::SignedOut };
        let mut app = Self::with_api(ctx, Api::new(Site::new(site(), session)), mode);
        app.tasks = Tasks::new(ctx.clone(), false);
        app.settings_path = aventas_core::settings::default_path();
        if let Some(path) = &app.settings_path {
            app.settings = Settings::load(path);
        }
        app.graphics = graphics.map(|state| (state, aventas_core::art::default_dir()));
        app.presence = Presence::start();
        app.welcome();
        if let Some(dir) = aventas_core::art::default_dir() {
            Art::install(ctx, dir);
        }
        if !platform::animations_enabled() {
            ctx.all_styles_mut(|style| style.animation_time = 0.0);
        }
        let poster = app.tasks.poster();
        app.tray = Tray::create(&poster);
        if let Some(inbox) = inbox {
            inbox.listen(poster.clone());
        }
        platform::register_link_handler();
        watch_game(poster);
        app.update_at = update::enabled().then(Instant::now);
        app
    }

    pub fn go(&mut self, page: Page) {
        self.act(Action::Go(page));
    }

    /// Moves the player's story to a moment of it.
    pub fn tell(&mut self, telling: Telling) {
        self.act(Action::Tell(telling));
    }

    /// Lets pictures be drawn on `graphics`, with game art kept in `art`.
    pub fn draw_with(&mut self, graphics: RenderState, art: Option<PathBuf>) {
        self.graphics = Some((graphics, art));
    }

    /// Greets a member who hasn't been through the welcome yet.
    pub fn welcome(&mut self) {
        if self.mode == Mode::Member && !self.settings.welcomed {
            self.view.page = Page::Welcome;
        }
    }

    pub fn page(&self) -> &Page {
        &self.view.page
    }

    pub fn mode(&self) -> Mode {
        self.mode
    }

    fn switch_identity(&mut self, mode: Mode, api: Api) {
        self.tasks.new_identity();
        self.api = api;
        self.mode = mode;
        self.data = Data::default();
        self.view = View::default();
        self.sign_in = SignIn::Idle;
        self.pending = None;
        self.member = None;
        self.notice = None;
        self.sharing = None;
        self.goals_asked = false;
        self.goals_going = false;
    }

    fn signed_out(&mut self) {
        // The next member to sign in here has goals of their own.
        if self.settings.goals_sync == Sync::Saved {
            self.settings.goals.clear();
            self.settings.goals_sync = Sync::New;
            self.save_settings();
        }
        token::clear();
        self.switch_identity(Mode::SignedOut, Api::new(Site::new(site(), None)));
    }

    fn goals_mut(&mut self) -> &mut Vec<Goal> {
        if self.mode == Mode::Sample { &mut self.sample_goals } else { &mut self.settings.goals }
    }

    fn save_goals(&mut self) {
        if self.mode != Mode::Member {
            return;
        }
        // Goals the account has never seen are added to its own, not put in their place.
        if self.settings.goals_sync == Sync::Saved {
            self.settings.goals_sync = Sync::Changed;
        }
        if !self.save_settings() {
            self.notice = Some("Windows didn't let Companion save that goal.".into());
        }
        if self.settings.goals_sync == Sync::Changed { self.send_goals() } else { self.ask_goals() }
    }

    fn ask_goals(&mut self) {
        self.goals_asked = true;
        let api = self.api.clone();
        self.tasks.run(move || Event::Goals(api.goals()));
    }

    /// Puts the goals on the account, one change at a time so that the last one stays.
    fn send_goals(&mut self) {
        if self.goals_going {
            return;
        }
        self.goals_going = true;
        let (api, goals) = (self.api.clone(), self.settings.goals.clone());
        self.tasks.run(move || {
            let reply = api.save_goals(&goals);
            Event::GoalsSaved(goals, reply)
        });
    }

    fn save_settings(&self) -> bool {
        self.settings_path.as_ref().is_none_or(|path| self.settings.save(path).is_ok())
    }

    fn share(&mut self, subject: share::Subject) {
        let Some(profile) = &self.data.profile.data else { return };
        let who = &profile.player;
        let card = Card {
            player: format!("{}#{}", who.riot_id, who.tagline),
            title: self.data.pro_look().and_then(|look| look.title.clone()),
            accent: theme::accent(self.tasks.context()),
            subject,
            now: now_ms(),
        };
        let picture = if let Some(studio) = self.studio() {
            let card = card.clone();
            self.tasks.run(move || {
                let picture = studio.picture(&card);
                Event::Picture(Box::new(card), picture)
            });
            Picture::Drawing
        } else {
            Picture::Failed
        };
        self.sharing = Some(Sharing { card, picture, note: None });
    }

    /// Makes a video of the replayed round, the way it is being looked at.
    fn film(&mut self) {
        let Some(detail) = &self.data.detail.data else { return };
        let (Some(lobby), Some(profile)) = (detail.lobby.clone(), &self.data.profile.data) else { return };
        let who = &profile.player;
        let reel = Reel {
            player: format!("{}#{}", who.riot_id, who.tagline),
            game: detail.game.clone(),
            round: self.view.round.min(lobby.rounds.len().saturating_sub(1)),
            lobby,
            view: self.view.replay,
        };
        let Some(studio) = self.studio() else {
            self.view.filming = Filming::Failed(VideoError::NoEncoder);
            return;
        };
        let stop = Stop::default();
        let stopped = stop.0.clone();
        self.view.filming = Filming::Making { part: 0.0, stop };
        let tell = self.tasks.teller();
        self.tasks.run(move || {
            let folder = platform::videos().map(|dir| dir.join("Aventas Companion"));
            let saved = folder.ok_or(VideoError::NotSaved).and_then(|dir| {
                studio.film(&reel, &dir, |part| {
                    tell(Event::Filmed(part));
                    !stopped.load(Ordering::Relaxed)
                })
            });
            Event::FilmSaved(saved)
        });
    }

    /// The week that has just ended, once, unless a game is on screen.
    fn look_back(&mut self, ctx: &egui::Context) {
        if self.mode != Mode::Member || !self.settings.weekly_recap || self.game_running {
            return;
        }
        let now = Instant::now();
        if self.week_at.is_none_or(|due| due <= now) {
            self.week_at = Some(now + WEEK_CHECK);
            let week = week_start(now_ms(), 0);
            match self.settings.week {
                Some(shown) if shown >= week => {}
                Some(_) => {
                    let api = self.api.clone();
                    self.tasks.run(move || Event::Week(week, api.matches(0, MATCH_PAGE)));
                }
                // Someone who just installed the app wants to see the app.
                None => {
                    self.settings.week = Some(week);
                    self.save_settings();
                }
            }
        }
        ctx.request_repaint_after(WEEK_CHECK);
    }

    /// Last week's recap, once per week: `week` is the first moment of this one.
    pub fn week_from(&mut self, week: i64, matches: &[Match]) -> Option<Recap> {
        if self.settings.week.is_some_and(|shown| shown >= week) {
            return None;
        }
        self.settings.week = Some(week);
        self.save_settings();
        // The middle of Sunday, whatever the clocks did that week.
        Recap::week(matches, week_start(week - 12 * 3_600_000, 0), week)
    }

    pub fn check_for_update(&mut self) {
        self.update_later = None;
        self.update = Update::Checking;
        self.tasks.run_detached(|| Event::UpdateChecked(update::check()));
    }

    /// Looks for a new version now and then, without showing that it does.
    fn watch_for_update(&mut self, ctx: &egui::Context) {
        let Some(due) = self.update_at.filter(|_| self.settings.check_updates) else { return };
        let now = Instant::now();
        if due <= now {
            self.update_at = Some(now + UPDATE_CHECK);
            if !matches!(self.update, Update::Checking | Update::Downloading) {
                self.tasks.run_detached(|| Event::UpdateChecked(update::check()));
            }
        }
        ctx.request_repaint_after(self.update_at.map_or(UPDATE_CHECK, |due| due.saturating_duration_since(now)));
    }

    /// Takes in the answer to an update check, asked for or not.
    pub fn update_checked(&mut self, reply: Result<Option<Release>, UpdateError>) {
        match reply {
            _ if matches!(self.update, Update::Downloading) => {}
            Ok(Some(release)) => {
                self.release = Some(release.clone());
                self.update = Update::Available(release);
            }
            Ok(None) => self.update = Update::Latest,
            // Only someone who asked needs to hear that it didn't work.
            Err(error) if matches!(self.update, Update::Checking) => self.update = Update::Failed(None, error),
            Err(_) => {}
        }
    }

    /// The version to announce over the page, unless there's something better
    /// to look at.
    fn announced(&self) -> Option<&Release> {
        let release = self.release.as_ref()?;
        let waiting = matches!(self.update, Update::Available(_) | Update::Downloading | Update::Failed(Some(_), _));
        let later = self.update_later.as_ref() == Some(&release.version.to_string());
        let busy = self.sharing.is_some() || self.game_running || matches!(self.view.page, Page::Welcome | Page::Story);
        (waiting && !later && !busy).then_some(release)
    }

    /// The version to offer on the desktop: once each, and only while nobody is
    /// looking at Companion.
    pub fn offered_on_desktop(&mut self, looking: bool) -> Option<Release> {
        if looking {
            return None;
        }
        let release = self.announced().filter(|_| matches!(self.update, Update::Available(_)))?.clone();
        let version = release.version.to_string();
        (self.update_offered.replace(version.clone()) != Some(version)).then_some(release)
    }

    /// Requests whatever the current page needs and does not have.
    fn load_page(&mut self) {
        if self.mode == Mode::SignedOut {
            return;
        }
        let period = self.view.period;
        macro_rules! need {
            ($slot:ident, $job:expr) => {
                if self.data.$slot.untouched() {
                    self.data.$slot.begin();
                    let api = self.api.clone();
                    #[allow(clippy::redundant_closure_call)]
                    self.tasks.run(move || $job(api));
                }
            };
        }
        need!(profile, |api: Api| Event::Profile(api.profile()));
        need!(pro, |api: Api| Event::Pro(api.pro()));
        need!(riot, |api: Api| Event::Riot(api.riot()));
        match self.view.page.clone() {
            Page::Overview => {
                need!(dashboard, |api: Api| Event::Dashboard(api.dashboard()));
            }
            Page::Goals | Page::Welcome => {
                if self.mode == Mode::Member && !self.goals_asked {
                    self.ask_goals();
                }
                need!(matches, |api: Api| Event::Matches(api.matches(0, MATCH_PAGE)));
                need!(dashboard, |api: Api| Event::Dashboard(api.dashboard()));
            }
            Page::Insights => {
                need!(insights, |api: Api| Event::Insights(api.insights()));
                // For the picture at the top.
                need!(matches, |api: Api| Event::Matches(api.matches(0, MATCH_PAGE)));
            }
            Page::Matches | Page::Live | Page::Grind => {
                need!(matches, |api: Api| Event::Matches(api.matches(0, MATCH_PAGE)))
            }
            Page::Match(id) => {
                need!(detail, |api: Api| {
                    let reply = api.match_detail(&id).map(Box::new);
                    Event::Detail(id, reply)
                });
                // For the review, then the player's averages.
                need!(matches, |api: Api| Event::Matches(api.matches(0, MATCH_PAGE)));
                need!(dashboard, |api: Api| Event::Dashboard(api.dashboard()));
            }
            Page::Agents => need!(agents, |api: Api| Event::Agents(period, api.agents(period))),
            Page::Maps => {
                need!(maps, |api: Api| Event::Maps(period, api.maps(period)));
                need!(combat, |api: Api| Event::Combat(period, api.combat(period)));
            }
            Page::Weapons => need!(combat, |api: Api| Event::Combat(period, api.combat(period))),
            Page::Progress => {
                need!(progress, |api: Api| Event::Progress(period, api.progress(period)));
                need!(analytics, |api: Api| Event::Analytics(period, api.analytics(period)));
                need!(insights, |api: Api| Event::Insights(api.insights()));
                // For last week.
                need!(matches, |api: Api| Event::Matches(api.matches(0, MATCH_PAGE)));
            }
            Page::Player(handle) | Page::Compare(handle) => {
                need!(player, |api: Api| {
                    let reply = api.player(&handle).map(Box::new);
                    Event::Player(handle, reply)
                });
                if matches!(self.view.page, Page::Compare(_)) {
                    need!(dashboard, |api: Api| Event::Dashboard(api.dashboard()));
                }
            }
            Page::Story => {
                need!(matches, |api: Api| Event::Matches(api.matches(0, MATCH_PAGE)));
                need!(progress, |api: Api| Event::Progress(period, api.progress(period)));
                need!(dashboard, |api: Api| Event::Dashboard(api.dashboard()));
            }
            Page::Card => need!(dashboard, |api: Api| Event::Dashboard(api.dashboard())),
            Page::Teammates => need!(teammates, |api: Api| Event::Teammates(api.teammates())),
            Page::Players | Page::Settings => {}
        }
        if matches!(self.view.page, Page::Overview | Page::Card | Page::Story) {
            self.make_card();
        }
    }

    fn studio(&mut self) -> Option<Arc<Studio>> {
        if self.studio.is_none()
            && let Some((graphics, art)) = &self.graphics
        {
            self.studio = Some(Arc::new(Studio::new(graphics, art.clone())));
        }
        self.studio.clone()
    }

    /// Draws both sides of the player's card, again whenever their stats change.
    fn make_card(&mut self) {
        let Some(face) = self.data.dashboard.data.as_ref().and_then(Face::of) else { return };
        let look = self.data.pro_look();
        let front = Card {
            player: face.name.clone(),
            title: look.and_then(|look| look.title.clone()),
            accent: look.and_then(|look| theme::accent_named(look.accent.as_deref()?)).unwrap_or(TEXT),
            subject: share::Subject::Player(Box::new(face.clone())),
            now: 0,
        };
        if self.data.card.wanted.as_ref() == Some(&front) {
            return;
        }
        // Without graphics it is tried again the next time a page wants it.
        let studio = self.studio();
        self.data.card.failed = studio.is_none();
        let Some(studio) = studio else { return };
        self.data.card.wanted = Some(front.clone());
        let subject = share::Subject::Player(Box::new(Face { back: true, ..face }));
        for card in [front.clone(), Card { subject, ..front }] {
            let studio = studio.clone();
            self.tasks.run(move || {
                let picture = studio.picture(&card).map(|mut picture| {
                    foil::cut_out(&mut picture);
                    picture
                });
                Event::CardFace(Box::new(card), picture)
            });
        }
    }

    /// Refetches this page's data, and looks for new matches where VALORANT is
    /// connected.
    fn refresh(&mut self) {
        self.reload();
        if self.data.riot.data.is_some() {
            self.ask_riot();
        }
    }

    fn ask_riot(&mut self) {
        self.data.riot.begin();
        let api = self.api.clone();
        self.tasks.run(move || Event::Riot(api.riot()));
    }

    /// Has the website fetch new matches, a few at a time.
    fn fetch_matches(&mut self, so_far: u32) {
        self.data.fetching = Fetching::Going(so_far);
        let api = self.api.clone();
        self.tasks.run(move || Event::Fetched(api.fetch_matches()));
    }

    /// Refetches this page's data; other pages reload when next opened.
    fn reload(&mut self) {
        let mut old = std::mem::take(&mut self.data);
        self.goals_asked = false;
        self.data.card = std::mem::take(&mut old.card);
        self.data.riot = std::mem::take(&mut old.riot);
        self.data.fetching = std::mem::take(&mut old.fetching);
        // Keep what is on screen until its replacement arrives.
        macro_rules! keep {
            ($($slot:ident),*) => {{ $( self.data.$slot.data = old.$slot.data.take(); )* }};
        }
        self.load_page();
        keep!(profile, pro);
        match self.view.page {
            Page::Overview | Page::Story => keep!(dashboard, progress, matches),
            Page::Card => keep!(dashboard),
            Page::Matches | Page::Live | Page::Grind => keep!(matches),
            Page::Insights => keep!(insights, matches),
            Page::Match(_) => keep!(detail, matches, dashboard),
            Page::Agents => keep!(agents),
            Page::Maps => keep!(maps, combat),
            Page::Weapons => keep!(combat),
            Page::Progress => keep!(progress, analytics, insights),
            Page::Goals | Page::Welcome => keep!(matches, dashboard),
            Page::Player(_) => keep!(player),
            Page::Compare(_) => keep!(player, dashboard),
            Page::Teammates => keep!(teammates),
            Page::Players => self.act(Action::Search),
            Page::Settings => {}
        }
    }

    fn act(&mut self, action: Action) {
        match action {
            Action::Go(page) => {
                self.notice = None;
                // They may have been changed on the website meanwhile.
                self.goals_asked &= page != Page::Goals;
                // Moving between a profile and its comparison keeps the player.
                let shown = match &self.view.page {
                    Page::Player(handle) | Page::Compare(handle) => Some(handle.clone()),
                    _ => None,
                };
                match &page {
                    Page::Player(handle) | Page::Compare(handle) if shown.as_ref() == Some(handle) => {}
                    Page::Match(_) => {
                        self.data.detail = Default::default();
                        self.view.replay = Replay { follow: None, ..self.view.replay.rewound() };
                    }
                    Page::Player(_) | Page::Compare(_) => self.data.player = Default::default(),
                    Page::Story => self.view.telling = Default::default(),
                    Page::Teammates => {
                        self.view.mates.note = None;
                        self.view.mates.parting = false;
                    }
                    _ => {}
                }
                self.view.page = page;
            }
            Action::Refresh => self.refresh(),
            Action::SetPeriod(period) => {
                self.view.period = period;
                self.data.agents = Default::default();
                self.data.maps = Default::default();
                self.data.combat = Default::default();
                self.data.progress = Default::default();
                self.data.analytics = Default::default();
            }
            Action::ShowWholeClimb(whole) => self.view.whole_climb = whole,
            Action::ShowMatchTab(tab) => self.view.match_tab = tab,
            Action::ShowRound(round) => {
                self.view.round = round;
                self.view.replay = self.view.replay.rewound();
                self.view.match_tab = MatchTab::Rounds;
            }
            Action::SetReplay(replay) => self.view.replay = replay,
            Action::Tell(telling) => self.view.telling = telling,
            Action::TurnCard => self.view.card_over = !self.view.card_over,
            Action::PickAgent(name) => self.view.agent = Some(name),
            Action::PickMap(name) => self.view.map = Some(name),
            Action::PickWeapon(name) => self.view.weapon = Some(name),
            Action::ShowFights(fights) => self.view.fights = fights,
            Action::ShowAllNumbers(all) => self.view.all_numbers = all,
            Action::ManageRiot => {
                self.connecting = true;
                let url = format!("{}/companion/riot", site());
                self.tasks.context().open_url(egui::OpenUrl::new_tab(url));
            }
            Action::PickTeammate(id) => {
                self.view.mates.picked = Some(id);
                self.view.mates.parting = false;
            }
            Action::AskToPart(asked) => self.view.mates.parting = asked,
            Action::MakeInvite => {
                self.view.mates.note = None;
                self.view.mates.waiting = true;
                let api = self.api.clone();
                self.tasks.run(move || Event::Invited(api.invite_teammate()));
            }
            Action::JoinTeammate => {
                self.view.mates.note = None;
                self.view.mates.waiting = true;
                let (api, code) = (self.api.clone(), self.view.mates.code.clone());
                self.tasks.run(move || Event::TeammatesChanged(api.join_teammate(&code)));
            }
            Action::RemoveTeammate(id) => {
                self.view.mates.note = None;
                self.view.mates.waiting = true;
                let api = self.api.clone();
                self.tasks.run(move || Event::TeammatesChanged(api.remove_teammate(&id)));
            }
            Action::LoadOlderMatches => {
                let offset = self.data.matches.data.as_ref().map_or(0, |list| list.items.len());
                self.data.matches.begin();
                let api = self.api.clone();
                self.tasks.run(move || Event::Matches(api.matches(offset, MATCH_PAGE)));
            }
            Action::Search => {
                let term = self.view.search.trim().to_owned();
                if term.is_empty() {
                    return;
                }
                self.data.search = Default::default();
                self.data.search.begin();
                let api = self.api.clone();
                self.tasks.run(move || {
                    let reply = api.search_players(&term);
                    Event::Search(term, reply)
                });
            }
            Action::SignIn => {
                self.signed_out();
                match PendingSignIn::start() {
                    Ok(pending) => {
                        self.pending = Some(pending);
                        self.sign_in = SignIn::WaitingForBrowser;
                        self.act(Action::OpenBrowserAgain);
                    }
                    Err(_) => {
                        self.notice =
                            Some("Windows couldn't start a secure sign-in. Restart Companion, then try again.".into())
                    }
                }
            }
            Action::OpenBrowserAgain => {
                if let Some(pending) = &self.pending {
                    let url = pending.browser_url(&site());
                    self.tasks.context().open_url(egui::OpenUrl::new_tab(url));
                }
            }
            Action::CancelSignIn => {
                self.pending = None;
                self.sign_in = SignIn::Idle;
            }
            Action::ViewSample => {
                let member = (self.mode == Mode::Member).then(|| self.api.clone());
                self.switch_identity(Mode::Sample, Api::new(Demo::default()));
                self.member = member;
            }
            Action::LeaveSample => {
                if let Some(api) = self.member.take() {
                    self.switch_identity(Mode::Member, api);
                }
            }
            Action::SignOut => {
                let api = self.api.clone();
                self.signed_out();
                // Best effort: the token is already gone from this computer.
                self.tasks.run(move || Event::SignedOut(api.logout()));
            }
            Action::SetPublic(public) => {
                let api = self.api.clone();
                self.tasks.run(move || Event::Visibility(api.set_public(public)));
            }
            Action::SetGoal(goal) => {
                let goals = self.goals_mut();
                goals.retain(|g| g.kind != goal.kind);
                goals.push(goal);
                self.view.goal.target = None;
                self.save_goals();
            }
            Action::RemoveGoal(kind) => {
                self.goals_mut().retain(|g| g.kind != kind);
                self.save_goals();
            }
            Action::ShowExampleRecap => platform::show_recap(None),
            Action::SettingsChanged => {
                let saved = self.save_settings();
                let startup =
                    self.settings_path.is_none() || platform::set_start_with_windows(self.settings.start_with_windows);
                self.notice = (!saved || !startup).then(|| "Windows didn't let Companion save that setting.".into());
            }
            Action::Share(subject) => self.share(subject),
            Action::StopSharing => self.sharing = None,
            Action::CopyPicture => {
                if let Some(Sharing { picture: Picture::Ready(_, picture), note, .. }) = &mut self.sharing {
                    self.tasks.context().copy_image((**picture).clone());
                    *note = Some(Note::Copied);
                }
            }
            Action::SavePicture => {
                if let Some(Sharing { picture: Picture::Ready(_, picture), card, note }) = &mut self.sharing {
                    *note = None;
                    let (picture, card) = (picture.clone(), card.clone());
                    self.tasks.run(move || {
                        let folder = platform::pictures().map(|dir| dir.join("Aventas Companion"));
                        Event::PictureSaved(folder.and_then(|dir| share::save(&picture, &card, &dir).ok()))
                    });
                }
            }
            Action::SaveFilm => self.film(),
            Action::StopFilm => self.view.filming = Filming::Idle,
            Action::ShowFile(path) => platform::show_file(&path),
            Action::ChooseFirstGoal => self.view.welcome_goal = true,
            Action::FinishWelcome => {
                self.settings.welcomed = true;
                self.save_settings();
                self.view.welcome_goal = false;
                self.act(Action::Go(Page::Overview));
            }
            Action::CheckForUpdate => self.check_for_update(),
            Action::UpdateLater => self.update_later = self.release.as_ref().map(|r| r.version.to_string()),
            Action::InstallUpdate => {
                if let Some(release) = self.release.clone()
                    && !matches!(self.update, Update::Downloading)
                {
                    self.update = Update::Downloading;
                    self.tasks.run_detached(move || Event::UpdateReady(update::download(&release)));
                }
            }
        }
    }

    fn handle(&mut self, ctx: &egui::Context, event: Event) {
        // An expired session ends here, whichever request noticed it.
        macro_rules! store {
            ($slot:ident, $reply:expr) => {{
                let reply = $reply;
                if self.expired(reply.as_ref().err()) {
                    return;
                }
                self.data.$slot.finish(reply);
            }};
        }
        match event {
            Event::Profile(reply) => store!(profile, reply),
            Event::Dashboard(reply) => store!(dashboard, reply),
            Event::Matches(reply) => {
                let mut list = self.data.matches.data.take().unwrap_or_default();
                match reply {
                    Ok(page) => {
                        // A page only extends the list it was requested for.
                        list.items.truncate(page.offset);
                        list.total = page.total;
                        list.items.extend(page.matches);
                        self.data.matches.finish(Ok(list));
                    }
                    Err(error) => {
                        if self.expired(Some(&error)) {
                            return;
                        }
                        self.data.matches.data = (!list.items.is_empty()).then_some(list);
                        self.data.matches.finish(Err(error));
                    }
                }
            }
            Event::Detail(id, reply) if self.view.page == Page::Match(id.clone()) => store!(detail, reply.map(|b| *b)),
            Event::Agents(period, reply) if period == self.view.period => store!(agents, reply),
            Event::Maps(period, reply) if period == self.view.period => store!(maps, reply),
            Event::Combat(period, reply) if period == self.view.period => store!(combat, reply),
            Event::Progress(period, reply) if period == self.view.period => store!(progress, reply),
            Event::Analytics(period, reply) if period == self.view.period => store!(analytics, reply),
            Event::Insights(reply) => store!(insights, reply),
            Event::Pro(reply) => store!(pro, reply),
            Event::Riot(reply) => {
                let linked = |data: &Data| data.riot.data.as_ref().map(|riot| riot.linked);
                let before = linked(&self.data);
                store!(riot, reply);
                let after = linked(&self.data);
                if before.is_some() && before != after {
                    // Connected or disconnected in the browser meanwhile.
                    self.connecting = false;
                    self.reload();
                }
                let open = self.data.riot.data.as_ref().is_some_and(|riot| riot.available && riot.linked);
                if open && self.data.riot.error.is_none() && !matches!(self.data.fetching, Fetching::Going(_)) {
                    self.fetch_matches(0);
                }
            }
            Event::Fetched(reply) => {
                if self.expired(reply.as_ref().err()) {
                    return;
                }
                let Fetching::Going(before) = self.data.fetching else { return };
                let (total, more) = match reply {
                    Ok(fetched) => (before + fetched.added, fetched.more),
                    Err(error) => {
                        self.data.fetching = Fetching::Failed(error);
                        (before, false)
                    }
                };
                if more {
                    self.fetch_matches(total);
                    return;
                }
                if matches!(self.data.fetching, Fetching::Going(_)) {
                    self.data.fetching = Fetching::Idle;
                }
                if total > 0 {
                    self.reload();
                }
            }
            // Without an answer the goals here stay as they are, and go later.
            Event::Goals(reply) => {
                if self.expired(reply.as_ref().err()) {
                    return;
                }
                if let Ok(account) = reply
                    && !self.goals_going
                {
                    let goals = goals::agree(&self.settings.goals, self.settings.goals_sync, account.clone());
                    let same = goals == account;
                    self.settings.goals = goals;
                    self.settings.goals_sync = if same { Sync::Saved } else { Sync::Changed };
                    self.save_settings();
                    if !same {
                        self.send_goals();
                    }
                }
            }
            Event::GoalsSaved(sent, reply) => {
                self.goals_going = false;
                if self.expired(reply.as_ref().err()) {
                    return;
                }
                if sent != self.settings.goals {
                    self.send_goals();
                } else if reply.is_ok() {
                    self.settings.goals_sync = Sync::Saved;
                    self.save_settings();
                }
            }
            Event::Teammates(reply) => store!(teammates, reply),
            Event::Invited(reply) => {
                if self.expired(reply.as_ref().err()) {
                    return;
                }
                self.view.mates.waiting = false;
                match reply {
                    Ok(invite) => self.view.mates.invite = Some(invite),
                    Err(error) => self.view.mates.note = Some(error.to_string()),
                }
            }
            Event::TeammatesChanged(reply) => {
                if self.expired(reply.as_ref().err()) {
                    return;
                }
                self.view.mates.waiting = false;
                match reply {
                    Ok(()) => {
                        self.view.mates = Default::default();
                        self.data.teammates.begin();
                        let api = self.api.clone();
                        self.tasks.run(move || Event::Teammates(api.teammates()));
                    }
                    Err(error) => self.view.mates.note = Some(error.to_string()),
                }
            }
            Event::Search(term, reply) if term == self.view.search.trim() => store!(search, reply),
            Event::Player(handle, reply)
                if [Page::Player(handle.clone()), Page::Compare(handle.clone())].contains(&self.view.page) =>
            {
                store!(player, reply.map(|b| *b))
            }
            // Replies for a page, period or search the user has left.
            Event::Detail(..)
            | Event::Agents(..)
            | Event::Maps(..)
            | Event::Combat(..)
            | Event::Progress(..)
            | Event::Analytics(..)
            | Event::Player(..) => {}
            Event::Search(..) => self.data.search.loading = false,
            Event::Visibility(reply) => {
                if self.expired(reply.as_ref().err()) {
                    return;
                }
                match reply {
                    Ok(public) => {
                        if let Some(profile) = &mut self.data.profile.data {
                            profile.meta.is_public = public;
                        }
                    }
                    Err(error) => self.notice = Some(error.to_string()),
                }
            }
            Event::SignedIn(Ok(session)) => {
                let kept = token::save(&session);
                self.switch_identity(Mode::Member, Api::new(Site::new(site(), Some(session))));
                self.welcome();
                if !kept && cfg!(windows) {
                    if self.view.page != Page::Welcome {
                        self.view.page = Page::Settings;
                    }
                    self.notice =
                        Some("Windows couldn't store your sign-in, so you'll need to sign in again next time.".into());
                }
            }
            Event::SignedIn(Err(error)) => {
                self.sign_in = SignIn::Idle;
                self.pending = None;
                self.notice = Some(error.to_string());
            }
            Event::SignedOut(Ok(())) => {}
            Event::SignedOut(Err(error)) => {
                self.notice =
                    Some(format!("Signed out on this computer, but couldn't end the session on the website. {error}"));
            }
            Event::UpdateChecked(reply) => self.update_checked(reply),
            Event::UpdateReady(Ok(installer)) => {
                if platform::run_installer(&installer) {
                    self.quit(ctx);
                } else {
                    self.update = Update::Failed(self.release.clone(), UpdateError::Disk);
                }
            }
            Event::UpdateReady(Err(error)) => self.update = Update::Failed(self.release.clone(), error),
            Event::Activate(link) => {
                self.show_window(ctx);
                if let Some(link) = link {
                    self.accept_link(&link);
                }
            }
            Event::Game(event) => self.game(event),
            Event::Recap(reply) => {
                if self.expired(reply.as_ref().err()) {
                    return;
                }
                if let Some(recap) = reply.ok().and_then(|page| self.recap_from(&page.matches)) {
                    platform::show_recap(Some(&recap));
                } else if self.recap_tries < RECAP_TRIES && !self.game_running {
                    self.refresh_at = Some(Instant::now() + RECAP_RETRY);
                    ctx.request_repaint_after(RECAP_RETRY);
                }
            }
            Event::Week(week, reply) => {
                if self.expired(reply.as_ref().err()) {
                    return;
                }
                // Without an answer, the next check asks again.
                if let Ok(page) = reply
                    && !self.game_running
                    && let Some(recap) = self.week_from(week, &page.matches)
                {
                    platform::show_recap(Some(&recap));
                }
            }
            Event::Picture(card, picture) => {
                if let Some(sharing) = self.sharing.as_mut().filter(|sharing| sharing.card == *card) {
                    sharing.picture = picture.map_or(Picture::Failed, |picture| {
                        let texture = ctx.load_texture("share", picture.clone(), TextureOptions::LINEAR);
                        Picture::Ready(texture, Arc::new(picture))
                    });
                }
            }
            Event::CardFace(card, picture) => {
                let share::Subject::Player(face) = &card.subject else { return };
                let back = face.back;
                let front = Card {
                    subject: share::Subject::Player(Box::new(Face { back: false, ..(**face).clone() })),
                    ..*card
                };
                // The stats moved on while it was being drawn.
                if self.data.card.wanted.as_ref() != Some(&front) {
                    return;
                }
                let Some(picture) = picture else {
                    self.data.card.failed = true;
                    return;
                };
                // Small on Overview and large on its own page.
                let options =
                    TextureOptions { mipmap_mode: Some(egui::TextureFilter::Linear), ..TextureOptions::LINEAR };
                let texture = Some(ctx.load_texture("card", picture, options));
                *(if back { &mut self.data.card.back } else { &mut self.data.card.front }) = texture;
            }
            Event::Filmed(done) => {
                if let Filming::Making { part, .. } = &mut self.view.filming {
                    *part = done;
                }
            }
            Event::FilmSaved(Err(VideoError::Stopped)) => {}
            Event::FilmSaved(result) => {
                if matches!(self.view.filming, Filming::Making { .. }) {
                    self.view.filming = result.map_or_else(Filming::Failed, Filming::Saved);
                }
            }
            Event::PictureSaved(path) => {
                if let Some(sharing) = &mut self.sharing {
                    sharing.note = Some(path.map_or(Note::NotSaved, Note::Saved));
                }
            }
            Event::InstallUpdate => {
                // In sight, so the download and any trouble with it are too.
                self.show_window(ctx);
                self.act(Action::InstallUpdate);
            }
            Event::UpdateLater => self.act(Action::UpdateLater),
            Event::OpenMatches => {
                self.show_window(ctx);
                if self.mode != Mode::SignedOut {
                    self.act(Action::Go(Page::Matches));
                }
            }
            Event::Quit => self.quit(ctx),
        }
    }

    pub fn game(&mut self, event: GameEvent) {
        self.game_running = event == GameEvent::Started;
        if self.game_running {
            self.refresh_at = None;
            self.session_start = Some(now_ms());
            self.played_since = self.session_start;
        } else if self.settings.watch_game && self.mode == Mode::Member {
            self.session_ended(self.session_start.unwrap_or_else(now_ms));
        }
    }

    /// Since when Discord should say the player is in a game. Needs no account.
    pub fn shown_on_discord(&self) -> Option<i64> {
        let wanted = self.game_running && self.settings.discord && self.settings.watch_game;
        self.played_since.filter(|_| wanted)
    }

    /// What Settings says about the Discord status, where there is one.
    fn discord_status(&self) -> Option<String> {
        let link = self.presence.as_ref()?.link();
        (self.settings.discord && self.settings.watch_game).then(|| discord_words(self.game_running, &link))
    }

    /// Schedules the refresh and recap for a session that began at `start`.
    pub fn session_ended(&mut self, start: i64) {
        self.session_start = Some(start);
        self.recap_tries = 0;
        self.refresh_at = Some(Instant::now() + REFRESH_AFTER_GAME);
    }

    /// Sums up the last session once, as soon as `matches` has any of it.
    pub fn recap_from(&mut self, matches: &[Match]) -> Option<Recap> {
        let recap = Recap::since(matches, self.session_start?)?;
        self.session_start = None;
        Some(recap)
    }

    fn expired(&mut self, error: Option<&ApiError>) -> bool {
        let expired = error == Some(&ApiError::Unauthorized) && self.mode == Mode::Member;
        if expired {
            self.signed_out();
            self.notice = Some(ApiError::Unauthorized.to_string());
        }
        expired
    }

    /// Handles `aventas://` links, wherever they came from.
    pub fn accept_link(&mut self, link: &str) {
        let Some(pending) = &self.pending else {
            // Never let a stray link disturb someone already signed in.
            if self.mode == Mode::SignedOut {
                self.notice =
                    Some("That sign-in link is no longer active. Choose Sign in with browser to start again.".into());
            }
            return;
        };
        match pending.accept(link) {
            Ok(code) => {
                let verifier = pending.verifier().to_owned();
                self.pending = None;
                self.sign_in = SignIn::Finishing;
                let api = self.api.clone();
                self.tasks.run(move || Event::SignedIn(api.exchange(&code, &verifier)));
            }
            Err(error) => self.notice = Some(error.to_string()),
        }
    }

    fn show_window(&self, ctx: &egui::Context) {
        ctx.send_viewport_cmd(ViewportCommand::Visible(true));
        ctx.send_viewport_cmd(ViewportCommand::Minimized(false));
        ctx.send_viewport_cmd(ViewportCommand::Focus);
    }

    fn quit(&mut self, ctx: &egui::Context) {
        self.quitting = true;
        ctx.send_viewport_cmd(ViewportCommand::Close);
    }

    /// Everything that must happen even while the window is hidden.
    pub fn tick(&mut self, ctx: &egui::Context) {
        while let Some(event) = self.tasks.next() {
            self.handle(ctx, event);
        }
        self.look_back(ctx);
        self.watch_for_update(ctx);
        let looking = ctx.input(|i| i.viewport().focused == Some(true));
        let back = looking && !std::mem::replace(&mut self.looked, looking);
        if back && self.connecting && self.mode == Mode::Member && !self.data.riot.loading {
            self.ask_riot();
        }
        if self.update_at.is_some()
            && let Some(release) = self.offered_on_desktop(looking)
        {
            platform::show_update(&release.version.to_string(), &release.notes);
        }
        let playing = self.shown_on_discord();
        if let Some(presence) = &mut self.presence {
            presence.set(playing);
        }
        let following = self.view.page == Page::Live && self.game_running && self.mode == Mode::Member;
        if following && !self.data.matches.loading {
            let now = Instant::now();
            if self.live_at.is_none_or(|due| due <= now) {
                self.live_at = Some(now + LIVE_REFRESH);
                self.refresh();
            }
            ctx.request_repaint_after(LIVE_REFRESH);
        }
        if let Some(due) = self.refresh_at {
            let wait = due.saturating_duration_since(Instant::now());
            if wait.is_zero() {
                self.refresh_at = None;
                self.refresh();
                if self.settings.recap && self.session_start.is_some() && self.mode == Mode::Member {
                    self.recap_tries += 1;
                    let api = self.api.clone();
                    self.tasks.run(move || Event::Recap(api.matches(0, 50)));
                }
            } else {
                ctx.request_repaint_after(wait);
            }
        }
        if ctx.input(|i| i.viewport().close_requested())
            && !self.quitting
            && self.settings.close_to_tray
            && self.tray.is_some()
        {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            ctx.send_viewport_cmd(ViewportCommand::Visible(false));
        }
    }

    pub fn draw(&mut self, ui: &mut Ui) {
        self.load_page();
        let picked = self.data.pro_look().and_then(|look| theme::accent_named(look.accent.as_deref()?));
        theme::set_accent(ui.ctx(), picked.unwrap_or(TEXT));
        let mut actions = Vec::new();
        if ui.input(|i| i.key_pressed(Key::F5)) && self.mode != Mode::SignedOut {
            actions.push(Action::Refresh);
        }
        if matches!(self.view.page, Page::Match(_))
            && self.sharing.is_none()
            && ui.input(|i| i.key_pressed(Key::Escape))
        {
            actions.push(Action::Go(Page::Matches));
        }
        if matches!(self.view.page, Page::Story | Page::Card)
            && self.sharing.is_none()
            && ui.input(|i| i.key_pressed(Key::Escape))
        {
            actions.push(Action::Go(Page::Overview));
        }
        stage::set_playing(ui.ctx(), self.game_running);
        chrome::resize_edges(ui);
        if self.mode == Mode::SignedOut {
            CentralPanel::default().frame(Frame::new().fill(theme::BG)).show(ui, |ui| {
                pages::sign_in(ui, &self.logo, self.sign_in, self.notice.as_deref(), &mut actions);
            });
            chrome::strip(ui, 0.0, |_, _| {});
        } else if self.view.page == Page::Welcome {
            CentralPanel::default().frame(Frame::new().fill(theme::BG)).show(ui, |ui| {
                let notice = self.notice.as_deref();
                pages::welcome(ui, &self.data, &mut self.settings, &mut self.view, notice, now_ms(), &mut actions);
            });
            chrome::strip(ui, 0.0, |_, _| {});
        } else if self.view.page == Page::Story {
            CentralPanel::default().frame(Frame::new().fill(theme::BG)).show(ui, |ui| {
                pages::story(ui, &self.data, &self.view, &mut actions);
            });
            chrome::strip(ui, 0.0, |ui, bar| {
                let row = Layout::left_to_right(Align::Center);
                let bar = bar.with_min_x(bar.left() + chrome::MARGIN);
                let ui = &mut ui.new_child(UiBuilder::new().max_rect(bar).layout(row));
                pages::story_controls(ui, self.view.telling, &mut actions);
            });
        } else {
            CentralPanel::default().frame(Frame::new().fill(theme::BG)).show(ui, |ui| self.pages(ui, &mut actions));
        }
        if let Some(sharing) = &self.sharing {
            pages::sharing(ui, sharing, &mut actions);
        }
        if let Some(release) = self.announced() {
            pages::new_version(ui, release, &self.update, &mut actions);
        }
        for action in actions {
            self.act(action);
        }
    }

    /// The page, under the strip and above the footer.
    fn pages(&mut self, ui: &mut Ui, actions: &mut Vec<Action>) {
        let news = self.news();
        let mut full = ui.max_rect();
        if news.is_some() {
            full.max.y -= chrome::FOOTER;
        }
        let body = &mut ui.new_child(UiBuilder::new().max_rect(full).id_salt("page"));
        body.set_clip_rect(full);
        stage::set_light(ui, theme::accent(ui.ctx()));
        // A salt per page so each one opens at the top, and the list of matches
        // is where it was left on the way back from one.
        let place = self.view.page.clone();
        let scrolled = ScrollArea::vertical().id_salt(format!("{place:?}")).auto_shrink(false).show(body, |ui| {
            let spare = ((full.width() - 2.0 * chrome::MARGIN - PAGE_WIDTH) / 2.0).max(0.0);
            let mut page = ui.available_rect_before_wrap();
            page.min += vec2(chrome::MARGIN + spare, PAGE_TOP);
            page.max.x -= chrome::MARGIN + spare;
            ui.scope_builder(UiBuilder::new().max_rect(page), |ui| {
                ui.multiply_opacity(arrive(ui, &place, 0.16));
                stage::set_top(ui, page.top() - PAGE_TOP);
                let tabs = place.tabs();
                let row = Rect::from_min_size(page.min, vec2(page.width(), chrome::TABS));
                if !tabs.is_empty() {
                    ui.add_space(chrome::TABS + 18.0);
                }
                self.content(ui, actions);
                // Last, so they stand in front of the page's own scenery.
                if !tabs.is_empty() {
                    let picking = matches!(place, Page::Agents | Page::Maps | Page::Weapons);
                    let ui =
                        &mut ui.new_child(UiBuilder::new().max_rect(row).layout(Layout::left_to_right(Align::Center)));
                    chrome::tabs(ui, tabs, &place, actions);
                    if picking {
                        ui.add_space(8.0);
                        period_picker(ui, self.view.period, actions);
                    }
                }
            });
            ui.add_space(56.0);
        });
        let cover = (scrolled.state.clamped_offset().y / 48.0).clamp(0.0, 1.0);
        let section = self.view.page.section();
        chrome::strip(ui, cover, |ui, bar| {
            chrome::pages(ui, bar, &self.logo, &section, self.game_running, actions);
        });
        if let Some((label, button, action)) = news {
            chrome::footer(ui, |ui| {
                ui.label(text(label, theme::body(13.0), TEXT));
                if quiet(ui, button).clicked() {
                    actions.push(action);
                }
            });
        }
    }

    fn play(&self) -> Play {
        // Sample data has a session of its own: the last three matches.
        let sample = || self.data.matches.data.as_ref()?.items.get(2).map(|m| m.played_at);
        Play {
            watching: self.settings.watch_game,
            running: self.game_running,
            since: if self.mode == Mode::Sample { sample() } else { self.played_since },
        }
    }

    fn content(&mut self, ui: &mut Ui, actions: &mut Vec<Action>) {
        let now = now_ms();
        let goals = if self.mode == Mode::Sample { &self.sample_goals } else { &self.settings.goals };
        let play = self.play();
        let (data, view) = (&self.data, &mut self.view);
        match view.page {
            Page::Overview => pages::overview(ui, data, now, actions),
            Page::Live => pages::live(ui, data, play, now, actions),
            Page::Matches => pages::matches(ui, data, view, now, actions),
            Page::Match(_) => pages::match_detail(ui, data, view, now, actions),
            Page::Agents => pages::agents(ui, data, view, actions),
            Page::Maps => pages::maps(ui, data, view, actions),
            Page::Weapons => pages::weapons(ui, data, view, actions),
            Page::Progress => pages::progress(ui, data, view, now, actions),
            Page::Insights => pages::all_insights(ui, data, actions),
            Page::Grind => pages::grind_page(ui, data, now, actions),
            Page::Goals => pages::goals(ui, data, goals, view, self.notice.as_deref(), now, actions),
            Page::Compare(_) => pages::compare(ui, data, actions),
            Page::Players => pages::players(ui, data, view, actions),
            Page::Teammates => pages::teammates(ui, data, view, now, actions),
            Page::Player(_) => pages::player(ui, data, actions),
            Page::Card => pages::card(ui, data, view, actions),
            // Drawn on their own, without the menu.
            Page::Welcome | Page::Story => {}
            Page::Settings => {
                let discord = self.discord_status();
                let sample_exit = (self.mode == Mode::Sample).then(|| leave_sample(self.member.is_some()));
                pages::settings(
                    ui,
                    data,
                    sample_exit,
                    &mut self.settings,
                    &self.update,
                    pages::Notes { discord: discord.as_deref(), problem: self.notice.as_deref() },
                    actions,
                );
            }
        }
    }

    /// The footer's one line and what to do about it: sample data first, then a
    /// waiting update.
    fn news(&self) -> Option<(String, &'static str, Action)> {
        let sample = self.mode == Mode::Sample || self.data.profile.data.as_ref().is_some_and(|p| p.meta.is_demo);
        if sample {
            let (button, action) = leave_sample(self.member.is_some());
            return Some(("You're viewing sample data.".into(), button, action));
        }
        match &self.update {
            Update::Available(release) if self.announced().is_none() => Some((
                format!("Version {} is ready to install.", release.version),
                "Install now",
                Action::InstallUpdate,
            )),
            _ => None,
        }
    }
}

impl eframe::App for App {
    fn logic(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        self.tick(ctx);
    }

    fn ui(&mut self, ui: &mut Ui, _: &mut eframe::Frame) {
        self.draw(ui);
    }
}
