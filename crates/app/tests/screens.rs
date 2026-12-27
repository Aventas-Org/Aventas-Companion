//! Drives the real window contents over the bundled API responses.
//!
//! `AVENTAS_SHOTS=dir cargo test -p aventas-companion --test screens` also
//! writes a picture of every screen, which needs a GPU or software Vulkan.
//! Add `AVENTAS_ART=cachedir` to include game art, which is downloaded.

use aventas_companion::app::{App, Mode};
use aventas_companion::art::Art;
use aventas_companion::recap;
use aventas_companion::state::Page;
use aventas_core::api::{Api, ApiError, Reply, Transport};
use aventas_core::demo::{Demo, EmptyMember};
use aventas_core::game::GameEvent;
use aventas_core::recap::Recap;
use eframe::egui::UiBuilder;
use egui_kittest::{Harness, kittest::Queryable};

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
fn the_rail_reaches_every_page() {
    let mut window = sample();
    window.get_by_label("Most played agents");
    for (page, label) in Page::NAV {
        window.get_all_by_label(label).next().unwrap().click();
        window.run_steps(4);
        assert_eq!(app(&mut window).page(), &page);
        shoot(&mut window, &label.to_lowercase());
    }
}

/// Everything on the overview, including what usually needs scrolling.
#[test]
fn the_overview_shows_its_side_panel() {
    let mut window = open(Demo::default(), Mode::Sample, [1240.0, 1300.0]);
    window.get_by_label("Rank over time");
    window.get_by_label("What stands out");
    shoot(&mut window, "overview-tall");
    window.get_by_label("See progress").click();
    window.run_steps(4);
    assert_eq!(app(&mut window).page(), &Page::Progress);
}

#[test]
fn a_match_opens_beside_the_list() {
    let mut window = sample();
    go(&mut window, Page::Matches);
    window.get_all_by_label_contains("Match Win on Bind as Jett").next().unwrap().click();
    window.run_steps(4);
    let first = app(&mut window).page().clone();
    assert!(matches!(first, Page::Match(_)));
    window.get_by_label("Rounds and scoreboard");
    window.get_by_label_contains("K/D: 1.50, your average is 1.19");
    shoot(&mut window, "match");

    // The list is still there to pick another from.
    window.get_all_by_label_contains("Match Loss").next().unwrap().click();
    window.run_steps(4);
    let second = app(&mut window).page().clone();
    assert!(matches!(second, Page::Match(_)) && second != first);
    window.get_by_label("Close match").click();
    window.run_steps(4);
    assert_eq!(app(&mut window).page(), &Page::Matches);

    go(&mut window, first);
    window.key_press(eframe::egui::Key::Escape);
    window.run_steps(4);
    assert_eq!(app(&mut window).page(), &Page::Matches);
}

#[test]
fn progress_charts_the_climb_and_every_match() {
    let mut window = open(Demo::default(), Mode::Sample, [1240.0, 1500.0]);
    go(&mut window, Page::Progress);
    window.get_by_label("Rank history from Diamond 1 to Diamond 2");
    shoot(&mut window, "progress-tall");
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
        delta: eframe::egui::vec2(0.0, -320.0),
        phase: eframe::egui::TouchPhase::Move,
        source: eframe::egui::MouseWheelSource::Wheel,
        modifiers: Default::default(),
    });
    window.run_steps(30);
    assert!(window.get_by_label("Last matches").rect().top() < 400.0, "the page scrolls");
    shoot(&mut window, "wide-scrolled");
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
    window.get_by_label_contains("K/D: you 1.19, Ember");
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
    let mut window = Harness::builder().with_pixels_per_point(scale()).with_size(recap::SIZE).build_ui_state(
        |ui, choice: &mut Option<recap::Choice>| {
            if choice.is_none() {
                aventas_companion::theme::install(ui.ctx());
                if let Some(dir) = std::env::var_os("AVENTAS_ART")
                    && ui.ctx().data(|d| d.get_temp::<Art>(eframe::egui::Id::NULL)).is_none()
                {
                    Art::install(ui.ctx(), dir.into());
                }
            }
            *choice = recap::draw(ui, &Recap::example()).or(*choice);
        },
        None,
    );
    window.run_steps(4);
    window.get_by_label("3 won, 0 lost");
    window.get_by_label("+32 RR");
    let button = window.get_by_label("See matches").rect();
    assert!(button.bottom() <= recap::SIZE[1] - 8.0, "{button:?}");
    shoot(&mut window, "recap");
    window.get_by_label("See matches").click();
    window.run_steps(2);
    assert_eq!(*window.state(), Some(recap::Choice::Matches));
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
    for page in [Page::Matches, Page::Agents, Page::Maps, Page::Progress, Page::Goals] {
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
    for (page, label) in Page::NAV {
        go(&mut window, page);
        for node in window.query_all_by_label_contains("") {
            let rect = node.rect();
            assert!(rect.right() <= 1000.0, "{label}: {node:?} runs off the window at {rect:?}");
        }
        shoot(&mut window, &format!("small-{}", label.to_lowercase()));
    }
    let game = Api::new(Demo::default()).matches(0, 1).unwrap().matches.remove(0);
    go(&mut window, Page::Match(game.id));
    for node in window.query_all_by_label_contains("") {
        assert!(node.rect().right() <= 1000.0, "{node:?} runs off the window");
    }
    shoot(&mut window, "small-match");
}
