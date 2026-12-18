//! Exact placement and undo (SYS-03, T-02, Section 50).
//!
//! A building may stand at any angle: `PlaceBuildingAt` gives its front
//! centre and the way its front faces. Its true corners are kept here (and
//! on its footprint in the graph, which the exact overlap and way checks
//! use); the footprint's box still encloses it for everything that only
//! needs a rough extent.
//!
//! Undo and redo are a player's tool, not part of the world: `EditHistory`
//! keeps the world as it was before each build, and puts it back exactly.
//! It only works while nothing else has happened since, so moving a house
//! never rewinds the clock or anyone's decisions: once time moves on, or any
//! other change is made, the history is gone.

use crate::world::{Command, World};
use ec_sim_core::ids::BuildingId;
use ec_sim_core::{persist_struct, Dec, DecodeError, Enc, PosMm, StateHasher};

/// Where a building placed at any angle stands.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Placed {
    pub building: BuildingId,
    /// Its front centre.
    pub front: PosMm,
    /// The way its front faces, as the command gave it.
    pub face: (i64, i64),
    /// Its corners in order round it (front left, front right, back right,
    /// back left), as they were when it was built.
    pub corners: Vec<PosMm>,
}
persist_struct!(Placed {
    building,
    front,
    face,
    corners
});

/// Every building placed with `PlaceBuildingAt`, in building order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Placement {
    pub placed: Vec<Placed>,
}
persist_struct!(Placement { placed });

pub(crate) fn wanted(w: &World) -> bool {
    !w.placement.placed.is_empty()
}

pub(crate) fn save_chunk(w: &World) -> String {
    let mut e = Enc::new();
    e.put(&w.placement);
    e.nl();
    e.finish()
}

pub(crate) fn load_chunk(s: &str) -> Result<Placement, DecodeError> {
    let p: Placement = Dec::new(s).get()?;
    if let Some(bad) = p.placed.iter().find(|x| x.corners.len() != 4) {
        return Err(DecodeError(format!(
            "placement of {} has {} corners, not 4",
            bad.building,
            bad.corners.len()
        )));
    }
    Ok(p)
}

impl World {
    /// Puts the true corners of turned buildings back on their footprints
    /// (the graph keeps only their boxes).
    pub(crate) fn placement_after_load(&mut self) -> Result<(), DecodeError> {
        for p in &self.placement.placed {
            let Some(f) = self
                .graph
                .footprints
                .iter_mut()
                .find(|f| f.building == p.building)
            else {
                return Err(DecodeError(format!(
                    "placement of {} has no footprint",
                    p.building
                )));
            };
            let c = [p.corners[0], p.corners[1], p.corners[2], p.corners[3]];
            let shaped = ec_sim_geography::graph::Footprint::from_corners(p.building, c);
            if (shaped.min, shaped.max) != (f.min, f.max) {
                return Err(DecodeError(format!(
                    "placement of {} does not match its footprint",
                    p.building
                )));
            }
            f.turn = shaped.turn;
        }
        Ok(())
    }

    /// Each placement record matches its footprint, and every turned
    /// footprint has one.
    pub(crate) fn placement_violations(&self) -> Vec<String> {
        let mut v = Vec::new();
        for p in &self.placement.placed {
            let Some(f) = self
                .graph
                .footprints
                .iter()
                .find(|f| f.building == p.building)
            else {
                v.push(format!("{} has a placement but no footprint", p.building));
                continue;
            };
            let same = p.corners.len() == 4 && {
                let c = [p.corners[0], p.corners[1], p.corners[2], p.corners[3]];
                let shaped = ec_sim_geography::graph::Footprint::from_corners(p.building, c);
                (shaped.min, shaped.max, shaped.turn) == (f.min, f.max, f.turn)
            };
            if !same {
                v.push(format!(
                    "{}'s footprint is not where it was placed",
                    p.building
                ));
            }
        }
        for f in self.graph.footprints.iter().filter(|f| f.turn.is_some()) {
            if !self
                .placement
                .placed
                .iter()
                .any(|p| p.building == f.building)
            {
                v.push(format!("{} is turned but has no placement", f.building));
            }
        }
        v
    }
}

/// Build commands that undo can take back.
pub fn undoable(c: &Command) -> bool {
    matches!(
        c,
        Command::PlaceBuilding { .. }
            | Command::PlaceBuildingAt { .. }
            | Command::PlaceBuildingFree { .. }
            | Command::BuildRoad { .. }
            | Command::RemoveRoad { .. }
            | Command::BuildRailway { .. }
            | Command::BuildFloodDefence { .. }
            | Command::RemoveFloodDefence { .. }
            | Command::AddField { .. }
            | Command::PlaceTemporaryAccess { .. }
            | Command::RemoveTemporaryAccess { .. }
            | Command::ZoneFrontage { .. }
            | Command::DevelopPlot { .. }
            | Command::DevelopZone { .. }
            | Command::Unzone { .. }
            | Command::NameStreet { .. }
            | Command::SetFloorRaise { .. }
            | Command::SplitPlot { .. }
            | Command::JoinPlots { .. }
            | Command::StartProject { .. }
            | Command::BuildCastle { .. }
            | Command::AddCastlePiece { .. }
            | Command::FoundRuin { .. }
            | Command::RestoreCastle { .. }
            | Command::ReopenCastle { .. }
            | Command::PaintBuilding { .. }
            | Command::ProtectBuilding { .. }
            | Command::Demolish { .. }
            | Command::ClearArea { .. }
            | Command::ReplaceBuildings { .. }
            | Command::DesignRoad { .. }
            | Command::PlaceProp { .. }
            | Command::MoveProp { .. }
            | Command::RemoveProp { .. }
            | Command::PropLine { .. }
            | Command::PaintGround { .. }
            | Command::AddModule { .. }
            | Command::HedgehogGap { .. }
            | Command::FenceGardens { .. }
            | Command::RemoveModule { .. }
            | Command::FinishProject { .. }
    )
}

