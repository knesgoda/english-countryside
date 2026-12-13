//! Switching who pays for public works, with a preview first (SYS-16
//! modes, T-11 at G3: "switching to constrained settings uses a preview and
//! consistent state"; PRD: "Change mode/responsibility during save with
//! warnings for debt, reactivation of restrictions and active services;
//! reconcile exact state without cheating/invalid stock. No irreversible
//! switch without preview.").
//!
//! The preview is made by switching a copy of the world with the same
//! command the player would give, so what it shows is what the switch does:
//! the money it moves, each council's account before and after, what starts
//! or stops applying, and which parts of the world change at all (the
//! public works book, the ledger and the journal; never people, homes,
//! stock or journeys). The copy's state hash is kept: the real switch,
//! made on the same world, must come to the same hash.

use crate::works::WorksMode;
use crate::world::{Command, World};

/// The parts of the world the switch may change: the public works book,
/// the ledger, the councils' books and the journal. Shops, businesses,
/// orders, households' budgets and everything else stay as they are.
pub const SWITCH_CHANGES: [&str; 4] = ["works", "ledger", "council books", "journal"];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModePreview {
    pub from: WorksMode,
    pub to: WorksMode,
    pub grant_p: i64,
    /// Each council (the parish first): name, account now, after.
    pub accounts: Vec<(String, i64, i64)>,
    /// Money the switch moves: to whom, how much, why.
    pub moves: Vec<(String, i64, String)>,
    /// What the player reads: what cannot be undone and warnings first,
    /// then what starts or stops applying, the accounts, and what stays.
    pub lines: Vec<String>,
    /// The parts of the saved world the switch changes (see
    /// [`SWITCH_CHANGES`]).
    pub changed: Vec<String>,
    /// The world's hash just after the switch, as previewed.
    pub after_hash: u64,
}

impl ModePreview {
    /// The same switch, with the same figures (what the player saw still
    /// holds).
    pub fn same_as(&self, o: &ModePreview) -> bool {
        self.from == o.from
            && self.to == o.to
            && self.accounts == o.accounts
            && self.moves == o.moves
            && self.lines == o.lines
    }

    /// Changes nothing but the public works book, the ledger and the
    /// journal.
    pub fn consistent(&self) -> bool {
        self.changed
            .iter()
            .all(|c| SWITCH_CHANGES.contains(&c.as_str()))
    }
}

impl World {
    /// What switching public works to `mode` would do, made by switching a
    /// copy. Refused if public works are in that mode already, or the
    /// switch itself would be refused.
    pub fn preview_public_works(
        &self,
        mode: WorksMode,
        grant_p: i64,
    ) -> Result<ModePreview, String> {
        let from = self.works.mode;
        if from == mode {
            return Err(format!("public works are already {}", mode.label()));
        }
        let mut trial = self.clone();
        trial.submit(Command::SetPublicWorks { mode, grant_p })?;
        let accts = self.council_accounts();
        let accounts: Vec<(String, i64, i64)> = accts
            .iter()
            .map(|a| (self.council_label(*a), self.balance(*a), trial.balance(*a)))
            .collect();
        let moves: Vec<(String, i64, String)> = trial
            .ledger
            .iter()
            .skip(self.ledger.len())
            .map(|e| (trial.council_label(e.to), e.amount, e.reason.clone()))
            .collect();
        let changed = changed_parts(self, &trial);
        let pounds = |p: i64| self.pounds_of_day(p);
        let mut lines = vec![format!(
            "Who pays for public works: {} to {}",
            from.label(),
            to_words(mode)
        )];
        // What cannot be undone, and warnings, first.
        for (who, p, why) in &moves {
            if why.contains("start-up grant") {
                lines.push(format!(
                    "Once only: {who} gets the county's start-up grant of {} now; switching back does not repay it, and switching again does not pay it twice",
                    pounds(*p)
                ));
            }
        }
        if mode == WorksMode::Management {
            for (i, (name, _, after)) in accounts.iter().enumerate() {
                if *after < 0 {
                    lines.push(format!(
                        "Warning: {name} would be {} overdrawn: its works and repairs wait until it is back in credit",
                        pounds(-after)
                    ));
                }
                let held = self.works_held_p(accts[i]);
                if held > 0 {
                    lines.push(format!(
                        "Warning: {} of {name}'s account is held for works under way, and it pays for them itself from now",
                        pounds(held)
                    ));
                }
            }
            lines.push(
                "From now: a public work a council cannot pay for is refused before anything is built (no borrowing yet)"
                    .into(),
            );
            if self.condition.on {
                lines.push(
                    "Repairs to public buildings and streets are paid by their council, and wait while it cannot pay"
                        .into(),
                );
            }
            lines.push(
                "Only council homes can be redeveloped by you; other homes are their owners' to change"
                    .into(),
            );
            if self.housing.on && self.tenure.on {
                lines.push(
                    "Housing support starts acting: Universal Credit, Pension Credit, possession for arrears and the homelessness duty"
                        .into(),
                );
            }
            if self.grants.on {
                lines.push("Grants are offered toward public works and school places".into());
            }
            if !self.delegation.councils.is_empty() {
                lines.push("Delegates meet each payday and decide within their limits".into());
            }
        } else {
            lines.push(match mode {
                WorksMode::Creative => {
                    "From now: the Creative subsidy pays for public works and repairs; nothing is refused for want of money".to_string()
                }
                _ => "From now: building costs nothing and nothing is recorded".to_string(),
            });
            if from == WorksMode::Management {
                lines.push(
                    "The councils keep their accounts as they are; a start-up grant already paid is not taken back"
                        .into(),
                );
                if self.housing.on && self.tenure.on {
                    lines.push(
                        "Housing support stops acting until Management again (state support meets housing costs in full)"
                            .into(),
                    );
                }
                if self.grants.on {
                    lines.push("No grants are offered".into());
                }
                if !self.delegation.councils.is_empty() {
                    lines.push("Delegates do not meet".into());
                }
            }
        }
        for (name, now, after) in &accounts {
            let name = capitalised(name);
            if now == after {
                lines.push(format!("{name}'s account: {} (unchanged)", pounds(*now)));
            } else {
                lines.push(format!(
                    "{name}'s account: {} now, {} after",
                    pounds(*now),
                    pounds(*after)
                ));
            }
        }
        let people = self
            .residents
            .iter()
            .filter(|r| r.state != crate::model::ResState::Gone)
            .count();
        lines.push(format!(
            "Nothing else changes: {people} people, {} buildings, every shop's stock and every journey as they are",
            self.buildings.len()
        ));
        Ok(ModePreview {
            from,
            to: mode,
            grant_p,
            accounts,
            moves,
            lines,
            changed,
            after_hash: trial.state_hash(),
        })
    }
}

