//! What the window knows and what the user can ask of it.

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use aventas_core::api::ApiError;
use aventas_core::combat::Combat;
use aventas_core::goals::{Goal, Kind};
use aventas_core::model::{
    Agents, Analytics, Dashboard, Insights, Invite, Maps, Match, MatchDetail, MatchResult, Period, PlayerSearch, Pro,
    ProPrefs, Profile, Progress, PublicPlayer, RiotLink, Teammates,
};

use crate::foil::Faces;
use crate::share::Subject;
use crate::video::VideoError;

/// A value fetched in the background. Old data stays visible during a refresh.
pub struct Remote<T> {
    pub data: Option<T>,
    pub error: Option<ApiError>,
    pub loading: bool,
}

impl<T> Default for Remote<T> {
    fn default() -> Self {
        Self { data: None, error: None, loading: false }
    }
}

impl<T> Remote<T> {
    pub fn untouched(&self) -> bool {
        self.data.is_none() && self.error.is_none() && !self.loading
    }

    pub fn begin(&mut self) {
        self.loading = true;
        self.error = None;
    }

    pub fn finish(&mut self, result: Result<T, ApiError>) {
        self.loading = false;
        match result {
            Ok(data) => {
                self.data = Some(data);
                self.error = None;
            }
            Err(error) => self.error = Some(error),
        }
    }
}

#[derive(Default)]
pub struct MatchList {
    pub total: usize,
    pub items: Vec<Match>,
}

/// Everything loaded for one identity; dropped whole on sign-out.
#[derive(Default)]
pub struct Data {
    pub profile: Remote<Profile>,
    pub dashboard: Remote<Dashboard>,
    pub matches: Remote<MatchList>,
    pub detail: Remote<MatchDetail>,
    pub agents: Remote<Agents>,
    pub maps: Remote<Maps>,
    pub combat: Remote<Combat>,
    pub progress: Remote<Progress>,
    pub analytics: Remote<Analytics>,
    pub insights: Remote<Insights>,
    pub search: Remote<PlayerSearch>,
    pub player: Remote<PublicPlayer>,
    pub pro: Remote<Pro>,
    pub riot: Remote<RiotLink>,
    pub fetching: Fetching,
    pub teammates: Remote<Teammates>,
    /// The player's own card, both sides.
    pub card: Faces,
}

/// New matches on their way from Riot.
#[derive(Default)]
pub enum Fetching {
    #[default]
    Idle,
    /// How many have arrived so far.
    Going(u32),
    Failed(ApiError),
}