/// How many builds undo remembers.
pub const UNDO_STEPS: usize = 30;

/// One build that can be taken back: the world just before it, and what it
/// was.
#[derive(Clone, Debug)]
struct Edit {
    before: String,
    command: Command,
    /// What it did, as the player was told ("built Cottage 2").
    what: String,
}

/// A player's undo and redo of builds (SYS-03). Not part of the world: a
/// world saved and loaded starts with no history, and nothing here changes
/// how the world runs.
#[derive(Clone, Debug, Default)]
pub struct EditHistory {
    undo: Vec<Edit>,
    redo: Vec<Command>,
    /// The world's hash when the history was last brought up to date: any
    /// other change since (the clock, a setting) makes it stale.
    expect: Option<u64>,
}

impl EditHistory {
    pub fn new() -> EditHistory {
        EditHistory::default()
    }

    /// Builds that can be undone now, newest last (as far as the history
    /// knows: `undo` checks the world has not changed since).
    pub fn undo_len(&self) -> usize {
        self.undo.len()
    }

    pub fn redo_len(&self) -> usize {
        self.redo.len()
    }

    /// The build undo would take back, if any.
    pub fn last(&self) -> Option<&Command> {
        self.undo.last().map(|e| &e.command)
    }

    /// Forgets everything.
    pub fn clear(&mut self) {
        self.undo.clear();
        self.redo.clear();
    }

    /// Is the history still about this world as it stands?
    fn current(&mut self, w: &World) -> bool {
        let ok = self.expect == Some(w.state_hash());
        if !ok {
            self.clear();
        }
        ok
    }

    /// Submits a command through the history. A build that is accepted can
    /// be undone; any other accepted change ends the history (undo cannot
    /// reach past it). A refused command changes only the journal, which
    /// undo takes back with the build before it.
    pub fn submit(&mut self, w: &mut World, c: Command) -> Result<String, String> {
        let before = w.save_string();
        if self.expect != Some(StateHasher::of(before.as_bytes())) {
            self.clear();
        }
        let r = w.submit(c.clone());
        if let Ok(m) = &r {
            if undoable(&c) {
                let what = m.split(';').next().unwrap_or(m).trim().to_string();
                self.undo.push(Edit {
                    before,
                    command: c,
                    what,
                });
                if self.undo.len() > UNDO_STEPS {
                    self.undo.remove(0);
                }
                self.redo.clear();
            } else {
                self.clear();
            }
        }
        self.expect = Some(w.state_hash());
        r
    }

    /// Takes back the last build: the world goes back exactly to how it
    /// was before it.
    pub fn undo(&mut self, w: &mut World) -> Result<String, String> {
        if !self.current(w) {
            return Err(stale());
        }
        let Some(e) = self.undo.pop() else {
            return Err("Nothing to undo".into());
        };
        let back = World::load_string(&e.before)
            .map_err(|x| format!("Could not undo: the saved step would not load ({x})"))?;
        *w = back;
        self.redo.push(e.command);
        self.expect = Some(w.state_hash());
        Ok(format!("Undone: {}", e.what))
    }

    /// Does the last undone build again.
    pub fn redo(&mut self, w: &mut World) -> Result<String, String> {
        if !self.current(w) {
            return Err(stale());
        }
        let Some(c) = self.redo.pop() else {
            return Err("Nothing to redo".into());
        };
        let keep = std::mem::take(&mut self.redo);
        let r = self.submit(w, c);
        if r.is_ok() {
            self.redo = keep;
        }
        r.map(|m| format!("Redone: {m}"))
    }

    /// Takes back the last build and makes `change` of it instead (a nudge
    /// or a turn of a building just placed). If the changed build is
    /// refused, nothing changes and the refusal is returned.
    pub fn amend(
        &mut self,
        w: &mut World,
        change: impl FnOnce(&Command) -> Option<Command>,
    ) -> Result<String, String> {
        if !self.current(w) {
            return Err(stale());
        }
        let Some(last) = self.undo.last() else {
            return Err("Nothing just built to change".into());
        };
        let Some(next) = change(&last.command) else {
            return Err("That cannot be changed that way".into());
        };
        let mut trial = World::load_string(&last.before)
            .map_err(|x| format!("Could not change it: the saved step would not load ({x})"))?;
        let m = trial.submit(next.clone())?;
        let before = self.undo.pop().map(|e| e.before).unwrap_or_default();
        *w = trial;
        self.undo.push(Edit {
            before,
            command: next,
            what: m.split(';').next().unwrap_or(&m).trim().to_string(),
        });
        self.redo.clear();
        self.expect = Some(w.state_hash());
        Ok(m)
    }
}

fn stale() -> String {
    "Nothing to undo now: time has moved on or something else has changed since the last build (pause before building to keep undo)".into()
}

/// A placing command moved by (dx, dy) mm.
pub fn nudged(c: &Command, dx: i64, dy: i64) -> Option<Command> {
    let mut c = c.clone();
    match &mut c {
        Command::PlaceBuilding { front, .. }
        | Command::PlaceBuildingAt { front, .. }
        | Command::PlaceBuildingFree { front, .. } => {
            front.x += dx;
            front.y += dy;
            Some(c)
        }
        _ => None,
    }
}
