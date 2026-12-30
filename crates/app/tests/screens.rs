//! Drives the real window contents over the bundled API responses.
//!
//! `AVENTAS_SHOTS=dir cargo test -p aventas-companion --test screens` also
//! writes a picture of every screen, which needs a GPU or software Vulkan.
//! Add `AVENTAS_ART=cachedir` to include game art, which is downloaded.

use aventas_companion::app::{App, Mode};
use aventas_companion::art::Art;
use aventas_companion::pages::Reel;
use aventas_companion::share::{self, Card, Studio, Subject};
use aventas_companion::state::{Page, Replay, Telling};
use aventas_companion::{recap, theme, update_window};
use aventas_core::api::{Api, ApiError, Reply, Transport};
use aventas_core::demo::{Demo, EmptyMember};
use aventas_core::game::GameEvent;
use aventas_core::model::MatchResult;
use aventas_core::recap::{Recap, Span};
use aventas_core::update::{Release, UpdateError};
use eframe::egui::UiBuilder;
use eframe::egui::accesskit::Toggled;
use egui_kittest::{
    Harness,
    kittest::{NodeT, Queryable},
};

struct Status(u16);
impl Transport for Status {
    fn send(&self, _: &str, _: Option<&serde_json::Value>) -> Result<Reply, ApiError> {
        if self.0 == 0 { Err(ApiError::Offline) } else { Ok(Reply { status: self.0, body: "{}".into() }) }
    }
}

/// `AVENTAS_SCALE=2` takes the pictures at twice the size.
fn scale() -> f32 {
    std::env::var("AVENTAS_SCALE").ok().and_then(|s| s.parse().ok()).unwrap_or(1.0)
}

type Window = Harness<'static, Option<App>>;

fn open(transport: impl Transport + 'static, mode: Mode, size: [f32; 2]) -> Window {
    let api = Api::new(transport);
    let mut window =
        Harness::builder().with_pixels_per_point(scale()).with_size(size).with_max_steps(64).build_ui_state(
            move |ui, slot: &mut Option<App>| {
                let app = slot.get_or_insert_with(|| {
                    if let Some(dir) = std::env::var_os("AVENTAS_ART") {
                        Art::install(ui.ctx(), dir.into());
                    }
                    App::with_api(ui.ctx(), api.clone(), mode)
                });
                app.tick(ui.ctx());
                // The harness leaves a margin that the real window doesn't have.
                let window = ui.ctx().content_rect();
                let ui = &mut ui.new_child(UiBuilder::new().max_rect(window));
                ui.set_clip_rect(window);
                app.draw(ui);
            },
            None,
        );
    window.run_steps(4);
    window
}

fn sample() -> Window {
    open(Demo::default(), Mode::Sample, [1240.0, 800.0])
}

fn app(window: &mut Window) -> &mut App {
    window.state_mut().as_mut().expect("the first frame creates the app")
}

fn go(window: &mut Window, page: Page) {
    app(window).go(page);
    window.run_steps(4);
}

