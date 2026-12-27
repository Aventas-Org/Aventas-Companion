//! Ties state, background work and pages together.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use aventas_core::api::{Api, ApiError, Site};
use aventas_core::auth::PendingSignIn;
use aventas_core::demo::Demo;
use aventas_core::game::{GameEvent, GameWatch, is_running};
use aventas_core::goals::{Goal, Kind};
use aventas_core::model::Match;
use aventas_core::recap::Recap;
use aventas_core::settings::Settings;
use aventas_core::update::{self, Release, UpdateError};
use aventas_core::{SITE, token};
use eframe::egui::{self, CentralPanel, Frame, Key, ScrollArea, TextureHandle, Ui, UiBuilder, ViewportCommand, vec2};

use crate::art::Art;
use crate::chrome;
use crate::format::now_ms;
use crate::pages::{self, SignIn};
use crate::platform::{self, Tray};
use crate::state::{Action, Data, Page, Play, View};
use crate::tasks::{Event, Poster, Tasks};
use crate::theme::{self, TEXT};
use crate::widgets::{PAGE_TOP, arrive, quiet, text};

const MATCH_PAGE: usize = 200;
/// Lines get hard to follow past this; wider windows centre the page.
const PAGE_WIDTH: f32 = 1240.0;
const GAME_POLL: Duration = Duration::from_secs(10);
/// Scores settle on Riot's side shortly after a match; don't refresh too early.
const REFRESH_AFTER_GAME: Duration = Duration::from_secs(90);
/// If the session's matches aren't there yet, look again this often...
const RECAP_RETRY: Duration = Duration::from_secs(180);
/// ...this many times in all.
const RECAP_TRIES: u32 = 4;
/// How often the open Live page looks for matches that have ended.
const LIVE_REFRESH: Duration = Duration::from_secs(180);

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
    quitting: bool,
}