/// "the parish" as the first word of a line.
fn capitalised(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_uppercase().chain(c).collect(),
        None => String::new(),
    }
}

fn to_words(m: WorksMode) -> &'static str {
    match m {
        WorksMode::Off => "off (free and unrecorded)",
        WorksMode::Creative => "Creative (the subsidy pays)",
        WorksMode::Management => "Management (the councils pay)",
    }
}

/// Which parts of the saved world differ between `a` and `b`, by save part;
/// the economy part is split into shops and the ledger, and the finance and
/// region parts into the councils' books (and money) and the rest, so a switch that moves money
/// can be told from one that touches stock or trade.
fn changed_parts(a: &World, b: &World) -> Vec<String> {
    use ec_sim_core::Enc;
    let before = crate::persist::chunks(a);
    let after = crate::persist::chunks(b);
    let mut out = Vec::new();
    let enc_shops = |w: &World| {
        let mut e = Enc::new();
        e.vec(&w.shops);
        e.finish()
    };
    let enc_ledger = |w: &World| {
        let mut e = Enc::new();
        e.vec(&w.ledger);
        e.finish()
    };
    // The region part without its councils' money (their cash and books).
    let enc_region = |w: &World| {
        let mut r = w.region.clone();
        for c in r.councils.iter_mut() {
            c.cash_p = 0;
            c.week = Default::default();
            c.last_week = Default::default();
        }
        let mut e = Enc::new();
        e.put(&r);
        e.finish()
    };
    let councils_money = |w: &World| {
        w.region
            .councils
            .iter()
            .map(|c| (c.cash_p, c.week.clone(), c.last_week.clone()))
            .collect::<Vec<_>>()
    };
    // The finance part without the councils' books.
    let enc_trade = |w: &World| {
        let mut f = w.finance.clone();
        f.parish = Default::default();
        let mut e = Enc::new();
        e.put(&f);
        e.finish()
    };
    for (n, t) in &after {
        if before.iter().find(|(m, _)| m == n).map(|x| &x.1) == Some(t) {
            continue;
        }
        match *n {
            "economy" => {
                if enc_shops(a) != enc_shops(b) {
                    out.push("shops".to_string());
                }
                if enc_ledger(a) != enc_ledger(b) {
                    out.push("ledger".to_string());
                }
            }
            "finance" => {
                if enc_trade(a) != enc_trade(b) {
                    out.push("finance".to_string());
                }
                if a.finance.parish != b.finance.parish {
                    out.push("council books".to_string());
                }
            }
            "region" => {
                if enc_region(a) != enc_region(b) {
                    out.push("region".to_string());
                }
                if councils_money(a) != councils_money(b)
                    && !out.iter().any(|x| x == "council books")
                {
                    out.push("council books".to_string());
                }
            }
            _ => out.push(n.to_string()),
        }
    }
    for (n, _) in before
        .iter()
        .filter(|(n, _)| !after.iter().any(|(m, _)| m == n))
    {
        out.push(n.to_string());
    }
    out
}