fn shoot<T>(window: &mut Harness<'static, T>, name: &str) {
    if let Some(dir) = std::env::var_os("AVENTAS_SHOTS") {
        // Pictures are found in steps: the index first, then each file.
        while let Some(art) = window.ctx.data(|d| d.get_temp::<Art>(eframe::egui::Id::NULL)) {
            window.run_steps(2);
            if art.settled() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        std::thread::sleep(std::time::Duration::from_millis(250));
        window.run_steps(2);
        window
            .render()
            .expect("a graphics adapter")
            .save(std::path::Path::new(&dir).join(format!("{name}.png")))
            .expect("a writable AVENTAS_SHOTS folder");
    }
}

#[test]
fn the_menu_reaches_every_page() {
    let mut window = sample();
    window.get_by_label("Where you win most");
    for (page, label) in Page::NAV {
        window.get_all_by_label(label).next().unwrap().click();
        window.run_steps(4);
        assert_eq!(app(&mut window).page(), &page);
        shoot(&mut window, &label.to_lowercase());
        for (tab, name) in page.tabs() {
            assert_eq!(tab.section(), page, "{name} belongs to {label}");
            if tab != app(&mut window).page() {
                window.get_by_label(name).click();
                window.run_steps(4);
            }
            assert_eq!(app(&mut window).page(), tab);
            shoot(&mut window, &name.to_lowercase().replace(' ', "-"));
        }
    }
}

/// Words that slid about under the pointer read as lag, so nothing may move
/// because the pointer does.
#[test]
fn the_page_holds_still_under_the_pointer() {
    let mut window = sample();
    window.ctx.all_styles_mut(|style| style.animation_time = 0.1);
    for page in [Page::Overview, Page::Matches, Page::Agents, Page::Maps, Page::Weapons, Page::Grind] {
        go(&mut window, page.clone());
        window.run_steps(60);
        let places =
            |window: &Window| -> Vec<_> { window.query_all_by_label_contains("").map(|node| node.rect()).collect() };
        let before = places(&window);
        for at in [[200.0, 300.0], [1000.0, 300.0], [600.0, 700.0]] {
            window.hover_at(at.into());
            window.run_steps(30);
            assert_eq!(places(&window), before, "{page:?} moved");
        }
        // Pictures fade in by the clock on the wall.
        for _ in 0..200 {
            if !window.ctx.has_requested_repaint() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
            window.run_steps(1);
        }
        assert!(!window.ctx.has_requested_repaint(), "{page:?} keeps redrawing: {:?}", window.ctx.repaint_causes());
    }
}

/// Everything on the overview, including what usually needs scrolling.
#[test]
fn the_overview_leads_to_what_is_won_most() {
    let mut window = open(Demo::default(), Mode::Sample, [1240.0, 1200.0]);
    shoot(&mut window, "overview-tall");
    window.get_by_label_contains("Raze: 83% won").click();
    window.run_steps(4);
    assert_eq!(app(&mut window).page(), &Page::Agents);
    window.get_by_label("Raze");
}

#[test]
fn a_match_opens_on_a_page_of_its_own() {
    let mut window = open(Demo::default(), Mode::Sample, [1240.0, 2200.0]);
    go(&mut window, Page::Matches);
    window.get_all_by_label_contains("Match Win on Bind as Jett").next().unwrap().click();
    window.run_steps(4);
    let first = app(&mut window).page().clone();
    assert!(matches!(first, Page::Match(_)));
    for stat in ["Kills: 21", "Deaths: 14", "Assists: 5"] {
        window.get_by_label(stat);
    }
    assert!(window.query_by_label("Rounds and scoreboard").is_none(), "nothing is missing from a full match");
    window.get_by_label_contains("Kills per death: 1.50, your average is 1.19");
    assert!(window.query_by_label("Losses").is_none(), "the list makes way for the match");
    assert!(window.query_by_label("Newer match").is_none(), "this is the latest one");
    shoot(&mut window, "match-tall");

    window.get_by_label("Older match").click();
    window.run_steps(4);
    let second = app(&mut window).page().clone();
    assert!(matches!(second, Page::Match(_)) && second != first);
    window.get_by_label("Newer match").click();
    window.run_steps(4);
    assert_eq!(app(&mut window).page(), &first);

    window.get_by_label("Your other matches on Bind");
    window.get_all_by_label_contains("Match Loss on Bind").next().unwrap().click();
    window.run_steps(4);
    let third = app(&mut window).page().clone();
    assert!(matches!(third, Page::Match(_)) && third != first);
    window.get_by_label("Back to matches").click();
    window.run_steps(4);
    assert_eq!(app(&mut window).page(), &Page::Matches);

    go(&mut window, first);
    window.key_press(eframe::egui::Key::Escape);
    window.run_steps(4);
    assert_eq!(app(&mut window).page(), &Page::Matches);
}

#[test]
fn going_back_keeps_the_place_in_the_list() {
    let mut window = sample();
    go(&mut window, Page::Matches);
    window.event(eframe::egui::Event::PointerMoved(eframe::egui::pos2(700.0, 500.0)));
    window.event(eframe::egui::Event::MouseWheel {
        unit: eframe::egui::MouseWheelUnit::Point,
        delta: eframe::egui::vec2(0.0, -600.0),
        phase: eframe::egui::TouchPhase::Move,
        source: eframe::egui::MouseWheelSource::Wheel,
        modifiers: Default::default(),
    });
    window.run_steps(30);
    let top = |window: &Window| window.get_by_label("Losses").rect().top();
    let left_at = top(&window);
    assert!(left_at < 0.0, "the list scrolled");
    go(&mut window, latest_match());
    assert!(window.get_by_label("Back to matches").rect().top() > 0.0, "a match opens at the top");
    shoot(&mut window, "match");
    window.key_press(eframe::egui::Key::Escape);
    window.run_steps(4);
    assert_eq!(top(&window), left_at);
}

#[test]
fn progress_charts_the_climb_and_every_match() {
    let mut window = open(Demo::default(), Mode::Sample, [1240.0, 2000.0]);
    go(&mut window, Page::Progress);
    window.get_by_label("Rank history from Diamond 1 to Diamond 2");
    shoot(&mut window, "progress-tall");
    assert!(window.query_by_label("Personal bests").is_none(), "only on request");
    window.get_by_label("Show personal bests, times of day and last week").click();
    window.run_steps(4);
    window.get_by_label("Personal bests");
    window.get_by_label("By time of day");
    window.get_by_label("Share last week");
    shoot(&mut window, "progress-all");
    window.get_by_label("Everything").click();
    window.run_steps(4);
    window.get_by_label("Rank history from Silver 1 to Diamond 2");
    shoot(&mut window, "progress-everything");
    window.get_by_label_contains("+17 RR on Bind as Jett").click();
    window.run_steps(4);
    assert!(matches!(app(&mut window).page(), Page::Match(_)));
}

#[test]
fn a_wide_window_keeps_the_page_together() {
    let mut window = open(Demo::default(), Mode::Sample, [1920.0, 1080.0]);
    shoot(&mut window, "wide");
    window.event(eframe::egui::Event::PointerMoved(eframe::egui::pos2(900.0, 700.0)));
    window.event(eframe::egui::Event::MouseWheel {
        unit: eframe::egui::MouseWheelUnit::Point,
        delta: eframe::egui::vec2(0.0, -240.0),
        phase: eframe::egui::TouchPhase::Move,
        source: eframe::egui::MouseWheelSource::Wheel,
        modifiers: Default::default(),
    });
    window.run_steps(30);
    assert!(window.get_by_label("Last matches").rect().top() < 480.0, "the page scrolls");
    shoot(&mut window, "wide-scrolled");
}

#[test]
fn a_match_fits_small_and_full_screens() {
    for (size, name) in [([1000.0, 640.0], "small-match"), ([1920.0, 1080.0], "wide-match")] {
        let mut window = open(Demo::default(), Mode::Sample, size);
        go(&mut window, latest_match());
        assert!(window.get_by_label("Assists: 5").rect().right() <= size[0]);
        shoot(&mut window, name);
    }
}

#[test]
fn losses_filter_hides_wins() {
    let mut window = sample();
    go(&mut window, Page::Matches);
    window.get_by_label("Losses").click();
    window.run_steps(4);
    assert!(window.query_all_by_label_contains("Match Win").next().is_none());
    assert!(window.query_all_by_label_contains("Match Loss").next().is_some());
    window.get_by_label("Clear filters").click();
    window.run_steps(4);
    assert!(window.query_all_by_label_contains("Match Win").next().is_some());
}

#[test]
fn player_search_opens_a_public_profile() {
    let mut window = sample();
    go(&mut window, Page::Players);
    window.get_by_role(eframe::egui::Role::TextInput).focus();
    window.run_steps(2);
    window.get_by_role(eframe::egui::Role::TextInput).type_text("Nova");
    window.run_steps(2);
    window.get_by_label("Search").click();
    window.run_steps(4);
    shoot(&mut window, "player-found");
    window.get_by_label_contains("Player Nova#AVNT").click();
    window.run_steps(4);
    window.get_by_label("Top maps");
    shoot(&mut window, "player");
    window.get_by_label("Back to search").click();
    window.run_steps(4);
    assert_eq!(app(&mut window).page(), &Page::Players);
}

#[test]
fn a_profile_can_be_compared_with_mine() {
    let mut window = sample();
    let ember = Api::new(Demo::default()).search_players("ember").unwrap().players[0].handle.clone();
    go(&mut window, Page::Player(ember.clone()));
    window.get_by_label("Compare with me").click();
    window.run_steps(4);
    assert_eq!(app(&mut window).page(), &Page::Compare(ember.clone()));
    window.get_by_label_contains("Kills per death: you 1.19, Ember");
    shoot(&mut window, "compare");
    window.get_by_label("Back to profile").click();
    window.run_steps(4);
    assert_eq!(app(&mut window).page(), &Page::Player(ember));
}

#[test]
fn goals_can_be_set_and_removed() {
    let mut window = open(Demo::default(), Mode::Sample, [1240.0, 900.0]);
    go(&mut window, Page::Goals);
    window.get_by_label("Reach Ascendant 1");
    shoot(&mut window, "goals");
    window.get_by_label("Set goal").click();
    window.run_steps(4);
    window.get_by_label("65% win rate");
    for _ in 0..3 {
        window.get_all_by_label("Remove").next().unwrap().click();
        window.run_steps(4);
    }
    window.get_by_label("Set your first goal");
}

#[test]
fn live_follows_the_session_and_never_the_opponents() {
    let mut window = sample();
    go(&mut window, Page::Live);
    window.get_by_label("Your last session");
    window.get_by_label("RR change: +32");
    window.get_by_label_contains("doesn't let apps look up your opponents");
    shoot(&mut window, "live");

    let mut member = open(Demo::default(), Mode::Member, [1000.0, 640.0]);
    go(&mut member, Page::Live);
    member.get_by_label("VALORANT isn't open");
    app(&mut member).game(GameEvent::Started);
    member.run_steps(4);
    member.get_by_label("VALORANT is open");
    member.get_by_label_contains("No finished matches yet");
    shoot(&mut member, "small-live-running");
}

#[test]
fn the_recap_fits_its_window() {
    let games = Api::new(Demo::default()).matches(0, 200).unwrap().matches;
    let week = Recap::week(&games, games[12].played_at, games[0].played_at + 1).unwrap();
    let mut window = recap_window(week);
    window.get_by_label_contains("Last week: ");
    window.get_by_label_contains("Best agent ");
    let button = window.get_by_label("See matches").rect();
    assert!(button.bottom() <= recap::SIZE[1] - 8.0, "{button:?}");
    shoot(&mut window, "recap-week");

    let mut window = recap_window(Recap::example());
    window.get_by_label("3 won, 0 lost");
    window.get_by_label("+32 RR");
    let button = window.get_by_label("See matches").rect();
    assert!(button.bottom() <= recap::SIZE[1] - 8.0, "{button:?}");
    shoot(&mut window, "recap");
    window.get_by_label("See matches").click();
    window.run_steps(2);
    assert_eq!(*window.state(), Some(recap::Choice::Matches));
}

fn recap_window(shown: Recap) -> Harness<'static, Option<recap::Choice>> {
    let mut window = Harness::builder().with_pixels_per_point(scale()).with_size(recap::SIZE).build_ui_state(
        move |ui, choice: &mut Option<recap::Choice>| {
            if choice.is_none() {
                aventas_companion::theme::install(ui.ctx());
                if let Some(dir) = std::env::var_os("AVENTAS_ART")
                    && ui.ctx().data(|d| d.get_temp::<Art>(eframe::egui::Id::NULL)).is_none()
                {
                    Art::install(ui.ctx(), dir.into());
                }
            }
            *choice = recap::draw(ui, &shown).or(*choice);
        },
        None,
    );
    window.run_steps(4);
    window
}