fn load_logo(ctx: &egui::Context) -> TextureHandle {
    let image = image::load_from_memory(include_bytes!("../assets/monogram.png"))
        .expect("bundled logo is a valid PNG")
        .to_rgba8();
    let size = [image.width() as usize, image.height() as usize];
    ctx.load_texture("logo", egui::ColorImage::from_rgba_unmultiplied(size, &image), egui::TextureOptions::LINEAR)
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
            logo: load_logo(ctx),
            tray: None,
            game_running: false,
            refresh_at: None,
            session_start: None,
            recap_tries: 0,
            played_since: None,
            live_at: None,
            sample_goals: sample_goals(),
            quitting: false,
        }
    }

    /// The real app. `inbox` delivers links from later launches.
    pub fn launch(ctx: &egui::Context, inbox: Option<platform::Inbox>) -> Self {
        let session = token::load();
        let mode = if session.is_some() { Mode::Member } else { Mode::SignedOut };
        let mut app = Self::with_api(ctx, Api::new(Site::new(site(), session)), mode);
        app.tasks = Tasks::new(ctx.clone(), false);
        app.settings_path = aventas_core::settings::default_path();
        if let Some(path) = &app.settings_path {
            app.settings = Settings::load(path);
        }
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
        if app.settings.check_updates && update::enabled() {
            app.check_for_update();
        }
        app
    }

    pub fn go(&mut self, page: Page) {
        self.act(Action::Go(page));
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
    }

    fn signed_out(&mut self) {
        token::clear();
        self.switch_identity(Mode::SignedOut, Api::new(Site::new(site(), None)));
    }

    fn goals_mut(&mut self) -> &mut Vec<Goal> {
        if self.mode == Mode::Sample { &mut self.sample_goals } else { &mut self.settings.goals }
    }

    fn save_goals(&mut self) {
        if self.mode == Mode::Member
            && let Some(path) = &self.settings_path
            && self.settings.save(path).is_err()
        {
            self.notice = Some("Windows didn't let Companion save that goal.".into());
        }
    }

    fn check_for_update(&mut self) {
        self.update = Update::Checking;
        self.tasks.run_detached(|| Event::UpdateChecked(update::check()));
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
        match self.view.page.clone() {
            Page::Overview => {
                need!(dashboard, |api: Api| Event::Dashboard(api.dashboard()));
                // For rank over time.
                need!(progress, |api: Api| Event::Progress(period, api.progress(period)));
            }
            Page::Goals => {
                need!(matches, |api: Api| Event::Matches(api.matches(0, MATCH_PAGE)));
                need!(dashboard, |api: Api| Event::Dashboard(api.dashboard()));
            }
            Page::Matches | Page::Live => need!(matches, |api: Api| Event::Matches(api.matches(0, MATCH_PAGE))),
            Page::Match(id) => {
                need!(detail, |api: Api| {
                    let reply = api.match_detail(&id).map(Box::new);
                    Event::Detail(id, reply)
                });
                // For the list beside it, then the player's averages.
                need!(matches, |api: Api| Event::Matches(api.matches(0, MATCH_PAGE)));
                need!(dashboard, |api: Api| Event::Dashboard(api.dashboard()));
            }
            Page::Agents => need!(agents, |api: Api| Event::Agents(period, api.agents(period))),
            Page::Maps => need!(maps, |api: Api| Event::Maps(period, api.maps(period))),
            Page::Progress => {
                need!(progress, |api: Api| Event::Progress(period, api.progress(period)));
                need!(analytics, |api: Api| Event::Analytics(period, api.analytics(period)));
                need!(insights, |api: Api| Event::Insights(api.insights()));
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
            Page::Players | Page::Settings => {}
        }
    }

    /// Refetches this page's data; other pages reload when next opened.
    fn refresh(&mut self) {
        let mut old = std::mem::take(&mut self.data);
        // Keep what is on screen until its replacement arrives.
        macro_rules! keep {
            ($($slot:ident),*) => {{ $( self.data.$slot.data = old.$slot.data.take(); )* }};
        }
        self.load_page();
        keep!(profile);
        match self.view.page {
            Page::Overview => keep!(dashboard, progress),
            Page::Matches | Page::Live => keep!(matches),
            Page::Match(_) => keep!(detail, matches, dashboard),
            Page::Agents => keep!(agents),
            Page::Maps => keep!(maps),
            Page::Progress => keep!(progress, analytics, insights),
            Page::Goals => keep!(matches, dashboard),
            Page::Player(_) => keep!(player),
            Page::Compare(_) => keep!(player, dashboard),
            Page::Players => self.act(Action::Search),
            Page::Settings => {}
        }
    }

    fn act(&mut self, action: Action) {
        match action {
            Action::Go(page) => {
                self.notice = None;
                // Moving between a profile and its comparison keeps the player.
                let shown = match &self.view.page {
                    Page::Player(handle) | Page::Compare(handle) => Some(handle.clone()),
                    _ => None,
                };
                match &page {
                    Page::Player(handle) | Page::Compare(handle) if shown.as_ref() == Some(handle) => {}
                    Page::Match(_) => self.data.detail = Default::default(),
                    Page::Player(_) | Page::Compare(_) => self.data.player = Default::default(),
                    _ => {}
                }
                self.view.page = page;
            }
            Action::Refresh => self.refresh(),
            Action::SetPeriod(period) => {
                self.view.period = period;
                self.data.agents = Default::default();
                self.data.maps = Default::default();
                self.data.progress = Default::default();
                self.data.analytics = Default::default();
            }
            Action::ShowWholeClimb(whole) => self.view.whole_climb = whole,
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
                std::thread::spawn(move || api.logout());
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
                let saved = self.settings_path.as_ref().is_none_or(|path| self.settings.save(path).is_ok());
                let startup =
                    self.settings_path.is_none() || platform::set_start_with_windows(self.settings.start_with_windows);
                self.notice = (!saved || !startup).then(|| "Windows didn't let Companion save that setting.".into());
            }
            Action::CheckForUpdate => self.check_for_update(),
            Action::InstallUpdate => {
                if let Some(release) = self.release.clone() {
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
            Event::Progress(period, reply) if period == self.view.period => store!(progress, reply),
            Event::Analytics(period, reply) if period == self.view.period => store!(analytics, reply),
            Event::Insights(reply) => store!(insights, reply),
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
                if !kept && cfg!(windows) {
                    self.view.page = Page::Settings;
                    self.notice =
                        Some("Windows couldn't store your sign-in, so you'll need to sign in again next time.".into());
                }
            }
            Event::SignedIn(Err(error)) => {
                self.sign_in = SignIn::Idle;
                self.pending = None;
                self.notice = Some(error.to_string());
            }
            Event::UpdateChecked(Ok(Some(release))) => {
                self.release = Some(release.clone());
                self.update = Update::Available(release);
            }
            Event::UpdateChecked(Ok(None)) => self.update = Update::Latest,
            Event::UpdateChecked(Err(error)) => self.update = Update::Failed(None, error),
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
        let mut actions = Vec::new();
        if ui.input(|i| i.key_pressed(Key::F5)) && self.mode != Mode::SignedOut {
            actions.push(Action::Refresh);
        }
        if matches!(self.view.page, Page::Match(_)) && ui.input(|i| i.key_pressed(Key::Escape)) {
            actions.push(Action::Go(Page::Matches));
        }
        chrome::resize_edges(ui);
        if self.mode == Mode::SignedOut {
            CentralPanel::default().frame(Frame::new().fill(theme::BG)).show(ui, |ui| {
                pages::sign_in(ui, &self.logo, self.sign_in, self.notice.as_deref(), &mut actions);
            });
            chrome::strip(ui, 0.0, 0.0, None, false, |_| {});
        } else {
            CentralPanel::default().frame(Frame::new().fill(theme::BG)).show(ui, |ui| self.pages(ui, &mut actions));
        }
        for action in actions {
            self.act(action);
        }
    }

    /// The page, with an open match beside it, under the rail and the strip.
    fn pages(&mut self, ui: &mut Ui, actions: &mut Vec<Action>) {
        let full = ui.max_rect();
        let open = matches!(self.view.page, Page::Match(_));
        let beside = if open { (full.width() * 0.34).clamp(364.0, 480.0) } else { 0.0 };
        chrome::rail(ui, &self.logo, &self.view.page.section(), self.game_running, actions);

        let main = full.with_max_x(full.right() - beside);
        let list = &mut ui.new_child(UiBuilder::new().max_rect(main).id_salt("page"));
        list.set_clip_rect(main);
        // A salt per page so each one opens at the top. A match keeps the
        // place in the list it was opened from.
        let place = if open { Page::Matches } else { self.view.page.clone() };
        let scrolled = ScrollArea::vertical().id_salt(format!("{place:?}")).auto_shrink(false).show(list, |ui| {
            let left = chrome::RAIL + 40.0;
            let spare = ((main.width() - left - 32.0 - PAGE_WIDTH) / 2.0).max(0.0);
            let mut page = ui.available_rect_before_wrap();
            page.min += vec2(left + spare, PAGE_TOP);
            page.max.x -= 32.0 + spare;
            ui.scope_builder(UiBuilder::new().max_rect(page), |ui| {
                ui.multiply_opacity(arrive(ui, &place, 0.16));
                self.content(ui, actions);
            });
            ui.add_space(40.0);
        });
        let cover = |offset: f32| (offset / 48.0).clamp(0.0, 1.0);
        let beside = open.then(|| {
            let pane = full.with_min_x(main.right());
            let offset = pages::match_detail(ui, pane, &self.data, &self.view.page, actions);
            chrome::Beside { width: beside, cover: cover(offset) }
        });
        let page = cover(scrolled.state.clamped_offset().y);
        let closed = chrome::strip(ui, chrome::RAIL, page, beside, self.game_running, |ui| self.banner(ui, actions));
        if closed {
            actions.push(Action::Go(Page::Matches));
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
            Page::Overview => pages::overview(ui, data, view, now, actions),
            Page::Live => pages::live(ui, data, play, now, actions),
            Page::Matches | Page::Match(_) => pages::matches(ui, data, view, now, actions),
            Page::Agents => pages::agents(ui, data, view, actions),
            Page::Maps => pages::maps(ui, data, view, actions),
            Page::Progress => pages::progress(ui, data, view, now, actions),
            Page::Goals => pages::goals(ui, data, goals, view, self.notice.as_deref(), now, actions),
            Page::Compare(_) => pages::compare(ui, data, actions),
            Page::Players => pages::players(ui, data, view, actions),
            Page::Player(_) => pages::player(ui, data, actions),
            Page::Settings => {
                let sample_exit = (self.mode == Mode::Sample).then(|| leave_sample(self.member.is_some()));
                pages::settings(
                    ui,
                    data,
                    sample_exit,
                    &mut self.settings,
                    &self.update,
                    self.notice.as_deref(),
                    actions,
                );
            }
        }
    }

    /// One line in the strip: sample data first, then a waiting update.
    fn banner(&self, ui: &mut Ui, actions: &mut Vec<Action>) {
        let sample = self.mode == Mode::Sample || self.data.profile.data.as_ref().is_some_and(|p| p.meta.is_demo);
        let update = match &self.update {
            Update::Available(release) => Some(release),
            _ => None,
        };
        if !sample && update.is_none() {
            return;
        }
        let (label, button, action) = match update {
            Some(release) if !sample => (
                format!("Version {} is ready to install.", release.version),
                "Update and restart",
                Action::InstallUpdate,
            ),
            _ => {
                let (button, action) = leave_sample(self.member.is_some());
                ("You're viewing sample data.".to_owned(), button, action)
            }
        };
        ui.label(text(label, theme::body(13.0), TEXT));
        if quiet(ui, button).clicked() {
            actions.push(action);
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
