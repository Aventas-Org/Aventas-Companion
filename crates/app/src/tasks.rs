//! Runs blocking work off the UI thread and reports back.

use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread;

use aventas_core::api::ApiError;
use aventas_core::combat::Combat;
use aventas_core::game::GameEvent;
use aventas_core::goals::Goal;
use aventas_core::model::{
    Agents, Analytics, Dashboard, Fetched, Insights, Invite, Maps, MatchDetail, MatchPage, Period, PlayerSearch, Pro,
    Profile, Progress, PublicPlayer, RiotLink, Teammates,
};
use aventas_core::update::{Release, UpdateError};
use eframe::egui::{self, ColorImage};

use crate::share::Card;
use crate::video::VideoError;

type Reply<T> = Result<T, ApiError>;

pub enum Event {
    Profile(Reply<Profile>),
    Dashboard(Reply<Dashboard>),
    Matches(Reply<MatchPage>),
    Detail(String, Reply<Box<MatchDetail>>),
    Agents(Period, Reply<Agents>),
    Maps(Period, Reply<Maps>),
    Combat(Period, Reply<Combat>),
    Progress(Period, Reply<Progress>),
    Analytics(Period, Reply<Analytics>),
    Insights(Reply<Insights>),
    Pro(Reply<Pro>),
    Riot(Reply<RiotLink>),
    Fetched(Reply<Fetched>),
    Teammates(Reply<Teammates>),
    Invited(Reply<Invite>),
    /// The goals on the account.
    Goals(Reply<Vec<Goal>>),
    /// These goals were sent to the account.
    GoalsSaved(Vec<Goal>, Reply<()>),
    /// Someone was added or removed.
    TeammatesChanged(Reply<()>),
    Search(String, Reply<PlayerSearch>),
    Player(String, Reply<Box<PublicPlayer>>),
    Visibility(Reply<bool>),
    SignedIn(Reply<String>),
    SignedOut(Reply<()>),
    UpdateChecked(Result<Option<Release>, UpdateError>),
    UpdateReady(Result<std::path::PathBuf, UpdateError>),
    /// Another launch of the app, possibly carrying an `aventas://` link.
    Activate(Option<String>),
    Game(GameEvent),
    /// Recent matches, to sum up the session that just ended.
    Recap(Reply<MatchPage>),
    /// The week that just began, and recent matches to sum up the one before.
    Week(i64, Reply<MatchPage>),
    /// A picture to share, or `None` if it couldn't be drawn.
    Picture(Box<Card>, Option<ColorImage>),
    /// One side of the player's own card, for the app itself.
    CardFace(Box<Card>, Option<ColorImage>),
    /// How much of the video is done, from 0 to 1.
    Filmed(f32),
    FilmSaved(Result<std::path::PathBuf, VideoError>),
    PictureSaved(Option<std::path::PathBuf>),
    /// The update window's answers.
    InstallUpdate,
    UpdateLater,
    /// The recap window's "See matches".
    OpenMatches,
    Quit,
}

/// A cloneable way to post events from any thread and wake the window.
#[derive(Clone)]
pub struct Poster {
    sender: Sender<(Option<u64>, Event)>,
    ctx: egui::Context,
}

impl Poster {
    pub fn post(&self, event: Event) {
        self.send(None, event);
    }

    fn send(&self, epoch: Option<u64>, event: Event) {
        // A closed channel means the app is exiting.
        let _ = self.sender.send((epoch, event));
        self.ctx.request_repaint();
    }
}

pub struct Tasks {
    receiver: Receiver<(Option<u64>, Event)>,
    poster: Poster,
    /// Raised on every identity change, so late replies for the previous
    /// account are dropped instead of shown.
    epoch: u64,
    inline: bool,
}

impl Tasks {
    /// `inline` runs work on the calling thread, which keeps tests deterministic.
    pub fn new(ctx: egui::Context, inline: bool) -> Self {
        let (sender, receiver) = channel();
        Self { receiver, poster: Poster { sender, ctx }, epoch: 0, inline }
    }

    pub fn poster(&self) -> Poster {
        self.poster.clone()
    }

    /// For news from work that is still going, dropped like its result would be.
    pub fn teller(&self) -> impl Fn(Event) + Send + 'static {
        let (poster, epoch) = (self.poster.clone(), self.epoch);
        move |event| poster.send(Some(epoch), event)
    }

    pub fn context(&self) -> &egui::Context {
        &self.poster.ctx
    }

    pub fn new_identity(&mut self) {
        self.epoch += 1;
    }

    /// Work tied to the current identity.
    pub fn run(&self, work: impl FnOnce() -> Event + Send + 'static) {
        self.start(Some(self.epoch), work);
    }

    /// Work that outlives a sign-in change, such as an update check.
    pub fn run_detached(&self, work: impl FnOnce() -> Event + Send + 'static) {
        self.start(None, work);
    }

    fn start(&self, epoch: Option<u64>, work: impl FnOnce() -> Event + Send + 'static) {
        let poster = self.poster.clone();
        if self.inline {
            poster.send(epoch, work());
        } else {
            thread::spawn(move || poster.send(epoch, work()));
        }
    }

    pub fn next(&self) -> Option<Event> {
        loop {
            let (epoch, event) = self.receiver.try_recv().ok()?;
            if epoch.is_none_or(|e| e == self.epoch) {
                return Some(event);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replies_for_a_previous_identity_are_dropped() {
        let mut tasks = Tasks::new(egui::Context::default(), true);
        tasks.run(|| Event::Visibility(Ok(true)));
        tasks.run_detached(|| Event::Quit);
        tasks.new_identity();
        assert!(matches!(tasks.next(), Some(Event::Quit)));
        assert!(tasks.next().is_none());
    }
}