#[test]
fn the_grind_shows_level_missions_and_badges() {
    let mut window = open(Demo::default(), Mode::Sample, [1240.0, 1500.0]);
    go(&mut window, Page::Grind);
    window.get_by_label_contains(" XP to level ");
    window.get_by_label("This week's missions");
    window.get_by_label_contains("Heater: ");
    window.get_by_label_contains("Regular: ");
    shoot(&mut window, "grind-tall");
}

/// Serves matches one short page at a time.
struct Slow(Demo);
impl Transport for Slow {
    fn send(&self, path: &str, body: Option<&serde_json::Value>) -> Result<Reply, ApiError> {
        let mut reply = self.0.send(path, body)?;
        if let Some((_, offset)) = path.split_once("matches?").and_then(|(_, query)| query.split_once("offset=")) {
            let mut page: serde_json::Value = serde_json::from_str(&reply.body).expect("sample data");
            let start: usize = offset.parse().expect("an offset");
            let games = page["matches"].as_array().expect("matches").iter().skip(start).take(15).cloned().collect();
            page["matches"] = games;
            page["offset"] = start.into();
            reply.body = page.to_string();
        }
        Ok(reply)
    }
}

#[test]
fn the_level_waits_for_every_match() {
    fn level(transport: impl Transport + 'static) -> String {
        let mut window = open(transport, Mode::Sample, [1240.0, 800.0]);
        go(&mut window, Page::Grind);
        window.run_steps(8);
        window.get_by_label_contains(" XP to level ").accesskit_node().value().expect("a label")
    }
    assert_eq!(level(Slow(Demo::default())), level(Demo::default()));
}

#[test]
fn every_insight_is_listed() {
    let mut window = open(Demo::default(), Mode::Sample, [1240.0, 2500.0]);
    go(&mut window, Page::Progress);
    window.get_by_label("All insights").click();
    window.run_steps(4);
    assert_eq!(app(&mut window).page(), &Page::Insights);
    for insight in Api::new(Demo::default()).insights().unwrap().insights {
        window.get_by_label(&insight.title);
    }
    shoot(&mut window, "insights");

    let mut window = open(EmptyMember, Mode::Member, [1240.0, 800.0]);
    go(&mut window, Page::Insights);
    window.get_by_label("No insights yet");
}

/// The sample transport under a member's session, as after a real game.
#[test]
fn a_finished_session_waits_for_its_matches() {
    let mut window = open(Demo::default(), Mode::Member, [1240.0, 800.0]);
    let app = app(&mut window);
    let start = aventas_companion::format::now_ms();
    app.session_ended(start - 3 * 3_600_000);
    assert!(app.recap_from(&[]).is_none(), "nothing to show yet");
    let games = Api::new(Demo::default()).matches(0, 50).unwrap().matches;
    assert!(app.recap_from(&games).is_none(), "older matches aren't part of the session");
    app.session_ended(games[1].played_at);
    assert_eq!(app.recap_from(&games).unwrap().results.len(), 2);
    assert!(app.recap_from(&games).is_none(), "a session is only summed up once");
}

#[test]
fn a_new_member_sees_no_invented_rank() {
    let mut window = open(EmptyMember, Mode::Member, [1240.0, 800.0]);
    window.get_by_label("No matches yet");
    assert!(window.query_by_label_contains("Iron").is_none());
    shoot(&mut window, "empty");
    go(&mut window, Page::Live);
    window.get_by_label("Start the game and this page follows your session.");
    for page in [Page::Matches, Page::Agents, Page::Maps, Page::Progress, Page::Grind, Page::Goals] {
        go(&mut window, page);
        window.get_by_label("No matches yet");
    }
}

#[test]
fn failures_say_what_to_do() {
    let mut window = open(Status(404), Mode::Member, [1240.0, 800.0]);
    window.get_by_label("Companion isn't open yet");
    shoot(&mut window, "not-open");
    window.get_by_label("View sample data").click();
    window.run_steps(4);
    assert_eq!(app(&mut window).mode(), Mode::Sample);
    window.get_by_label("Back to my account").click();
    window.run_steps(4);
    assert_eq!(app(&mut window).mode(), Mode::Member);

    open(Status(0), Mode::Member, [1240.0, 800.0]).get_by_label("You're offline");
}

#[test]
fn an_expired_session_returns_to_sign_in() {
    let mut window = open(Status(401), Mode::Member, [1240.0, 800.0]);
    assert_eq!(app(&mut window).mode(), Mode::SignedOut);
    window.get_by_label_contains("sign-in has expired");
}

#[test]
fn sign_in_waits_for_the_browser_and_can_be_cancelled() {
    let mut window = open(Status(500), Mode::SignedOut, [1240.0, 800.0]);
    shoot(&mut window, "sign-in");
    window.get_by_label("Sign in with browser").click();
    window.run_steps(4);
    window.get_by_label("Open the page again");
    window.get_by_label_contains("choose Open Aventas Companion");
    shoot(&mut window, "sign-in-waiting");
    app(&mut window).accept_link(&format!("aventas://auth?code={}&state=forged", "a".repeat(64)));
    window.run_steps(4);
    window.get_by_label_contains("started somewhere else");
    window.get_by_label("Cancel").click();
    window.run_steps(4);
    window.get_by_label("Sign in with browser");
}

#[test]
fn fits_the_smallest_window() {
    let mut window = open(Demo::default(), Mode::Sample, [1000.0, 640.0]);
    let tabs = Page::NAV.into_iter().flat_map(|(page, label)| match page.tabs() {
        [] => vec![(page, label)],
        tabs => tabs.to_vec(),
    });
    for (page, label) in tabs {
        go(&mut window, page);
        for node in window.query_all_by_label_contains("") {
            let rect = node.rect();
            assert!(rect.right() <= 1000.0, "{label}: {node:?} runs off the window at {rect:?}");
        }
        shoot(&mut window, &format!("small-{}", label.to_lowercase().replace(' ', "-")));
    }
    go(&mut window, Page::Insights);
    for node in window.query_all_by_label_contains("") {
        assert!(node.rect().right() <= 1000.0, "{node:?} runs off the window");
    }
    shoot(&mut window, "small-insights");
    go(&mut window, latest_match());
    for node in window.query_all_by_label_contains("") {
        assert!(node.rect().right() <= 1000.0, "{node:?} runs off the window");
    }
    shoot(&mut window, "small-match");
}

/// Scrolls the open match by `points`.
fn scroll_match(window: &mut Window, points: f32) {
    let at = window.ctx.content_rect().right_center() - eframe::egui::vec2(120.0, 0.0);
    window.event(eframe::egui::Event::PointerMoved(at));
    window.event(eframe::egui::Event::MouseWheel {
        unit: eframe::egui::MouseWheelUnit::Point,
        delta: eframe::egui::vec2(0.0, -points),
        phase: eframe::egui::TouchPhase::Move,
        source: eframe::egui::MouseWheelSource::Wheel,
        modifiers: Default::default(),
    });
    window.run_steps(30);
}

fn latest_match() -> Page {
    Page::Match(Api::new(Demo::default()).matches(0, 1).expect("sample data").matches.remove(0).id)
}

#[test]
fn pro_members_see_why_a_match_scored_as_it_did() {
    let mut window = open(Demo::default(), Mode::Sample, [1240.0, 1200.0]);
    window.get_by_label("Entry Fragger, Heater badge");
    go(&mut window, latest_match());
    window.get_by_label("Match review");
    window.get_by_label("Aventas Score");
    window.get_by_label_contains("Next game: ");
    assert!(window.query_by_label("See why with Aventas Pro").is_none());
    scroll_match(&mut window, 300.0);
    shoot(&mut window, "review-pro");
}

/// The sample player's matches on an account without Pro.
struct Free(Demo);
impl Transport for Free {
    fn send(&self, path: &str, body: Option<&serde_json::Value>) -> Result<Reply, ApiError> {
        if path.ends_with("/pro") { EmptyMember.send(path, body) } else { self.0.send(path, body) }
    }
}

