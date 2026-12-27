//! Ties state, background work and pages together.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use aventas_core::api::{Api, ApiError, Site};
use aventas_core::auth::PendingSignIn;
use aventas_core::demo::Demo;
use aventas_core::game::{GameEvent, GameWatch, is_running};
use aventas_core::settings::Settings;
use aventas_core::update::{self, Release, UpdateError};
use aventas_core::{SITE, token};
use eframe::egui::{
    self, Align, CentralPanel, CornerRadius, Frame, Key, Layout, Margin, Panel, Role, ScrollArea, Sense, Stroke,
    TextureHandle, Ui, ViewportCommand, WidgetInfo, pos2, vec2,
};

use crate::art::Art;
use crate::format::now_ms;
use crate::pages::{self, SignIn};
use crate::platform::{self, Tray};
use crate::state::{Action, Data, Page, View};
use crate::tasks::{Event, Poster, Tasks};
use crate::theme::{self, GOLD, HOVER, LINE, MUTED, PANEL, RED, SIDEBAR, TEXT};
use crate::widgets::{arrive, focus_ring, quiet, text};

const MATCH_PAGE: usize = 200;
const GAME_POLL: Duration = Duration::from_secs(10);
/// Scores settle on Riot's side shortly after a match; don't refresh too early.
const REFRESH_AFTER_GAME: Duration = Duration::from_secs(90);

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
            Page::Overview => need!(dashboard, |api: Api| Event::Dashboard(api.dashboard())),
            Page::Matches => need!(matches, |api: Api| Event::Matches(api.matches(0, MATCH_PAGE))),
            Page::Match(id) => {
                need!(detail, |api: Api| {
                    let reply = api.match_detail(&id).map(Box::new);
                    Event::Detail(id, reply)
                });
                // For the player's averages.
                need!(dashboard, |api: Api| Event::Dashboard(api.dashboard()));
            }
            Page::Agents => need!(agents, |api: Api| Event::Agents(period, api.agents(period))),
            Page::Maps => need!(maps, |api: Api| Event::Maps(period, api.maps(period))),
            Page::Progress => {
                need!(progress, |api: Api| Event::Progress(period, api.progress(period)));
                need!(analytics, |api: Api| Event::Analytics(period, api.analytics(period)));
                need!(insights, |api: Api| Event::Insights(api.insights()));
            }
            Page::Player(handle) => need!(player, |api: Api| {
                let reply = api.player(&handle).map(Box::new);
                Event::Player(handle, reply)
            }),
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
            Page::Overview => keep!(dashboard),
            Page::Matches => keep!(matches),
            Page::Match(_) => keep!(detail, dashboard),
            Page::Agents => keep!(agents),
            Page::Maps => keep!(maps),
            Page::Progress => keep!(progress, analytics, insights),
            Page::Player(_) => keep!(player),
            Page::Players => self.act(Action::Search),
            Page::Settings => {}
        }
    }

    fn act(&mut self, action: Action) {
        match action {
            Action::Go(page) => {
                self.notice = None;
                match &page {
                    Page::Match(_) => self.data.detail = Default::default(),
                    Page::Player(_) => self.data.player = Default::default(),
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
            Event::Player(handle, reply) if self.view.page == Page::Player(handle.clone()) => {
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
            Event::Game(GameEvent::Started) => {
                self.game_running = true;
                self.refresh_at = None;
            }
            Event::Game(GameEvent::Ended) => {
                self.game_running = false;
                if self.settings.watch_game && self.mode == Mode::Member {
                    self.refresh_at = Some(Instant::now() + REFRESH_AFTER_GAME);
                }
            }
            Event::Quit => self.quit(ctx),
        }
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
        if let Some(due) = self.refresh_at {
            let wait = due.saturating_duration_since(Instant::now());
            if wait.is_zero() {
                self.refresh_at = None;
                self.refresh();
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
        if self.mode == Mode::SignedOut {
            CentralPanel::default().frame(Frame::new().fill(theme::BG)).show(ui, |ui| {
                pages::sign_in(ui, &self.logo, self.sign_in, self.notice.as_deref(), &mut actions);
            });
        } else {
            self.sidebar(ui, &mut actions);
            self.banner(ui, &mut actions);
            CentralPanel::default().frame(Frame::new().fill(theme::BG)).show(ui, |ui| {
                // A salt per page so each one opens at the top.
                ScrollArea::vertical().id_salt(format!("{:?}", self.view.page)).auto_shrink(false).show(ui, |ui| {
                    Frame::new().inner_margin(Margin { left: 32, right: 32, top: 24, bottom: 40 }).show(ui, |ui| {
                        ui.set_max_width(ui.available_width().min(1120.0));
                        ui.multiply_opacity(arrive(ui, &self.view.page, 0.16));
                        self.content(ui, &mut actions);
                    });
                });
            });
        }
        for action in actions {
            self.act(action);
        }
    }

    fn content(&mut self, ui: &mut Ui, actions: &mut Vec<Action>) {
        let now = now_ms();
        let (data, view) = (&self.data, &mut self.view);
        match view.page {
            Page::Overview => pages::overview(ui, data, now, actions),
            Page::Matches => pages::matches(ui, data, view, now, actions),
            Page::Match(_) => pages::match_detail(ui, data, actions),
            Page::Agents => pages::agents(ui, data, view, actions),
            Page::Maps => pages::maps(ui, data, view, actions),
            Page::Progress => pages::progress(ui, data, view, now, actions),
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

    fn sidebar(&self, ui: &mut Ui, actions: &mut Vec<Action>) {
        let frame = Frame::new().fill(SIDEBAR).inner_margin(Margin { left: 12, right: 12, top: 22, bottom: 16 });
        Panel::left("nav").exact_size(200.0).resizable(false).show_separator_line(false).frame(frame).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.add_space(10.0);
                ui.add(egui::Image::new(&self.logo).fit_to_exact_size(vec2(27.0, 18.0)));
                ui.label(text("Companion", theme::semibold(15.0), TEXT));
            });
            ui.add_space(18.0);
            ui.spacing_mut().item_spacing.y = 2.0;
            let current = self.view.page.section();
            for (page, label) in Page::NAV {
                let on = page == current;
                let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 36.0), Sense::click());
                response.widget_info(|| WidgetInfo::selected(Role::Button, true, on, label));
                if on || response.hovered() {
                    ui.painter().rect_filled(rect, theme::RADIUS, if on { HOVER } else { PANEL });
                }
                if on {
                    let mark = egui::Rect::from_min_size(rect.min + vec2(0.0, 9.0), vec2(3.0, 18.0));
                    ui.painter().rect_filled(mark, CornerRadius::same(2), RED);
                }
                let font = if on { theme::medium(14.0) } else { theme::body(14.0) };
                let color = if on || response.hovered() { TEXT } else { MUTED };
                ui.painter().text(
                    pos2(rect.left() + 14.0, rect.center().y),
                    egui::Align2::LEFT_CENTER,
                    label,
                    font,
                    color,
                );
                focus_ring(ui, &response);
                if response.clicked() {
                    actions.push(Action::Go(page));
                }
                response.on_hover_cursor(egui::CursorIcon::PointingHand);
            }
            if self.game_running {
                ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
                    ui.horizontal(|ui| {
                        ui.add_space(14.0);
                        let (rect, _) = ui.allocate_exact_size(vec2(8.0, 8.0), Sense::hover());
                        ui.painter().circle_filled(rect.center(), 4.0, GOLD);
                        ui.label(text("VALORANT is running", theme::body(13.0), MUTED));
                    });
                });
            }
        });
    }

    /// One line above the page: sample data first, then a waiting update.
    fn banner(&self, ui: &mut Ui, actions: &mut Vec<Action>) {
        let sample = self.mode == Mode::Sample || self.data.profile.data.as_ref().is_some_and(|p| p.meta.is_demo);
        let update = match &self.update {
            Update::Available(release) => Some(release),
            _ => None,
        };
        if !sample && update.is_none() {
            return;
        }
        let frame = Frame::new().fill(PANEL).inner_margin(Margin::symmetric(32, 4)).stroke(Stroke::new(1.0, LINE));
        Panel::top("banner").show_separator_line(false).frame(frame).show(ui, |ui| {
            ui.horizontal(|ui| {
                let (label, button, action) = match update {
                    Some(release) if !sample => (
                        format!("Version {} is ready to install.", release.version),
                        "Update and restart",
                        Action::InstallUpdate,
                    ),
                    _ => {
                        let (button, action) = leave_sample(self.member.is_some());
                        ("You're viewing sample data, not your own matches.".to_owned(), button, action)
                    }
                };
                ui.label(text(label, theme::body(13.0), TEXT));
                if quiet(ui, button).clicked() {
                    actions.push(action);
                }
            });
        });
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