impl Data {
    /// What an active Pro member picked for their own profile.
    pub fn pro_look(&self) -> Option<&ProPrefs> {
        self.pro.data.as_ref().filter(|pro| pro.active).map(|pro| &pro.prefs)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub enum Page {
    #[default]
    Overview,
    /// The session being played, as far as Riot lets apps follow it.
    Live,
    Matches,
    Match(String),
    Agents,
    Maps,
    Weapons,
    Progress,
    /// Every generated observation, reached from Overview and Progress.
    Insights,
    /// Level, missions, badges and mastery.
    Grind,
    Goals,
    Players,
    /// Friends who agreed to share the matches played together.
    Teammates,
    Player(String),
    /// The signed-in player beside another.
    Compare(String),
    Settings,
    /// The player's matches as a film, over the whole window.
    Story,
    /// The player's own card.
    Card,
    /// Shown once, after the first sign-in.
    Welcome,
}

impl Page {
    /// The menu. Each entry opens on the first of its [`Self::tabs`].
    pub const NAV: [(Self, &'static str); 6] = [
        (Self::Overview, "Home"),
        (Self::Matches, "Matches"),
        (Self::Agents, "Stats"),
        (Self::Goals, "Goals"),
        (Self::Players, "Players"),
        (Self::Settings, "Settings"),
    ];

    /// The menu entry a page belongs to.
    pub fn section(&self) -> Self {
        match self {
            Self::Match(_) | Self::Live => Self::Matches,
            Self::Maps | Self::Weapons | Self::Progress | Self::Insights => Self::Agents,
            Self::Card | Self::Story => Self::Overview,
            Self::Grind => Self::Goals,
            Self::Teammates | Self::Player(_) | Self::Compare(_) => Self::Players,
            other => other.clone(),
        }
    }

    /// The pages side by side under one menu entry, on those pages only.
    pub fn tabs(&self) -> &'static [(Self, &'static str)] {
        static MATCHES: [(Page, &str); 2] = [(Page::Matches, "Played"), (Page::Live, "Playing now")];
        static STATS: [(Page, &str); 4] =
            [(Page::Agents, "Agents"), (Page::Maps, "Maps"), (Page::Weapons, "Weapons"), (Page::Progress, "Rank")];
        static GOALS: [(Page, &str); 2] = [(Page::Goals, "Your goals"), (Page::Grind, "Level and badges")];
        static PLAYERS: [(Page, &str); 2] = [(Page::Players, "Find a player"), (Page::Teammates, "Teammates")];
        [&MATCHES[..], &STATS, &GOALS, &PLAYERS]
            .into_iter()
            .find(|tabs| tabs.iter().any(|(page, _)| page == self))
            .unwrap_or_default()
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MatchFilter {
    pub result: Option<MatchResult>,
    pub mode: Option<String>,
    pub agent: Option<String>,
    pub map: Option<String>,
}

impl MatchFilter {
    pub fn accepts(&self, game: &Match) -> bool {
        self.result.is_none_or(|r| r == game.result)
            && self.mode.as_ref().is_none_or(|m| *m == game.mode)
            && self.agent.as_ref().is_none_or(|a| *a == game.agent)
            && self.map.as_ref().is_none_or(|m| *m == game.map)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sort {
    pub column: usize,
    pub descending: bool,
}

impl Default for Sort {
    /// Most played first.
    fn default() -> Self {
        Self { column: 1, descending: true }
    }
}

/// The goal being set up on the Goals page.
#[derive(Default)]
pub struct Draft {
    pub kind: Kind,
    /// `None` until the player changes the suggestion.
    pub target: Option<f64>,
}

/// What is known about the game itself.
#[derive(Debug, Clone, Copy, Default)]
pub struct Play {
    /// Whether the player lets Companion notice the game at all.
    pub watching: bool,
    pub running: bool,
    /// When the current or latest session was first noticed.
    pub since: Option<i64>,
}

/// Choices that survive moving between pages.
#[derive(Default)]
pub struct View {
    pub page: Page,
    pub period: Period,
    pub filter: MatchFilter,
    pub agent_sort: Sort,
    pub map_sort: Sort,
    pub search: String,
    pub goal: Draft,
    /// Show the whole climb rather than the last three months of it.
    pub whole_climb: bool,
    pub match_tab: MatchTab,
    /// Which round of the open match is shown, from 0.
    pub round: usize,
    pub replay: Replay,
    pub filming: Filming,
    pub telling: Telling,
    /// The player's card shows its back.
    pub card_over: bool,
    /// Who and what stands on the stage of the Agents and Maps pages; the most
    /// played until the player picks.
    pub agent: Option<String>,
    pub map: Option<String>,
    pub weapon: Option<String>,
    /// The stats pages show every number rather than the few that matter most.
    pub all_numbers: bool,
    pub fights: Fights,
    pub mates: Mates,
    /// The welcome has moved on to setting a goal.
    pub welcome_goal: bool,
}

/// What is going on with teammates.
#[derive(Default)]
pub struct Mates {
    /// Whose matches are shown; the first until the player picks.
    pub picked: Option<String>,
    /// A friend's code, as typed.
    pub code: String,
    /// The player's own new code.
    pub invite: Option<Invite>,
    /// How adding or removing someone went.
    pub note: Option<String>,
    pub waiting: bool,
    /// Asked whether to stop sharing.
    pub parting: bool,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Outcomes {
    #[default]
    Both,
    Kills,
    Deaths,
}

/// Which kills and deaths are shown on a map.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Fights {
    pub outcomes: Outcomes,
    /// Attacking, defending or both.
    pub attacking: Option<bool>,
}

/// How far the player's story has been told.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Telling {
    pub scene: usize,
    /// Since the scene began.
    pub seconds: f32,
    pub paused: bool,
}

/// Where the replay of the picked round stands.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Replay {
    /// Milliseconds into the round, or nothing to open at the first moment.
    pub at: Option<f32>,
    pub playing: bool,
    pub speed: f32,
    /// Whose way is drawn, by position in the lobby. The member's otherwise.
    pub follow: Option<usize>,
    /// Draw everyone's way since the moment before.
    pub ways: bool,
    /// Write the parts of the map on it.
    pub places: bool,
    /// Look closer at whatever is going on.
    pub close: bool,
}

impl Default for Replay {
    fn default() -> Self {
        Self { at: None, playing: false, speed: 2.0, follow: None, ways: true, places: false, close: false }
    }
}

impl Replay {
    /// Another round opens at its own first moment.
    pub fn rewound(self) -> Self {
        Self { at: None, playing: false, ..self }
    }
}

/// The video of a round, if one was asked for.
#[derive(Default)]
pub enum Filming {
    #[default]
    Idle,
    /// How much is done, from 0 to 1.
    Making {
        part: f32,
        stop: Stop,
    },
    Saved(PathBuf),
    Failed(VideoError),
}

/// Ends the work it was handed to once nobody waits for it.
#[derive(Default)]
pub struct Stop(pub Arc<AtomicBool>);

impl Drop for Stop {
    fn drop(&mut self) {
        self.0.store(true, Ordering::Relaxed);
    }
}

/// The parts of an open match.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum MatchTab {
    #[default]
    Overview,
    Scoreboard,
    Rounds,
    YourStats,
}

/// Something the user did. Pages push these; `App` carries them out.
#[derive(Debug, Clone, PartialEq)]
pub enum Action {
    Go(Page),
    Refresh,
    SetPeriod(Period),
    ShowWholeClimb(bool),
    ShowMatchTab(MatchTab),
    ShowRound(usize),
    SetReplay(Replay),
    Tell(Telling),
    TurnCard,
    PickAgent(String),
    PickMap(String),
    PickWeapon(String),
    ShowAllNumbers(bool),
    ShowFights(Fights),
    /// Opens the website, where Riot sign-in happens.
    ManageRiot,
    PickTeammate(String),
    MakeInvite,
    JoinTeammate,
    AskToPart(bool),
    RemoveTeammate(String),
    LoadOlderMatches,
    Search,
    SignIn,
    CancelSignIn,
    OpenBrowserAgain,
    ViewSample,
    LeaveSample,
    SignOut,
    SetPublic(bool),
    SetGoal(Goal),
    RemoveGoal(Kind),
    ShowExampleRecap,
    Share(Subject),
    StopSharing,
    CopyPicture,
    SavePicture,
    ShowFile(PathBuf),
    /// Make a video of the round being replayed.
    SaveFilm,
    StopFilm,
    ChooseFirstGoal,
    FinishWelcome,
    SettingsChanged,
    CheckForUpdate,
    InstallUpdate,
    UpdateLater,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refresh_failure_keeps_old_data() {
        let mut remote = Remote::default();
        remote.finish(Ok(1));
        remote.begin();
        remote.finish(Err(ApiError::Offline));
        assert_eq!(remote.data, Some(1));
        assert_eq!(remote.error, Some(ApiError::Offline));
        assert!(!remote.untouched());
    }
}