#[test]
fn everyone_sees_the_score_but_not_the_reasons() {
    let mut window = open(Free(Demo::default()), Mode::Sample, [1240.0, 1200.0]);
    assert!(window.query_by_label_contains("Heater badge").is_none());
    go(&mut window, latest_match());
    window.get_by_label("Aventas Score");
    window.get_by_label("See why with Aventas Pro");
    assert!(window.query_by_label_contains("Next game: ").is_none());
    scroll_match(&mut window, 300.0);
    shoot(&mut window, "review-free");
}

#[test]
fn a_match_can_be_shared() {
    let mut window = sample();
    let drawing = std::env::var_os("AVENTAS_SHOTS").is_some();
    if drawing {
        let setup = egui_kittest::wgpu::default_wgpu_setup();
        let graphics = egui_kittest::wgpu::create_render_state(setup, Default::default());
        app(&mut window).draw_with(graphics, std::env::var_os("AVENTAS_ART").map(Into::into));
    }
    go(&mut window, latest_match());
    window.get_by_label("Share this match").click();
    window.run_steps(4);
    if drawing {
        window.get_by_label("Copy picture");
        shoot(&mut window, "share");
    } else {
        window.get_by_label("The picture couldn't be drawn.");
    }
    window.get_by_label("Stop sharing").click();
    window.run_steps(4);
    assert!(window.query_by_label("Stop sharing").is_none());
    assert!(matches!(app(&mut window).page(), Page::Match(_)), "the match stays open");
}

/// The pictures themselves, which need a graphics adapter.
#[test]
fn shared_pictures_are_full_size() {
    let Some(dir) = std::env::var_os("AVENTAS_SHOTS").map(std::path::PathBuf::from) else { return };
    let setup = egui_kittest::wgpu::default_wgpu_setup();
    let graphics = egui_kittest::wgpu::create_render_state(setup, Default::default());
    let studio = Studio::new(&graphics, std::env::var_os("AVENTAS_ART").map(Into::into));
    let games = Api::new(Demo::default()).matches(0, 200).unwrap().matches;
    let loss = games.iter().find(|m| m.result == MatchResult::Defeat).unwrap();
    let week = Recap::week(&games, games[12].played_at, games[0].played_at + 1).unwrap();
    for (name, subject) in [
        ("card-korean", Subject::Match(Box::new(games[1].clone()))),
        ("card-match", Subject::Match(Box::new(games[0].clone()))),
        ("card-loss", Subject::Match(Box::new(loss.clone()))),
        ("card-session", Subject::Recap(Box::new(Recap::example()))),
        ("card-week", Subject::Recap(Box::new(week))),
    ] {
        let accent = theme::accent_named("teal").unwrap();
        let now = aventas_companion::format::now_ms();
        let title = Some("Entry Fragger".to_owned());
        let player = if name == "card-korean" { "\u{bc1c}\u{b85c}\u{b780}\u{d2b8}#KR1" } else { "Nova#AVNT" }.into();
        let card = Card { player, title, accent, subject, now };
        let picture = studio.picture(&card).expect("a picture");
        assert_eq!(picture.resolution(), [1080, 1350]);
        std::fs::rename(share::save(&picture, &card, &dir).unwrap(), dir.join(format!("{name}.png"))).unwrap();
    }
}

/// The sample player's figures, with goals kept as the website keeps them.
struct Account(Demo, std::sync::Arc<std::sync::Mutex<serde_json::Value>>);
impl Transport for Account {
    fn send(&self, path: &str, body: Option<&serde_json::Value>) -> Result<Reply, ApiError> {
        if path != "/api/companion/goals" {
            return self.0.send(path, body);
        }
        let mut goals = self.1.lock().expect("one thread at a time");
        if let Some(body) = body {
            *goals = body.clone();
        }
        Ok(Reply { status: 200, body: goals.to_string() })
    }
}

#[test]
fn goals_are_the_same_on_the_website() {
    let on_website = |goals: serde_json::Value| std::sync::Arc::new(std::sync::Mutex::new(goals));
    let goal = |kind: &str| serde_json::json!({ "kind": kind, "target": 90.0, "start": 1.0, "set_at": 1 });
    let account = on_website(serde_json::json!({ "goals": [goal("win_rate")] }));
    let mut window = open(Account(Demo::default(), account.clone()), Mode::Member, [1240.0, 800.0]);
    let kinds = || {
        let goals = account.lock().unwrap()["goals"].clone();
        goals.as_array().unwrap().iter().map(|g| g["kind"].as_str().unwrap().to_owned()).collect::<Vec<_>>()
    };
    // One set on the website shows here, and one set here goes there.
    go(&mut window, Page::Goals);
    assert_eq!(window.query_all_by_label("Remove").count(), 1);
    window.get_by_label("Set goal").click();
    window.run_steps(4);
    assert_eq!(kinds(), ["win_rate", "rank"]);
    // Removed on the website, it goes here as well.
    *account.lock().unwrap() = serde_json::json!({ "goals": [goal("headshots")] });
    window.key_press(eframe::egui::Key::F5);
    window.run_steps(4);
    assert_eq!(window.query_all_by_label("Remove").count(), 1);
    window.get_by_label("Remove").click();
    window.run_steps(4);
    assert!(kinds().is_empty());
}

#[test]
fn a_first_sign_in_leads_to_settings_and_a_goal() {
    let mut window = open(Demo::default(), Mode::Member, [1000.0, 640.0]);
    app(&mut window).welcome();
    window.run_steps(4);
    window.get_by_label("You're signed in");
    assert!(window.query_all_by_label("Start with Windows").next().is_some());
    shoot(&mut window, "welcome");
    window.get_by_label("Next").click();
    window.run_steps(4);
    window.get_by_label("Pick something to aim for");
    shoot(&mut window, "welcome-goal");
    window.get_by_label("Set goal").click();
    window.run_steps(4);
    window.get_by_label("Open Companion").click();
    window.run_steps(4);
    assert_eq!(app(&mut window).page(), &Page::Overview);
    app(&mut window).welcome();
    assert_eq!(app(&mut window).page(), &Page::Overview, "the welcome shows once");
    go(&mut window, Page::Goals);
    assert!(window.query_all_by_label("Remove").next().is_some(), "the goal was kept");

    // Without matches there is nothing to set a goal from.
    let mut window = open(EmptyMember, Mode::Member, [1240.0, 800.0]);
    app(&mut window).welcome();
    window.run_steps(4);
    assert!(window.query_by_label("Next").is_none());
    window.get_by_label("Open Companion").click();
    window.run_steps(4);
    assert_eq!(app(&mut window).page(), &Page::Overview);
}

#[test]
fn last_week_is_summed_up_once() {
    let mut window = open(Demo::default(), Mode::Member, [1240.0, 800.0]);
    let games = Api::new(Demo::default()).matches(0, 200).unwrap().matches;
    let next_week = aventas_companion::format::week_start(games[0].played_at, 0) + 7 * 86_400_000;
    let app = app(&mut window);
    let recap = app.week_from(next_week, &games).expect("a week with matches");
    assert_eq!(recap.span, Span::Week);
    assert!(app.week_from(next_week, &games).is_none());
    assert!(app.week_from(next_week + 7 * 86_400_000, &games).is_none(), "nothing was played that week");
}

fn release(version: &str) -> Release {
    Release {
        version: version.parse().expect("a version"),
        notes: "- Matches open on a full page\n- Companion tells you about new versions\n".into(),
        url: String::new(),
        sha256: String::new(),
        signature: None,
    }
}

#[test]
fn a_new_version_is_announced_and_can_wait() {
    let mut window = open(EmptyMember, Mode::Member, [1240.0, 800.0]);
    app(&mut window).update_checked(Ok(None));
    app(&mut window).update_checked(Err(UpdateError::Unavailable));
    window.run_steps(4);
    assert!(window.query_by_label("New update").is_none());

    app(&mut window).update_checked(Ok(Some(release("9.0.0"))));
    window.run_steps(10);
    window.get_by_label("New update");
    window.get_by_label_contains("Version 9.0.0 is ready");
    window.get_by_label_contains("Matches open on a full page");
    shoot(&mut window, "new-version");

    // A later check that fails doesn't take the news away.
    app(&mut window).update_checked(Err(UpdateError::Unavailable));
    window.run_steps(4);
    window.get_by_label("Later").click();
    window.run_steps(4);
    assert!(window.query_by_label("New update").is_none());
    app(&mut window).update_checked(Ok(Some(release("9.0.0"))));
    window.run_steps(4);
    assert!(window.query_by_label("New update").is_none(), "it stays put away");
    // It can still be installed from the strip, and a newer one is news again.
    window.get_by_label("Install now");
    app(&mut window).update_checked(Ok(Some(release("9.1.0"))));
    window.run_steps(4);
    window.get_by_label_contains("Version 9.1.0 is ready");
}

