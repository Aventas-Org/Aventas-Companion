//! Drives the real window contents over the bundled API responses.
//!
//! `AVENTAS_SHOTS=dir cargo test -p aventas-companion --test screens` also
//! writes a picture of every screen, which needs a GPU or software Vulkan.
//! Add `AVENTAS_ART=cachedir` to include game art, which is downloaded.

use aventas_companion::app::{App, Mode};
use aventas_companion::art::Art;
use aventas_companion::state::Page;
use aventas_core::api::{Api, ApiError, Reply, Transport};
use aventas_core::demo::{Demo, EmptyMember};
use egui_kittest::{Harness, kittest::Queryable};

struct Status(u16);
impl Transport for Status {
    fn send(&self, _: &str, _: Option<&serde_json::Value>) -> Result<Reply, ApiError> {
        if self.0 == 0 { Err(ApiError::Offline) } else { Ok(Reply { status: self.0, body: "{}".into() }) }
    }
}

type Window = Harness<'static, Option<App>>;

fn open(transport: impl Transport + 'static, mode: Mode, size: [f32; 2]) -> Window {
    let api = Api::new(transport);
    let mut window = Harness::builder().with_size(size).with_max_steps(64).build_ui_state(
        move |ui, slot: &mut Option<App>| {
            let app = slot.get_or_insert_with(|| {
                if let Some(dir) = std::env::var_os("AVENTAS_ART") {
                    Art::install(ui.ctx(), dir.into());
                }
                App::with_api(ui.ctx(), api.clone(), mode)
            });
            app.tick(ui.ctx());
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

fn shoot(window: &mut Window, name: &str) {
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
fn sidebar_reaches_every_page() {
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
fn a_match_opens_from_the_list_and_returns() {
    let mut window = sample();
    go(&mut window, Page::Matches);
    window.get_all_by_label_contains("Match Win on Bind as Jett").next().unwrap().click();
    window.run_steps(4);
    assert!(matches!(app(&mut window).page(), Page::Match(_)));
    window.get_by_label("Rounds and scoreboard");
    shoot(&mut window, "match");
    window.get_by_label("Back to matches").click();
    window.run_steps(4);
    assert_eq!(app(&mut window).page(), &Page::Matches);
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
fn a_new_member_sees_no_invented_rank() {
    let mut window = open(EmptyMember, Mode::Member, [1240.0, 800.0]);
    window.get_by_label("No matches yet");
    assert!(window.query_by_label_contains("Iron").is_none());
    shoot(&mut window, "empty");
    for page in [Page::Matches, Page::Agents, Page::Maps, Page::Progress] {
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
}