#[test]
fn an_update_never_interrupts_a_game_or_installs_anything_else() {
    let mut window = sample();
    app(&mut window).game(GameEvent::Started);
    app(&mut window).update_checked(Ok(Some(release("9.0.0"))));
    window.run_steps(4);
    assert!(window.query_by_label("New update").is_none());
    app(&mut window).game(GameEvent::Ended);
    window.run_steps(4);
    window.get_by_label("Install now").click();
    for _ in 0..50 {
        std::thread::sleep(std::time::Duration::from_millis(20));
        window.run_steps(2);
        if window.query_by_label("Try again").is_some() {
            break;
        }
    }
    window.get_by_label_contains("Can't reach the update");
    window.get_by_label("Try again");
    shoot(&mut window, "new-version-failed");
}

#[test]
fn a_new_version_is_offered_once_on_the_desktop() {
    let mut window = sample();
    let app = app(&mut window);
    app.update_checked(Ok(Some(release("9.0.0"))));
    assert!(app.offered_on_desktop(true).is_none(), "the page already says so");
    app.game(GameEvent::Started);
    assert!(app.offered_on_desktop(false).is_none(), "never over a game");
    app.game(GameEvent::Ended);
    assert!(app.offered_on_desktop(false).is_some());
    app.update_checked(Ok(Some(release("9.0.0"))));
    assert!(app.offered_on_desktop(false).is_none(), "once is enough");
    app.update_checked(Ok(Some(release("9.1.0"))));
    assert!(app.offered_on_desktop(false).is_some());
}

#[test]
fn the_update_window_offers_to_install() {
    let long = "- Open a match to see its scoreboard, every round kill by kill, and your own stats\n".repeat(6);
    for (notes, name) in [(release("9.0.0").notes, "update-window"), (long, "update-window-long")] {
        let mut window =
            Harness::builder().with_pixels_per_point(scale()).with_size(update_window::SIZE).build_ui_state(
                move |ui, choice: &mut Option<update_window::Choice>| {
                    if let Some(dir) = std::env::var_os("AVENTAS_ART")
                        && ui.ctx().data(|d| d.get_temp::<Art>(eframe::egui::Id::NULL)).is_none()
                    {
                        Art::install(ui.ctx(), dir.into());
                    }
                    theme::install(ui.ctx());
                    *choice = update_window::draw(ui, "9.0.0", &notes).or(*choice);
                },
                None,
            );
        window.run_steps(6);
        window.get_by_label_contains("Version 9.0.0 is ready");
        let button = window.get_by_label("Install now").rect();
        assert!(button.bottom() <= update_window::SIZE[1] - 8.0, "{button:?}");
        shoot(&mut window, name);
        window.get_by_label("Install now").click();
        window.run_steps(4);
        assert_eq!(*window.state(), Some(update_window::Choice::Install));
    }
}

#[test]
fn manual_check_reshows_dismissed_update() {
    let mut window = open(EmptyMember, Mode::Member, [1240.0, 800.0]);
    app(&mut window).update_checked(Ok(Some(release("9.0.0"))));
    window.run_steps(4);
    window.get_by_label("Later").click();
    window.run_steps(4);
    assert!(window.query_by_label("New update").is_none());

    app(&mut window).check_for_update();
    // Let the real answer arrive before the pretend one.
    window.run_steps(2);
    app(&mut window).update_checked(Ok(Some(release("9.0.0"))));
    window.run_steps(4);
    window.get_by_label("New update");
    window.get_by_label("Install now");
}

/// The release workflow shows players this version's part of the change log.
#[test]
fn this_version_says_what_is_new() {
    let log = include_str!("../../../CHANGELOG.md");
    let mut parts = log.split("\n## ").skip(1);
    let part = parts.find(|part| part.lines().next() == Some(aventas_core::VERSION)).expect("a part for this version");
    assert!(part.lines().any(|line| line.starts_with("- ")));
}

#[test]
fn discord_needs_no_account() {
    for mode in [Mode::SignedOut, Mode::Sample, Mode::Member] {
        let mut window = open(Demo::default(), mode, [1240.0, 800.0]);
        assert!(app(&mut window).shown_on_discord().is_none());
        app(&mut window).game(GameEvent::Started);
        assert!(app(&mut window).shown_on_discord().is_some(), "{mode:?}");
        app(&mut window).game(GameEvent::Ended);
        assert!(app(&mut window).shown_on_discord().is_none());
    }
}

#[test]
fn settings_explain_a_missing_discord_status() {
    use aventas_companion::app::discord_words;
    use aventas_core::discord::Link;
    assert!(discord_words(false, &Link::Shown).contains("isn't open"));
    assert!(discord_words(true, &Link::Missing).contains("Open the Discord desktop app"));
    assert!(discord_words(true, &Link::Refused("Invalid Client ID (4000)".into())).contains("Invalid Client ID"));
    assert!(discord_words(true, &Link::Shown).contains("Activity Privacy"));
}

#[test]
fn a_match_opens_into_its_scoreboard_rounds_and_stats() {
    for (size, prefix) in [([1240.0, 1300.0], "full"), ([1000.0, 1300.0], "narrow")] {
        let mut window = open(Demo::default(), Mode::Sample, size);
        go(&mut window, latest_match());
        assert_eq!(window.query_all_by_label_contains("Round ").count(), 21);
        for (tab, expected) in
            [("Scoreboard", "Your team, 13 rounds"), ("Rounds", "Play"), ("Your stats", "Your duels")]
        {
            window.get_by_label(tab).click();
            window.run_steps(4);
            window.get_by_label(expected);
            for node in window.query_all_by_label_contains("") {
                assert!(node.rect().right() <= size[0], "{node:?} runs off the window");
            }
            shoot(&mut window, &format!("{prefix}-{}", tab.to_lowercase().replace(' ', "-")));
        }
    }
}

#[test]
fn the_best_round_plays_from_the_top_of_the_match() {
    let mut window = open(Demo::default(), Mode::Sample, [1240.0, 1400.0]);
    go(&mut window, latest_match());
    window.get_by_label("Play your best round").click();
    window.run_steps(4);
    shoot(&mut window, "best-round");
    // A won 1v4 beats the round with four kills.
    window.get_by_label("Round 20");
    window.get_by_label("Pause");
    let time = |window: &Window| window.get_by_label_contains("Round time ").accesskit_node().label();
    let before = time(&window);
    window.run_steps(60);
    assert_ne!(before, time(&window), "it is playing");
}

#[test]
fn a_match_shows_its_halves_and_who_led_it() {
    let mut window = open(Demo::default(), Mode::Sample, [1240.0, 1600.0]);
    go(&mut window, latest_match());
    window.get_by_label("Defending, 7\u{2013}5");
    window.get_by_label("Attacking, 6\u{2013}3");
    window.get_by_label("Scoreboard").click();
    window.run_steps(4);
    assert_eq!(window.query_all_by_label_contains("Match MVP").count(), 1);
    assert_eq!(window.query_all_by_label_contains("Team MVP").count(), 1);
    window.get_by_label_contains("First kills: your team ");
    shoot(&mut window, "scoreboard-tall");
}

#[test]
fn overtime_gets_its_own_part_of_the_rounds() {
    let games = Api::new(Demo::default()).matches(0, 200).unwrap().matches;
    let long = games.into_iter().find(|m| m.rounds_won + m.rounds_lost > 24).expect("a sample match in overtime");
    for (size, name) in [([1240.0, 900.0], "overtime"), ([1000.0, 900.0], "narrow-overtime")] {
        let mut window = open(Demo::default(), Mode::Sample, size);
        go(&mut window, Page::Match(long.id.clone()));
        window.get_by_label_contains("overtime, ");
        let words = window.get_by_label_contains("Overtime, ").rect();
        assert!(words.right() <= size[0], "{words:?}");
        shoot(&mut window, name);
    }
}

#[test]
fn a_round_can_be_picked_from_the_overview() {
    let mut window = open(Demo::default(), Mode::Sample, [1240.0, 1300.0]);
    go(&mut window, latest_match());
    window.get_by_label_contains("Round 5, ").click();
    window.run_steps(4);
    window.get_by_label("Round 5");
    window.get_by_label("Play");
}

/// Rounds as they come when nobody's position was recorded.
struct Unplaced(Demo);
impl Transport for Unplaced {
    fn send(&self, path: &str, body: Option<&serde_json::Value>) -> Result<Reply, ApiError> {
        let mut reply = self.0.send(path, body)?;
        let mut value: serde_json::Value = serde_json::from_str(&reply.body).expect("sample data is JSON");
        for round in value.pointer_mut("/lobby/rounds").and_then(|r| r.as_array_mut()).into_iter().flatten() {
            let round = round.as_object_mut().expect("a round");
            round.remove("plant");
            round.remove("defuse");
            for kill in round["kills"].as_array_mut().expect("its kills") {
                let kill = kill.as_object_mut().expect("a kill");
                kill.remove("stands");
                kill.remove("fell");
            }
        }
        reply.body = value.to_string();
        Ok(reply)
    }
}

#[test]
fn a_round_without_positions_still_lists_its_kills() {
    let mut window = open(Unplaced(Demo::default()), Mode::Sample, [1240.0, 1300.0]);
    go(&mut window, latest_match());
    window.get_by_label("Rounds").click();
    window.run_steps(4);
    window.get_by_label("Kills in order");
    assert!(window.query_by_label("Play").is_none());
}

/// Matches as the website sends them today, without rounds.
struct Plain(Demo);
impl Transport for Plain {
    fn send(&self, path: &str, body: Option<&serde_json::Value>) -> Result<Reply, ApiError> {
        let mut reply = self.0.send(path, body)?;
        let mut value: serde_json::Value = serde_json::from_str(&reply.body).expect("sample data is JSON");
        if let Some(parts) = value.as_object_mut() {
            parts.remove("lobby");
        }
        reply.body = value.to_string();
        Ok(reply)
    }
}

#[test]
fn a_match_without_rounds_says_so() {
    let mut window = open(Plain(Demo::default()), Mode::Sample, [1240.0, 1500.0]);
    go(&mut window, latest_match());
    window.get_by_label("Rounds and scoreboard");
    assert!(window.query_by_label("Scoreboard").is_none());
}

#[test]
fn offline_sign_out_warns_that_the_website_session_was_not_ended() {
    let mut window = open(Status(0), Mode::Member, [1240.0, 800.0]);
    go(&mut window, Page::Settings);
    window.get_by_label("Sign out").click();
    window.run_steps(4);
    assert_eq!(app(&mut window).mode(), Mode::SignedOut);
    assert!(
        window.query_all_by_label_contains("couldn't end the session on the website").next().is_some(),
        "offline sign-out should explain that the website session may still be active"
    );
}

/// Every map the sample was played on, at the size most people have.
#[test]
fn a_round_can_be_played_back_on_its_map() {
    let mut window = open(Demo::default(), Mode::Sample, [1240.0, 1400.0]);
    go(&mut window, latest_match());
    window.get_by_label("Rounds").click();
    window.run_steps(4);
    window.get_by_label_contains("Round 5, ").click();
    window.run_steps(4);
    let selected = |window: &Window| {
        let mut rows = window.query_all_by_label_contains(" v ");
        rows.position(|row| row.accesskit_node().toggled() == Some(Toggled::True))
    };
    assert_eq!(selected(&window), Some(0), "opens at the first moment");
    shoot(&mut window, "replay");
    window.get_by_label("Next").click();
    window.run_steps(4);
    assert_eq!(selected(&window), Some(1));
    window.key_press(eframe::egui::Key::ArrowRight);
    window.run_steps(4);
    assert_eq!(selected(&window), Some(2));
    // Follow a teammate, then go back to the member.
    let follow = |window: &Window| window.query_by_label_contains("Pick them again to go back to you").is_some();
    window
        .get_all_by_label_contains("on the other team")
        .find(|n| n.accesskit_node().role() == eframe::egui::accesskit::Role::Button)
        .unwrap()
        .click();
    window.run_steps(4);
    assert!(follow(&window));
    window.get_by_label("Play").click();
    window.run_steps(30);
    window.get_by_label("Pause").click();
    window.run_steps(4);
    shoot(&mut window, "replay-playing");
    window.get_by_label("Zoom in").click();
    window.run_steps(60);
    shoot(&mut window, "replay-close");
    window.get_by_label("Show the whole map").click();
    window.get_by_label("Next round").click();
    window.run_steps(4);
    window.get_by_label("Round 6");
    assert_eq!(selected(&window), Some(0), "another round starts over");
}

#[test]
fn your_stats_count_the_utility_used() {
    let mut window = open(Demo::default(), Mode::Sample, [1240.0, 1900.0]);
    go(&mut window, latest_match());
    window.get_by_label("Your stats").click();
    window.run_steps(4);
    window.get_by_label("Utility you used");
    shoot(&mut window, "utility");
}

/// At the size the app opens in, picking a round shows its map and controls.
#[test]
fn picking_a_round_brings_the_map_into_view() {
    for (size, name) in
        [([1240.0, 800.0], "replay-window"), ([1000.0, 640.0], "small-replay"), ([1920.0, 1080.0], "wide-replay")]
    {
        let mut window = open(Demo::default(), Mode::Sample, size);
        go(&mut window, latest_match());
        // The rounds start below the smallest window.
        if size[1] < 700.0 {
            scroll_match(&mut window, 300.0);
        }
        window.get_by_label("Rounds").click();
        window.run_steps(4);
        window.get_by_label_contains("Round 5, ").click();
        window.run_steps(40);
        let play = window.get_by_label("Play").rect();
        assert!(play.top() > 300.0 && play.bottom() < size[1], "{name}: {play:?}");
        shoot(&mut window, name);
    }
}

#[test]
fn every_map_has_a_replay() {
    let mut seen: Vec<String> = Vec::new();
    for game in Api::new(Demo::default()).matches(0, 200).unwrap().matches {
        if seen.contains(&game.map) {
            continue;
        }
        let mut window = open(Demo::default(), Mode::Sample, [1240.0, 1400.0]);
        go(&mut window, Page::Match(game.id));
        window.get_by_label("Rounds").click();
        window.run_steps(4);
        window.get_by_label_contains("Round 8, ").click();
        window.run_steps(4);
        for _ in 0..4 {
            window.get_by_label("Next").click();
            window.run_steps(3);
        }
        window.get_by_label("Show place names").click();
        window.run_steps(3);
        shoot(&mut window, &format!("replay-{}", game.map.to_lowercase()));
        seen.push(game.map);
    }
    assert!(seen.len() >= 8, "{seen:?}");
}

/// The sample window with a graphics adapter, where there is one.
fn drawn(size: [f32; 2]) -> Window {
    let mut window = open(Demo::default(), Mode::Sample, size);
    if std::env::var_os("AVENTAS_SHOTS").is_some() {
        let setup = egui_kittest::wgpu::default_wgpu_setup();
        let graphics = egui_kittest::wgpu::create_render_state(setup, Default::default());
        app(&mut window).draw_with(graphics, std::env::var_os("AVENTAS_ART").map(Into::into));
        go(&mut window, Page::Card);
    }
    window
}

fn tell(window: &mut Window, scene: usize, seconds: f32) {
    app(window).tell(Telling { scene, seconds, paused: true });
    window.run_steps(3);
}

#[test]
fn a_story_is_told_scene_by_scene() {
    let mut window = drawn([1240.0, 800.0]);
    go(&mut window, Page::Overview);
    shoot(&mut window, "overview-card");
    window.get_by_label("Play your story").click();
    window.run_steps(4);
    assert_eq!(app(&mut window).page(), &Page::Story);
    let facts = [
        ("story-matches", "So far you've played 42 matches"),
        ("story-agent", "Your go-to agent is Jett"),
        ("story-map", "The map you win most on is"),
        ("story-climb", "Your highest point was Ascendant 1"),
        ("story-best", "Your best match"),
        ("story-run", "At your hottest, you won"),
    ];
    for (scene, (name, fact)) in facts.into_iter().enumerate() {
        tell(&mut window, scene, 5.0);
        window.get_by_label_contains(fact);
        shoot(&mut window, name);
    }
    window.key_press(eframe::egui::Key::ArrowRight);
    window.run_steps(4);
    tell(&mut window, 6, 5.0);
    window.get_by_label("Share your card");
    shoot(&mut window, "story-card");
    window.ctx.all_styles_mut(|style| style.animation_time = 0.1);
    tell(&mut window, 6, 0.25);
    shoot(&mut window, "story-card-arriving");
    window.ctx.all_styles_mut(|style| style.animation_time = 0.0);
    window.get_by_label("Play again").click();
    window.run_steps(4);
    window.get_by_label_contains("So far you've played");
    window.get_by_label("Close story").click();
    window.run_steps(4);
    assert_eq!(app(&mut window).page(), &Page::Overview);
}

#[test]
fn a_story_moves_on_by_itself_until_paused() {
    let mut window = sample();
    // The harness turns animations off, and without them a story stands still.
    window.ctx.all_styles_mut(|style| style.animation_time = 0.1);
    go(&mut window, Page::Story);
    app(&mut window).tell(Telling { scene: 0, seconds: 6.99, paused: false });
    window.run_steps(6);
    window.get_by_label_contains("Your go-to agent");
    window.get_by_label("Pause").click();
    window.run_steps(4);
    app(&mut window).tell(Telling { scene: 1, seconds: 6.99, paused: true });
    window.run_steps(6);
    window.get_by_label_contains("Your go-to agent");
    window.get_by_label("Play");
}

#[test]
fn a_player_without_matches_has_no_story_or_card_yet() {
    let mut window = open(EmptyMember, Mode::Member, [1000.0, 640.0]);
    go(&mut window, Page::Story);
    window.get_by_label("Your story starts soon");
    go(&mut window, Page::Card);
    window.get_by_label("No card yet");
}

#[test]
fn the_card_can_be_turned_over_and_shared() {
    let mut window = drawn([1240.0, 800.0]);
    go(&mut window, Page::Card);
    window.get_by_label("Diamond finish");
    window.get_by_label("126 RR to the Ascendant finish.");
    shoot(&mut window, "your-card");
    window.get_by_label("Turn it over").click();
    window.run_steps(12);
    shoot(&mut window, "your-card-back");
    if std::env::var_os("AVENTAS_SHOTS").is_some() {
        window.get_by_label("Your card, Diamond finish, showing its back");
    }
    window.get_by_label("Share this side").click();
    window.run_steps(4);
    window.get_by_label("Stop sharing");
}

#[test]
fn an_agent_or_map_is_picked_for_the_stage() {
    let mut window = sample();
    go(&mut window, Page::Agents);
    window.get_by_label_contains("You win 73% of your matches with Jett, and ");
    window.get_by_label_contains("Raze: 6 matches").click();
    window.run_steps(8);
    window.get_by_label_contains("of your matches with Raze");
    shoot(&mut window, "agents-raze");
    go(&mut window, Page::Maps);
    window.get_by_label_contains("Split: ").click();
    window.run_steps(8);
    window.get_by_label_contains("of your matches on Split");
    shoot(&mut window, "maps-split");
}

#[test]
fn every_number_is_there_on_request() {
    let mut window = open(Demo::default(), Mode::Sample, [1240.0, 1700.0]);
    for page in [Page::Agents, Page::Maps, Page::Weapons] {
        go(&mut window, page);
        assert!(window.query_all_by_label_contains("Best match").next().is_none());
        assert!(window.query_all_by_label_contains("Damage per round").next().is_none());
    }
    go(&mut window, Page::Agents);
    window.get_by_label("Show all numbers").click();
    window.run_steps(4);
    for (page, column) in
        [(Page::Agents, "Damage per round"), (Page::Maps, "Damage per round"), (Page::Weapons, "Best match")]
    {
        go(&mut window, page.clone());
        assert!(window.query_all_by_label_contains(column).next().is_some());
        shoot(&mut window, &format!("all-{page:?}").to_lowercase());
    }
    window.get_by_label("Show less").click();
    window.run_steps(4);
    assert!(window.query_all_by_label_contains("Best match").next().is_none());
}

#[test]
fn the_new_screens_fit_the_smallest_window() {
    let mut window = drawn([1000.0, 640.0]);
    go(&mut window, Page::Card);
    shoot(&mut window, "small-card");
    go(&mut window, Page::Story);
    for scene in 0..7 {
        tell(&mut window, scene, 5.0);
        shoot(&mut window, &format!("small-story-{scene}"));
    }
    for side in ["Share your card", "Play again", "Back to Home"] {
        let seen = window.get_by_label(side).rect();
        assert!(seen.right() < 1000.0 && seen.bottom() < 610.0, "{side} is cut off");
    }
}

#[test]
fn weapons_can_be_put_on_stage() {
    let mut window = sample();
    go(&mut window, Page::Weapons);
    window.get_by_label_contains("of your kills are with Vandal");
    window.get_by_label_contains("Operator: ").click();
    window.run_steps(8);
    window.get_by_label_contains("of your kills are with Operator");
    shoot(&mut window, "weapons-operator");
    window.get_by_label_contains("Open your best match").click();
    window.run_steps(4);
    assert!(matches!(app(&mut window).page(), Page::Match(_)));
}

#[test]
fn fights_are_marked_on_the_map_and_open_their_round() {
    let mut window = open(Demo::default(), Mode::Sample, [1240.0, 1700.0]);
    go(&mut window, Page::Maps);
    window.get_by_label("Kills and deaths");
    shoot(&mut window, "fights");
    window.get_by_label("Deaths").click();
    window.run_steps(4);
    window.get_by_label("Defending").click();
    window.run_steps(4);
    shoot(&mut window, "fights-deaths");
    if std::env::var_os("AVENTAS_SHOTS").is_none() {
        return;
    }
    // With the map drawn, pointing across it finds a mark sooner or later.
    let map = window.get_by_label_contains("kills and deaths on the map").rect();
    'found: for y in 1..30 {
        for x in 1..30 {
            let at = map.min + map.size() * eframe::egui::vec2(x as f32, y as f32) / 30.0;
            window.hover_at(at);
            window.run_steps(1);
            if window.output().platform_output.cursor_icon == eframe::egui::CursorIcon::PointingHand {
                shoot(&mut window, "fights-near");
                window.drag_at(at);
                window.run_steps(1);
                window.drop_at(at);
                window.run_steps(4);
                break 'found;
            }
        }
    }
    assert!(matches!(app(&mut window).page(), Page::Match(_)));
    window.get_by_label("Play");
}

#[test]
fn a_member_without_rounds_is_told_what_is_missing() {
    let mut window = open(EmptyMember, Mode::Member, [1240.0, 800.0]);
    go(&mut window, Page::Weapons);
    window.get_by_label("No weapon stats yet");
    window.get_by_label("See it with a sample player").click();
    window.run_steps(6);
    window.get_by_label_contains("of your kills are with Vandal");
}

#[test]
fn a_round_can_be_filmed() {
    let api = Api::new(Demo::default());
    let game = api.matches(0, 1).unwrap().matches.remove(0);
    let lobby = api.match_detail(&game.id).unwrap().lobby.unwrap();
    let round = lobby.best_round().unwrap();
    let reel = Reel { player: "Nova#AVNT".into(), game, lobby, round, view: Replay::default() };
    let frames = reel.frames();
    assert!((8 * 30..90 * 30).contains(&frames), "{frames} pictures");
    if let Some(dir) = std::env::var_os("AVENTAS_SHOTS") {
        let setup = egui_kittest::wgpu::default_wgpu_setup();
        let graphics = egui_kittest::wgpu::create_render_state(setup, Default::default());
        let studio = Studio::new(&graphics, std::env::var_os("AVENTAS_ART").map(Into::into));
        for (index, frame) in [0, frames / 2, frames - 1].into_iter().enumerate() {
            let picture = studio.frame(&reel, frame).expect("a picture");
            assert_eq!(picture.resolution(), [1920, 1080]);
            let path = std::path::Path::new(&dir).join(format!("film-{index}.png"));
            image::save_buffer(path, picture.as_raw(), 1920, 1080, image::ColorType::Rgba8).unwrap();
        }
        let started = std::time::Instant::now();
        for frame in 0..20 {
            studio.frame(&reel, frame);
        }
        eprintln!("{} pictures, {:?} each", frames, started.elapsed() / 20);
    }
}

#[test]
fn a_video_says_how_it_went() {
    let mut window = open(Demo::default(), Mode::Sample, [1240.0, 1500.0]);
    let page = latest_match();
    go(&mut window, page);
    window.get_by_label("Rounds").click();
    window.run_steps(4);
    window.get_by_label_contains("Round 8, ").click();
    window.run_steps(4);
    window.get_by_label("Save as video").click();
    window.run_steps(4);
    // Without a graphics card or an encoder there is no video, and it says so.
    window.get_by_label_contains("video encoder");
    window.get_by_label("Try again");
}

#[test]
fn teammates_show_what_the_pair_is_worth() {
    let mut window = open(Demo::default(), Mode::Sample, [1240.0, 1500.0]);
    go(&mut window, Page::Players);
    window.get_by_label("Teammates").click();
    window.run_steps(4);
    assert_eq!(app(&mut window).page(), &Page::Teammates);
    window.get_by_label_contains("Your win rate: ");
    shoot(&mut window, "teammates");
    window.get_by_label_contains("Teammate Juno").click();
    window.run_steps(4);
    let _ = window.get_all_by_label_contains("Juno as ").next().unwrap();
    shoot(&mut window, "teammates-second");
    window.get_all_by_label_contains("Juno as ").next().unwrap().click();
    window.run_steps(4);
    assert!(matches!(app(&mut window).page(), Page::Match(_)));
    let mut window = open(Demo::default(), Mode::Sample, [960.0, 640.0]);
    go(&mut window, Page::Teammates);
    shoot(&mut window, "teammates-small");
}

/// A member of a website where VALORANT can be connected.
struct Riot {
    linked: bool,
    asked: std::sync::Arc<std::sync::Mutex<Vec<String>>>,
}
impl Transport for Riot {
    fn send(&self, path: &str, body: Option<&serde_json::Value>) -> Result<Reply, ApiError> {
        let ok = |body: String| Ok(Reply { status: 200, body });
        let mut asked = self.asked.lock().expect("one thread");
        asked.push(path.into());
        let fetches = asked.iter().filter(|p| p.ends_with("riot/sync")).count();
        match path {
            "/api/companion/riot" => {
                ok(format!(r#"{{"available":true,"linked":{},"riotId":"Nova","tagline":"AVNT"}}"#, self.linked))
            }
            "/api/companion/riot/sync" if fetches < 3 => ok(r#"{"added":3,"more":true}"#.into()),
            "/api/companion/riot/sync" => ok(r#"{"added":0,"more":false}"#.into()),
            "/api/companion/teammates" => ok(r#"{"teammates":[],"inviteExpiresAt":null}"#.into()),
            "/api/companion/teammates/invite" => ok(r#"{"code":"ABCDEFGHJK","expiresAt":1999999999999}"#.into()),
            "/api/companion/teammates/join" => {
                assert_eq!(body.expect("a code")["code"], "KJHGF EDCBA");
                Ok(Reply { status: 400, body: r#"{"error":"That code doesn't work."}"#.into() })
            }
            _ => EmptyMember.send(path, body),
        }
    }
}

#[test]
fn a_member_can_connect_valorant() {
    let mut window = open(Riot { linked: false, asked: Default::default() }, Mode::Member, [1240.0, 800.0]);
    window.get_by_label("Connect VALORANT");
    shoot(&mut window, "connect-overview");
    go(&mut window, Page::Settings);
    window.get_by_label("Connect VALORANT").click();
    window.run_steps(2);
    shoot(&mut window, "connect-settings");
    go(&mut window, Page::Teammates);
    window.get_by_label("Connect VALORANT");
    shoot(&mut window, "connect-teammates");
}

#[test]
fn new_matches_are_fetched_until_there_are_no_more() {
    let asked = std::sync::Arc::<std::sync::Mutex<Vec<String>>>::default();
    let mut window = open(Riot { linked: true, asked: asked.clone() }, Mode::Member, [1240.0, 800.0]);
    let count = |what: &str| asked.lock().unwrap().iter().filter(|p| p.ends_with(what)).count();
    window.run_steps(8);
    assert_eq!(count("riot/sync"), 3);
    // Once to open the page, once more with the new matches.
    assert_eq!(count("/dashboard"), 2);
    go(&mut window, Page::Settings);
    window.get_by_label("Connected as Nova#AVNT");
    shoot(&mut window, "connected-settings");
}

#[test]
fn teammates_pair_up_with_a_code() {
    let mut window = open(Riot { linked: true, asked: Default::default() }, Mode::Member, [1240.0, 800.0]);
    go(&mut window, Page::Teammates);
    window.get_by_label("Make an invite code").click();
    window.run_steps(4);
    window.get_by_label("ABCDE FGHJK");
    window.get_by_role(eframe::egui::accesskit::Role::TextInput).focus();
    window.run_steps(2);
    window.get_by_role(eframe::egui::accesskit::Role::TextInput).type_text("KJHGF EDCBA");
    window.run_steps(2);
    window.get_by_label("Add teammate").click();
    window.run_steps(4);
    window.get_by_label("That code doesn't work.");
    shoot(&mut window, "teammates-invite");
}

/// The sample player as Riot tells it: ranks without RR.
struct NoRr;
impl Transport for NoRr {
    fn send(&self, path: &str, body: Option<&serde_json::Value>) -> Result<Reply, ApiError> {
        fn strip(value: &mut serde_json::Value) {
            match value {
                serde_json::Value::Array(items) => items.iter_mut().for_each(strip),
                serde_json::Value::Object(map) => {
                    map.remove("rrChange");
                    if let Some(rr) = map.get_mut("rr") {
                        *rr = serde_json::Value::Null;
                    }
                    map.values_mut().for_each(strip);
                }
                _ => {}
            }
        }
        let mut reply = Demo::default().send(path, body)?;
        let mut value = serde_json::from_str(&reply.body).expect("sample data is JSON");
        strip(&mut value);
        reply.body = value.to_string();
        Ok(reply)
    }
}

#[test]
fn rr_is_left_out_where_riot_does_not_tell_it() {
    let mut window = open(NoRr, Mode::Sample, [1240.0, 2400.0]);
    for (page, name) in [
        (Page::Overview, "overview"),
        (Page::Progress, "progress"),
        (Page::Matches, "matches"),
        (latest_match(), "match"),
        (Page::Live, "live"),
        (Page::Players, "players"),
    ] {
        go(&mut window, page);
        let said: Vec<_> = window
            .query_all_by_label_contains(" RR")
            .filter_map(|n| n.accesskit_node().label().or(n.accesskit_node().value()))
            // Written by the website, which leaves these out itself.
            .filter(|label| !label.starts_with("Largest RR") && !label.starts_with("Your recorded RR"))
            .collect();
        assert!(said.is_empty(), "{name}: {said:?}");
        shoot(&mut window, &format!("no-rr-{name}"));
    }
}
