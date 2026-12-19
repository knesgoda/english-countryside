//! The authoritative world: state, scheduler, commands, journal, save/load.

use crate::geo::{CrossingKind, EdgeKind, Graph, Junctions, Road, Sign};
use crate::model::*;
use crate::settlement::{KinSpec, MemberSpec, Settlement};
use ec_sim_core::ids::*;
use ec_sim_core::{persist_unit_enum, Dec, DecodeError, Enc, Persist, PosMm, StateHasher, Tick};
use std::collections::BTreeMap;

pub const SAVE_MAGIC: &str = "ECSAVE";
pub const SAVE_VERSION: u32 = 2;

/// Who is allowed to complete motion steps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MotionAuthority {
    /// The simulation completes each step after a fixed deterministic duration.
    /// Used by headless runs and by the placeholder view.
    StandIn,
    /// A mapped authored art event must confirm each step via a journaled
    /// `Command::ConfirmMotion`. The transition applied is identical.
    External,
}
persist_unit_enum!(MotionAuthority { StandIn = 0, External = 1 });

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    /// Day boundary; hands each household its own dawn planning event.
    PlanDay {
        day: u64,
    },
    /// A household (and relatives not yet planned) plans its day.
    PlanHousehold {
        household: HouseholdId,
        day: u64,
    },
    /// A care trip failed: the household and its relatives replan from now.
    Replan {
        household: HouseholdId,
    },
    Depart {
        resident: ResidentId,
        /// The plan this departure belongs to (`Resident::plan_gen`).
        stamp: u64,
        idx: u32,
    },
    Arrive {
        resident: ResidentId,
        seq: u64,
    },
    ShipmentDue {
        shipment: ShipmentId,
    },
    MotionDone {
        shipment: ShipmentId,
        phase: Phase,
        attempt: u32,
    },
    CartNode {
        cart: CartId,
        seq: u64,
    },
    RepairStart {
        repair: RepairId,
    },
    RepairEnd {
        repair: RepairId,
    },
    /// Periodic check for households arriving from the region.
    SettlementTick,
    /// Nightly economy round (20:00): shops review stock and order.
    EconomyDay {
        day: u64,
    },
    /// Weekly payday (Friday 18:00): wages, pensions, rent, tax, rates.
    Payday {
        day: u64,
    },
    /// The wholesaler's wagon leaves an ordered crate at the county road.
    ConsignmentDue {
        order: OrderId,
    },
    /// Nightly lifecycle round (02:00): birthdays, deaths and births
    /// (villagers' lifecycle). Schedules `LifeHomes` for the rest.
    LifeDay {
        day: u64,
    },
    /// Second half of the night's round, 30 s later: couples, leaving
    /// home, homes for those waiting, carers.
    LifeHomes {
        day: u64,
    },
    /// The county bus leaves the towns on its timetabled run (hour 6 to 19).
    BusLeave {
        day: u64,
        hour: u64,
    },
    /// A bus run reaches its next point (the boundary, a stop, the towns).
    BusStep {
        run: u32,
        step: u64,
    },
    /// Someone waiting at a village stop since `since` decides whether to
    /// keep waiting.
    BusWait {
        resident: ResidentId,
        since: Tick,
    },
    /// A car or bus reaches its next stop line, or tries again to enter the
    /// junction it waits at.
    TrafficStep {
        mover: MoverId,
        step: u64,
    },
    /// Traffic lights at a junction check whether to change.
    LightsStep {
        junction: JunctionId,
        step: u64,
    },
    /// Someone on foot reaches the kerb at a junction crossing, or looks
    /// again while waiting there.
    WalkStep {
        resident: ResidentId,
        step: u64,
    },
    /// Pedestrian lights (without traffic lights) at a junction change.
    PelicanStep {
        junction: JunctionId,
        step: u64,
    },
    /// Each surgery's receptionist works through the requests for
    /// appointments (08:05; weekdays only). Repeats daily.
    GpList {
        day: u64,
    },
    /// The start of a booked appointment: is the patient there, and the GP?
    Consult {
        request: u32,
    },
    /// A fire breaks out in a home (drawn in the night: Section 33).
    FireStart {
        place: PlaceId,
    },
    /// A fire's clock: the 999 call, control sending an engine, a call
    /// waiting for one, repairs done.
    FireStep {
        fire: u32,
        step: u64,
    },
    /// The night's draw of which homes catch fire today.
    FireDraw {
        day: u64,
    },
    /// Someone is taken ill (drawn in the night: Section 34).
    MedicalStart {
        resident: ResidentId,
    },
    /// A 999 medical call's clock: the call, a crew free to go, ready to
    /// come home from hospital.
    MedicalStep {
        call: u32,
        step: u64,
    },
    /// The night's draw of who is taken ill today.
    MedicalDraw {
        day: u64,
    },
    /// A train is due to leave the towns for the villages (Section 35).
    TrainLeave {
        leaves: Tick,
    },
    /// A train's clock: into a station, away from it, back in the towns.
    TrainStep {
        run: u32,
        step: u64,
    },
    /// Someone has waited a long time for a train.
    RailWait {
        resident: ResidentId,
        since: Tick,
    },
    /// A metro train or tram is due to leave a line's end (Section 46).
    LineLeave {
        line: u32,
        dir: u8,
        leaves: Tick,
    },
    /// A line run's clock: into a stop, away from it.
    LineStep {
        run: u32,
        step: u64,
    },
    /// Someone has waited a long time on a platform.
    LineWait {
        resident: ResidentId,
        since: Tick,
    },
    /// A suspended line restarts (if `at` is still when it is due to).
    LineResume {
        line: u32,
        at: Tick,
    },
    /// A collision case's clock: the 999 call, calls waiting for a vehicle,
    /// someone ready to leave hospital (SYS-27 COL-03).
    CaseStep {
        case: CaseId,
        step: u64,
    },
    /// An ambulance, police car or animal rescue van moves on to its next
    /// stage.
    ResponderStep {
        unit: ResponderId,
        step: u64,
    },
    /// The weather is worked out again (every half hour while it is on).
    WeatherStep {
        step: u64,
    },
    /// The brooks are worked out again (every half hour once there is one).
    WaterStep {
        step: u64,
    },
    /// The fields are worked out again and the farm work handed out (every
    /// half hour once there is a field).
    FarmStep {
        step: u64,
    },
    /// A funeral starts (heritage): who is there, then the burial or
    /// cremation.
    Funeral {
        id: u32,
    },
    /// The night survey of the buildings (heritage, SYS-14): parts past
    /// their lives are put in hand. Repeats daily while records are kept.
    Upkeep {
        day: u64,
    },
    /// The county road reopens (if it is still shut until `at`).
    RoadOpen {
        at: u64,
    },
    /// The grain merchant's lorries call (if still due at `at`).
    GrainCollect {
        at: u64,
    },
    /// The day's visitors from the towns are drawn (if still due at `at`).
    VisitorsDraw {
        at: u64,
    },
    /// The night's draw of which mains break today (Section 45).
    UtilityDraw {
        day: u64,
    },
    /// Before families plan: schools without a supply shut for the day.
    UtilityMorning {
        day: u64,
    },
    /// A main or cable breaks.
    UtilityBreak {
        utility: crate::utilities::Utility,
        edge: EdgeId,
    },
    /// A fault's next stage (if `step` is still its latest).
    UtilityStep {
        fault: u32,
        step: u32,
    },
    /// A visiting party's next step (if `step` is still its latest).
    VisitStep {
        visit: u32,
        step: u64,
    },
    /// Noon: wild animals' births, deaths and leavings, and their next 24
    /// hours (T-34).
    WildDay {
        day: u64,
    },
    /// 07:00: zones left to themselves build a plot if homes are wanted
    /// (Section 51).
    ZoneDay {
        day: u64,
    },
    /// 06:30: phases of the masterplan whose day has come are built if
    /// they can be (Section 67).
    MasterplanDay {
        day: u64,
    },
    /// 03:30: the day's markets and fêtes are arranged (Section 68).
    CalendarDay {
        day: u64,
    },
    /// A market's or fête's next stage on `day` (gate check, opening,
    /// rounds, closing, wrap).
    CalendarStep {
        listing: u32,
        day: u64,
        stage: u32,
    },
    /// A trader's stall's next step (if `step` is still its latest).
    StallStep {
        stall: u32,
        step: u64,
    },
    /// 16:00: the builders' day on each project (Section 54).
    ProjectDay {
        day: u64,
    },
    /// 16:00: the masons' day on a castle's works (Section 58).
    CastleDay {
        day: u64,
    },
    /// The day's visitors to open castles are drawn (if still due at
    /// `at`; Section 59).
    LandmarkDraw {
        at: u64,
    },
    /// A castle visitors' party's next step (if `step` is still its latest).
    LandmarkStep {
        visit: u32,
        step: u64,
    },
}

impl Event {
    /// The event's kind, for profiles.
    pub fn name(&self) -> &'static str {
        match self {
            Event::PlanDay { .. } => "PlanDay",
            Event::PlanHousehold { .. } => "PlanHousehold",
            Event::Replan { .. } => "Replan",
            Event::Depart { .. } => "Depart",
            Event::Arrive { .. } => "Arrive",
            Event::ShipmentDue { .. } => "ShipmentDue",
            Event::MotionDone { .. } => "MotionDone",
            Event::CartNode { .. } => "CartNode",
            Event::RepairStart { .. } => "RepairStart",
            Event::RepairEnd { .. } => "RepairEnd",
            Event::SettlementTick => "SettlementTick",
            Event::EconomyDay { .. } => "EconomyDay",
            Event::Payday { .. } => "Payday",
            Event::ConsignmentDue { .. } => "ConsignmentDue",
            Event::LifeDay { .. } => "LifeDay",
            Event::LifeHomes { .. } => "LifeHomes",
            Event::BusLeave { .. } => "BusLeave",
            Event::BusStep { .. } => "BusStep",
            Event::BusWait { .. } => "BusWait",
            Event::TrafficStep { .. } => "TrafficStep",
            Event::LightsStep { .. } => "LightsStep",
            Event::WalkStep { .. } => "WalkStep",
            Event::PelicanStep { .. } => "PelicanStep",
            Event::GpList { .. } => "GpList",
            Event::Consult { .. } => "Consult",
            Event::FireStart { .. } => "FireStart",
            Event::FireStep { .. } => "FireStep",
            Event::FireDraw { .. } => "FireDraw",
            Event::UtilityDraw { .. } => "UtilityDraw",
            Event::UtilityMorning { .. } => "UtilityMorning",
            Event::UtilityBreak { .. } => "UtilityBreak",
            Event::UtilityStep { .. } => "UtilityStep",
            Event::MedicalStart { .. } => "MedicalStart",
            Event::MedicalStep { .. } => "MedicalStep",
            Event::MedicalDraw { .. } => "MedicalDraw",
            Event::TrainLeave { .. } => "TrainLeave",
            Event::TrainStep { .. } => "TrainStep",
            Event::RailWait { .. } => "RailWait",
            Event::LineLeave { .. } => "LineLeave",
            Event::LineStep { .. } => "LineStep",
            Event::LineWait { .. } => "LineWait",
            Event::LineResume { .. } => "LineResume",
            Event::CaseStep { .. } => "CaseStep",
            Event::ResponderStep { .. } => "ResponderStep",
            Event::WeatherStep { .. } => "WeatherStep",
            Event::WaterStep { .. } => "WaterStep",
            Event::FarmStep { .. } => "FarmStep",
            Event::Funeral { .. } => "Funeral",
            Event::Upkeep { .. } => "Upkeep",
            Event::RoadOpen { .. } => "RoadOpen",
            Event::GrainCollect { .. } => "GrainCollect",
            Event::VisitorsDraw { .. } => "VisitorsDraw",
            Event::VisitStep { .. } => "VisitStep",
            Event::WildDay { .. } => "WildDay",
            Event::ZoneDay { .. } => "ZoneDay",
            Event::MasterplanDay { .. } => "MasterplanDay",
            Event::CalendarDay { .. } => "CalendarDay",
            Event::CalendarStep { .. } => "CalendarStep",
            Event::StallStep { .. } => "StallStep",
            Event::ProjectDay { .. } => "ProjectDay",
            Event::CastleDay { .. } => "CastleDay",
            Event::LandmarkDraw { .. } => "LandmarkDraw",
            Event::LandmarkStep { .. } => "LandmarkStep",
        }
    }
}

impl Persist for Event {
    fn save(&self, e: &mut Enc) {
        match self {
            Event::PlanDay { day } => {
                e.tag("plan");
                e.u64(*day)
            }
            Event::PlanHousehold { household, day } => {
                e.tag("planhh");
                e.put(household);
                e.u64(*day)
            }
            Event::Replan { household } => {
                e.tag("replan");
                e.put(household)
            }
            Event::Depart {
                resident,
                stamp,
                idx,
            } => {
                e.tag("depart");
                e.put(resident);
                e.u64(*stamp);
                e.u32(*idx)
            }
            Event::Arrive { resident, seq } => {
                e.tag("arrive");
                e.put(resident);
                e.u64(*seq)
            }
            Event::ShipmentDue { shipment } => {
                e.tag("due");
                e.put(shipment)
            }
            Event::MotionDone {
                shipment,
                phase,
                attempt,
            } => {
                e.tag("motion");
                e.put(shipment);
                e.put(phase);
                e.u32(*attempt)
            }
            Event::CartNode { cart, seq } => {
                e.tag("cartnode");
                e.put(cart);
                e.u64(*seq)
            }
            Event::RepairStart { repair } => {
                e.tag("repstart");
                e.put(repair)
            }
            Event::RepairEnd { repair } => {
                e.tag("repend");
                e.put(repair)
            }
            Event::SettlementTick => e.tag("settle"),
            Event::EconomyDay { day } => {
                e.tag("econday");
                e.u64(*day)
            }
            Event::Payday { day } => {
                e.tag("payday");
                e.u64(*day)
            }
            Event::ConsignmentDue { order } => {
                e.tag("consign");
                e.put(order)
            }
            Event::LifeDay { day } => {
                e.tag("lifeday");
                e.u64(*day)
            }
            Event::LifeHomes { day } => {
                e.tag("lifehomes");
                e.u64(*day)
            }
            Event::BusLeave { day, hour } => {
                e.tag("busleave");
                e.u64(*day);
                e.u64(*hour)
            }
            Event::BusStep { run, step } => {
                e.tag("busstep");
                e.u32(*run);
                e.u64(*step)
            }
            Event::BusWait { resident, since } => {
                e.tag("buswait");
                e.put(resident);
                e.u64(*since)
            }
            Event::TrafficStep { mover, step } => {
                e.tag("traffic");
                e.put(mover);
                e.u64(*step)
            }
            Event::LightsStep { junction, step } => {
                e.tag("lights");
                e.put(junction);
                e.u64(*step)
            }
            Event::WalkStep { resident, step } => {
                e.tag("walk");
                e.put(resident);
                e.u64(*step)
            }
            Event::PelicanStep { junction, step } => {
                e.tag("pelican");
                e.put(junction);
                e.u64(*step)
            }
            Event::GpList { day } => {
                e.tag("gp_list");
                e.u64(*day)
            }
            Event::Consult { request } => {
                e.tag("consult");
                e.u32(*request)
            }
            Event::Upkeep { day } => {
                e.tag("upkeep");
                e.u64(*day)
            }
            Event::RoadOpen { at } => {
                e.tag("road_open");
                e.u64(*at)
            }
            Event::GrainCollect { at } => {
                e.tag("grain_collect");
                e.u64(*at)
            }
            Event::VisitorsDraw { at } => {
                e.tag("visitors_draw");
                e.u64(*at)
            }
            Event::UtilityDraw { day } => {
                e.tag("util_draw");
                e.u64(*day)
            }
            Event::UtilityMorning { day } => {
                e.tag("util_morning");
                e.u64(*day)
            }
            Event::UtilityBreak { utility, edge } => {
                e.tag("util_break");
                e.put(utility);
                e.put(edge)
            }
            Event::UtilityStep { fault, step } => {
                e.tag("util_step");
                e.u32(*fault);
                e.u32(*step)
            }
            Event::VisitStep { visit, step } => {
                e.tag("visit_step");
                e.u32(*visit);
                e.u64(*step)
            }
            Event::WildDay { day } => {
                e.tag("wild_day");
                e.u64(*day)
            }
            Event::ZoneDay { day } => {
                e.tag("zone_day");
                e.u64(*day)
            }
            Event::MasterplanDay { day } => {
                e.tag("masterplan_day");
                e.u64(*day)
            }
            Event::CalendarDay { day } => {
                e.tag("calendar_day");
                e.u64(*day)
            }
            Event::CalendarStep {
                listing,
                day,
                stage,
            } => {
                e.tag("calendar_step");
                e.u32(*listing);
                e.u64(*day);
                e.u32(*stage)
            }
            Event::StallStep { stall, step } => {
                e.tag("stall_step");
                e.u32(*stall);
                e.u64(*step)
            }
            Event::ProjectDay { day } => {
                e.tag("project_day");
                e.u64(*day)
            }
            Event::CastleDay { day } => {
                e.tag("castle_day");
                e.u64(*day)
            }
            Event::LandmarkDraw { at } => {
                e.tag("landmark_draw");
                e.u64(*at)
            }
            Event::LandmarkStep { visit, step } => {
                e.tag("landmark_step");
                e.u32(*visit);
                e.u64(*step)
            }
            Event::FireStart { place } => {
                e.tag("fire_start");
                e.put(place)
            }
            Event::FireStep { fire, step } => {
                e.tag("fire_step");
                e.u32(*fire);
                e.u64(*step)
            }
            Event::FireDraw { day } => {
                e.tag("fire_draw");
                e.u64(*day)
            }
            Event::MedicalStart { resident } => {
                e.tag("med_start");
                e.put(resident)
            }
            Event::MedicalStep { call, step } => {
                e.tag("med_step");
                e.u32(*call);
                e.u64(*step)
            }
            Event::MedicalDraw { day } => {
                e.tag("med_draw");
                e.u64(*day)
            }
            Event::TrainLeave { leaves } => {
                e.tag("train_leave");
                e.u64(*leaves)
            }
            Event::TrainStep { run, step } => {
                e.tag("train_step");
                e.u32(*run);
                e.u64(*step)
            }
            Event::RailWait { resident, since } => {
                e.tag("rail_wait");
                e.put(resident);
                e.u64(*since)
            }
            Event::LineLeave { line, dir, leaves } => {
                e.tag("line_leave");
                e.u32(*line);
                e.u32(*dir as u32);
                e.u64(*leaves)
            }
            Event::LineStep { run, step } => {
                e.tag("line_step");
                e.u32(*run);
                e.u64(*step)
            }
            Event::LineWait { resident, since } => {
                e.tag("line_wait");
                e.put(resident);
                e.u64(*since)
            }
            Event::LineResume { line, at } => {
                e.tag("line_resume");
                e.u32(*line);
                e.u64(*at)
            }
            Event::Funeral { id } => {
                e.tag("funeral");
                e.u32(*id)
            }
            Event::CaseStep { case, step } => {
                e.tag("case_step");
                e.put(case);
                e.u64(*step)
            }
            Event::ResponderStep { unit, step } => {
                e.tag("responder_step");
                e.put(unit);
                e.u64(*step)
            }
            Event::WeatherStep { step } => {
                e.tag("wx");
                e.u64(*step)
            }
            Event::WaterStep { step } => {
                e.tag("water");
                e.u64(*step)
            }
            Event::FarmStep { step } => {
                e.tag("farm");
                e.u64(*step)
            }
        }
    }
    fn load(d: &mut Dec) -> Result<Self, DecodeError> {
        Ok(match d.tag()? {
            "plan" => Event::PlanDay { day: d.u64()? },
            "planhh" => Event::PlanHousehold {
                household: d.get()?,
                day: d.u64()?,
            },
            "replan" => Event::Replan {
                household: d.get()?,
            },
            "depart" => Event::Depart {
                resident: d.get()?,
                stamp: d.u64()?,
                idx: d.u32()?,
            },
            "arrive" => Event::Arrive {
                resident: d.get()?,
                seq: d.u64()?,
            },
            "due" => Event::ShipmentDue { shipment: d.get()? },
            "motion" => Event::MotionDone {
                shipment: d.get()?,
                phase: d.get()?,
                attempt: d.u32()?,
            },
            "cartnode" => Event::CartNode {
                cart: d.get()?,
                seq: d.u64()?,
            },
            "repstart" => Event::RepairStart { repair: d.get()? },
            "repend" => Event::RepairEnd { repair: d.get()? },
            "settle" => Event::SettlementTick,
            "econday" => Event::EconomyDay { day: d.u64()? },
            "payday" => Event::Payday { day: d.u64()? },
            "consign" => Event::ConsignmentDue { order: d.get()? },
            "lifeday" => Event::LifeDay { day: d.u64()? },
            "lifehomes" => Event::LifeHomes { day: d.u64()? },
            "busleave" => Event::BusLeave {
                day: d.u64()?,
                hour: d.u64()?,
            },
            "busstep" => Event::BusStep {
                run: d.u32()?,
                step: d.u64()?,
            },
            "buswait" => Event::BusWait {
                resident: d.get()?,
                since: d.u64()?,
            },
            "traffic" => Event::TrafficStep {
                mover: d.get()?,
                step: d.u64()?,
            },
            "lights" => Event::LightsStep {
                junction: d.get()?,
                step: d.u64()?,
            },
            "walk" => Event::WalkStep {
                resident: d.get()?,
                step: d.u64()?,
            },
            "pelican" => Event::PelicanStep {
                junction: d.get()?,
                step: d.u64()?,
            },
            "gp_list" => Event::GpList { day: d.u64()? },
            "consult" => Event::Consult { request: d.u32()? },
            "funeral" => Event::Funeral { id: d.u32()? },
            "upkeep" => Event::Upkeep { day: d.u64()? },
            "road_open" => Event::RoadOpen { at: d.u64()? },
            "grain_collect" => Event::GrainCollect { at: d.u64()? },
            "visitors_draw" => Event::VisitorsDraw { at: d.u64()? },
            "util_draw" => Event::UtilityDraw { day: d.u64()? },
            "util_morning" => Event::UtilityMorning { day: d.u64()? },
            "util_break" => Event::UtilityBreak {
                utility: d.get()?,
                edge: d.get()?,
            },
            "util_step" => Event::UtilityStep {
                fault: d.u32()?,
                step: d.u32()?,
            },
            "visit_step" => Event::VisitStep {
                visit: d.u32()?,
                step: d.u64()?,
            },
            "wild_day" => Event::WildDay { day: d.u64()? },
            "zone_day" => Event::ZoneDay { day: d.u64()? },
            "masterplan_day" => Event::MasterplanDay { day: d.u64()? },
            "calendar_day" => Event::CalendarDay { day: d.u64()? },
            "calendar_step" => Event::CalendarStep {
                listing: d.u32()?,
                day: d.u64()?,
                stage: d.u32()?,
            },
            "stall_step" => Event::StallStep {
                stall: d.u32()?,
                step: d.u64()?,
            },
            "project_day" => Event::ProjectDay { day: d.u64()? },
            "castle_day" => Event::CastleDay { day: d.u64()? },
            "landmark_draw" => Event::LandmarkDraw { at: d.u64()? },
            "landmark_step" => Event::LandmarkStep {
                visit: d.u32()?,
                step: d.u64()?,
            },
            "fire_start" => Event::FireStart { place: d.get()? },
            "fire_step" => Event::FireStep {
                fire: d.u32()?,
                step: d.u64()?,
            },
            "fire_draw" => Event::FireDraw { day: d.u64()? },
            "med_start" => Event::MedicalStart { resident: d.get()? },
            "med_step" => Event::MedicalStep {
                call: d.u32()?,
                step: d.u64()?,
            },
            "med_draw" => Event::MedicalDraw { day: d.u64()? },
            "train_leave" => Event::TrainLeave { leaves: d.u64()? },
            "train_step" => Event::TrainStep {
                run: d.u32()?,
                step: d.u64()?,
            },
            "rail_wait" => Event::RailWait {
                resident: d.get()?,
                since: d.u64()?,
            },
            "line_leave" => Event::LineLeave {
                line: d.u32()?,
                dir: d.u32()? as u8,
                leaves: d.u64()?,
            },
            "line_step" => Event::LineStep {
                run: d.u32()?,
                step: d.u64()?,
            },
            "line_wait" => Event::LineWait {
                resident: d.get()?,
                since: d.u64()?,
            },
            "line_resume" => Event::LineResume {
                line: d.u32()?,
                at: d.u64()?,
            },
            "case_step" => Event::CaseStep {
                case: d.get()?,
                step: d.u64()?,
            },
            "responder_step" => Event::ResponderStep {
                unit: d.get()?,
                step: d.u64()?,
            },
            "wx" => Event::WeatherStep { step: d.u64()? },
            "water" => Event::WaterStep { step: d.u64()? },
            "farm" => Event::FarmStep { step: d.u64()? },
            t => return Err(DecodeError(format!("bad event `{t}`"))),
        })
    }
}

/// Player and adapter commands. Validated, then applied atomically or not at all.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Command {
    PlaceTemporaryAccess {
        a: NodeId,
        b: NodeId,
    },
    RemoveTemporaryAccess {
        edge: EdgeId,
    },
    CancelDeliveryAttempt {
        shipment: ShipmentId,
    },
    RetryDelivery {
        shipment: ShipmentId,
    },
    ConfirmMotion {
        shipment: ShipmentId,
        phase: Phase,
        attempt: u32,
    },
    /// Build a straight road section between two points. Ends snap to nearby
    /// roads; crossings become junctions.
    BuildRoad {
        a: PosMm,
        b: PosMm,
        kind: EdgeKind,
        /// Control point for a curved road.
        bend: Option<PosMm>,
        /// Carry the middle of the road on a bridge over whatever it crosses.
        raised: bool,
    },
    /// Place a building from the catalogue with its front centre at `front`,
    /// turned `rot` quarter turns counter-clockwise.
    PlaceBuilding {
        def: String,
        front: PosMm,
        rot: u32,
    },
    /// Place a building with its front centre at `front`, its front facing
    /// the direction (`face_x`, `face_y`): at any angle (SYS-03). Facing
    /// south, (0, -1), is `PlaceBuilding` with no turn.
    PlaceBuildingAt {
        def: String,
        front: PosMm,
        face_x: i64,
        face_y: i64,
    },
    /// `PlaceBuildingAt` in freedom mode (GP-001, Section 75): its walls
    /// may run into a neighbour's by up to
    /// [`crate::construction::FREE_OVERLAP_MM`] (eaves, a porch, a bay
    /// tucked under the next roof). Everything structural and every way in
    /// is still checked: no closer than that, no door blocked, nothing on a
    /// road, brook, field, rail, defence, castle or someone's plot.
    PlaceBuildingFree {
        def: String,
        front: PosMm,
        face_x: i64,
        face_y: i64,
    },
    /// Zone plots of `kind` along the street from `a` to `b`, on the
    /// left of that way or its right (Section 51).
    ZoneFrontage {
        a: PosMm,
        b: PosMm,
        left: bool,
        kind: crate::zoning::ZoneKind,
    },
    /// Build the house on one zoned plot.
    DevelopPlot {
        zone: u32,
        plot: u32,
    },
    /// Build every free plot in a zone now.
    DevelopZone {
        zone: u32,
    },
    /// Let a zone build a plot at a time as homes are wanted (or not).
    SetZoneAuto {
        zone: u32,
        on: bool,
    },
    /// Unzone a zone's free plots (built ones stay).
    Unzone {
        zone: u32,
    },
    /// Give a street a name (its zoned houses take their new addresses).
    NameStreet {
        road: RoadId,
        name: String,
    },
    /// Raise a building's ground floor `mm` above the ground, before
    /// anyone moves in.
    SetFloorRaise {
        building: BuildingId,
        mm: i64,
    },
    /// Paint a part of a building (GP-005, Section 74): `colour` is a
    /// place in `looks::COLOURS`; `force` overrides its protection.
    PaintBuilding {
        building: BuildingId,
        part: crate::looks::Part,
        colour: u32,
        force: bool,
    },
    /// Protect a building against changes made without the player, or
    /// lift the protection (GP-007, Section 74).
    ProtectBuilding {
        building: BuildingId,
        on: bool,
    },
    /// Demolish a building (GP-094, Section 76): an empty home for now;
    /// refused with the reason otherwise.
    Demolish {
        building: BuildingId,
    },
    /// Clear what `pick` names inside the box with corners `a` and `b`
    /// (GP-094 selective demolition): [`crate::demolition::PICK_BUILDINGS`],
    /// [`crate::demolition::PICK_ROADS`], or both. What cannot go is left
    /// standing and said why.
    ClearArea {
        a: PosMm,
        b: PosMm,
        pick: u32,
    },
    /// Replace every standing `from` building with its front in the box
    /// `a`-`b` with `to`, like for like inside, keeping each one's id,
    /// people and place (GP-095, Section 78). What cannot be swapped is
    /// left and said why.
    ReplaceBuildings {
        from: String,
        to: String,
        a: PosMm,
        b: PosMm,
    },
    /// Give a street a new cross-section: lanes, pavements, verges, cycle
    /// lanes, parking, trees, median, surface and markings (GP-002,
    /// Section 79). Refused if it would reach something it did not.
    DesignRoad {
        road: RoadId,
        section: crate::road_design::Section,
    },
    /// Place a prop (bench, bin, fence ...: [`crate::props::KINDS`]) with
    /// its middle at `at`, its front facing (face_x, face_y) (GP-003,
    /// Section 80).
    PlaceProp {
        kind: u32,
        at: PosMm,
        face_x: i64,
        face_y: i64,
    },
    /// Move prop `prop` (by number) to `at`, facing (face_x, face_y).
    MoveProp {
        prop: u32,
        at: PosMm,
        face_x: i64,
        face_y: i64,
    },
    /// Take prop `prop` away.
    RemoveProp {
        prop: u32,
    },
    /// A line of props of `kind` from `a` to `b` (curved through `bend`),
    /// one every `spacing_mm`, as one build (GP-004, Section 81).
    PropLine {
        kind: u32,
        a: PosMm,
        b: PosMm,
        bend: Option<PosMm>,
        spacing_mm: i64,
    },
    /// Cut a 13 cm hedgehog gap in fence panel `prop` (or fill it in)
    /// (GP-010A, Section 85).
    HedgehogGap {
        prop: u32,
        on: bool,
    },
    /// Fence the back gardens of frontage `zone`'s built plots, with a
    /// hedgehog gap in each boundary if `gaps` (GP-010A, Section 85).
    FenceGardens {
        zone: u32,
        gaps: bool,
    },
    /// Finish building works now, by the same steps the days would take
    /// (Creative; GP-010, Section 84).
    FinishProject {
        project: u32,
    },
    /// Build the next module (a classroom block, consulting room or crew
    /// room) behind public building `building` (GP-009, Section 83).
    AddModule {
        building: BuildingId,
    },
    /// Take the last module off `building`.
    RemoveModule {
        building: BuildingId,
    },
    /// Paint the ground with material `mat` (0 lifts it): a band
    /// `width_mm` wide from `a` to `b`, or the box with corners `a` and `b`
    /// (GP-008, Section 82).
    PaintGround {
        mat: u32,
        a: PosMm,
        b: PosMm,
        width_mm: i64,
        boxed: bool,
    },
    /// Divide a zoned plot `at_mm` along its front (Section 54).
    SplitPlot {
        zone: u32,
        plot: u32,
        at_mm: i64,
    },
    /// Put two zoned plots that share a side together as one.
    JoinPlots {
        zone: u32,
        plot: u32,
        other: u32,
    },
    /// Begin building works on a lived-in house (Section 54).
    StartProject {
        ask: crate::redevelop::Ask,
    },
    /// Pause building works (or resume them), as the player or the
    /// council's delegate.
    PauseProject {
        project: u32,
        on: bool,
        delegate: bool,
    },
    /// Cancel building works: finished phases stay, the rest is made good.
    CancelProject {
        project: u32,
        delegate: bool,
    },
    /// Remove a road the player built. Junctions it formed are updated.
    RemoveRoad {
        road: RoadId,
    },
    /// Junction controls: sign on one approach.
    SetApproachSign {
        approach: ApproachId,
        sign: Sign,
    },
    /// Junction controls: type of pedestrian crossing on one leg.
    SetCrossing {
        crossing: CrossingId,
        kind: CrossingKind,
    },
    /// Junction controls back to automatic defaults (signs, no lights).
    ResetJunction {
        junction: JunctionId,
    },
    /// Junction controls: traffic lights on or off. Lights take over from
    /// the signs while on.
    SetJunctionLights {
        junction: JunctionId,
        on: bool,
    },
    /// Junction controls: allow or ban one turn (movement). Vehicles route
    /// around a banned turn.
    SetTurnAllowed {
        movement: MovementId,
        allowed: bool,
    },
    /// Junction controls: the signal plan (shortest and longest green, in
    /// seconds) at a junction with lights.
    SetSignalPlan {
        junction: JunctionId,
        min_green: u32,
        max_green: u32,
    },
    /// Junction editor (Section 53): every control at one junction at once,
    /// or nothing. A plan that is the automatic defaults puts the junction
    /// back on automatic controls.
    EditJunction {
        plan: crate::jedit::JunctionPlan,
    },
    /// Build a castle from pieces, whole or not at all (Section 58).
    BuildCastle {
        design: crate::castle::Design,
    },
    /// Add a piece to a castle, checked with the whole.
    AddCastlePiece {
        castle: u32,
        piece: crate::castle::Spec,
    },
    /// Map set-up: the map's ruined castle, about `at`.
    FoundRuin {
        at: PosMm,
    },
    /// Begin restoring a castle to a plan (previewed first).
    RestoreCastle {
        plan: crate::castle::Plan,
    },
    /// Open a castle to visitors as an open ruin, museum, heritage
    /// attraction or community venue, at an admission (pence); open
    /// already as that, change its admission (Section 59).
    ReopenCastle {
        castle: u32,
        opening: crate::landmark::Use,
        admission_p: i64,
    },
    /// A chosen household arrives from the region and walks to `home`
    /// (create your own household, GP-064).
    InviteHousehold {
        home: PlaceId,
        surname: String,
        members: Vec<MemberSpec>,
        /// Family link of one new member to a resident already here.
        kin: Option<KinSpec>,
    },
    /// Allow or stop households arriving from the region.
    SetSettlement {
        enabled: bool,
        max_households: u32,
    },
    /// Close one road section for works from now, for `minutes` (a
    /// scenario or playtest event, such as the water board digging up a
    /// street). Everything routes round it; carts on their way wait or
    /// replan with the reason.
    ScheduleWorks {
        edge: EdgeId,
        minutes: u32,
        label: String,
    },
    /// Split the map into square districts `metres` across for the
    /// bookkeeping of who is where (0: none). Changes nothing anyone does.
    SetDistricts {
        metres: u32,
    },
    /// Turn on (or off) people needing to see a GP (SYS-11). Off in worlds
    /// made before it existed and in the frozen fixtures.
    SetHealthcare {
        on: bool,
    },
    /// Turn on (or off) people and dogs being hurt in collisions, and the
    /// emergency services that answer (SYS-27 COL-02/03/06). Off in worlds
    /// made before it existed and in the frozen fixtures.
    SetHarm {
        on: bool,
    },
    /// How often people on foot step out without looking where they should
    /// wait for a gap: chances in a million (0: never). Off in worlds made
    /// before it existed (SYS-27 COL-05/06, Section 70).
    SetLapses {
        per_million: u32,
    },
    /// Turn the weather on (or off) (SYS-13). Off in worlds made before it
    /// existed and in the frozen fixtures.
    SetWeather {
        on: bool,
    },
    /// Creative override: keep this sky until let go (None lets the
    /// weather carry on).
    HoldWeather {
        sky: Option<crate::weather::Sky>,
    },
    /// Add a brook (SYS-13): its line upstream first, its channel, banks
    /// and meadow, the land draining to it and how fast its bed falls.
    AddBrook {
        name: String,
        points: Vec<PosMm>,
        width_mm: u32,
        bank_mm: u32,
        meadow_mm: u32,
        catchment_ha: u32,
        fall_mm_per_km: u32,
    },
    /// Give the map's land its height (Section 73): rolling ground seeded
    /// from the world's seed over the rectangle `from`..`to` (metres on a
    /// 10 m grid), `relief_m` high, with every brook's valley cut into it.
    /// Once, before anything is built.
    ShapeLand {
        from: PosMm,
        to: PosMm,
        relief_m: u32,
    },
    /// Raise, lower, level or smooth a circle of shaped ground (public
    /// works, by the cubic metre).
    ShapeGround {
        kind: crate::terrain::Edit,
        at: PosMm,
        radius_m: u32,
        amount_mm: u32,
    },
    /// Turn on (or off) floods closing ways (SYS-13 "only if enabled").
    SetFloodHarm {
        on: bool,
    },
    /// Draw an arable field (SYS-12): its corners in order round it, worked
    /// from the farmyard at `farm`. Its gate goes where it comes nearest a
    /// road or lane.
    AddField {
        name: String,
        corners: Vec<PosMm>,
        farm: PlaceId,
    },
    /// Put a bare field down to grass (`pasture`), or plough a pasture up
    /// for arable (SYS-12).
    SetFieldUse {
        field: u32,
        pasture: bool,
    },
    /// Buy shearling ewes (and the rams they need) for a farmyard with
    /// pasture (SYS-12).
    BuyFlock {
        farm: PlaceId,
        ewes: u32,
    },
    /// Have the farm move its flock to another of its pastures (SYS-12).
    MoveFlock {
        farm: PlaceId,
        to: u32,
    },
    /// Who pays for public works (SYS-09/SYS-16, G1 decision 3): off,
    /// Creative (an explicit subsidy pays) or Management (the parish pays,
    /// or the work is refused). `grant_p`: the county's one-off start-up
    /// grant, paid the first time the parish goes over to Management.
    SetPublicWorks {
        mode: crate::works::WorksMode,
        grant_p: i64,
    },
    /// Turn the regional economy on or off (G1 decisions 5, 7, 9):
    /// households move in on their own while the region wants homes, with a
    /// spread of savings and their own cars; work in the towns is found at
    /// the usual rate, with no fixed number of posts.
    SetRegionalEconomy {
        on: bool,
    },
    /// Funerals and the churchyard (heritage, G1 decision 6): those who die
    /// have a funeral, at the parish church or in the towns, and a grave if
    /// they are buried.
    SetFunerals {
        on: bool,
    },
    /// Give the world a calendar (heritage part 2, SYS-15): villager year 1
    /// is `start_year`; what can be built follows `mode`; prices read in
    /// the money of the year. The start year cannot change once set; the
    /// mode can.
    SetCalendar {
        start_year: u32,
        mode: crate::eras::EraMode,
    },
    /// When content opens up (Section 92): everything at once or as the
    /// village grows.
    SetUnlocks {
        mode: crate::unlocks::UnlockMode,
    },
    /// How long building works take (Section 93): realistic, accelerated
    /// or instant.
    SetBuildSpeed {
        speed: crate::build_speed::BuildSpeed,
    },
    /// Building records (heritage, SYS-14): every building's history and
    /// the wear on its parts, kept up by its owner. `parish_repairs` off:
    /// the parish pays for no repairs to its buildings.
    SetBuildingCondition {
        on: bool,
        parish_repairs: bool,
    },
    /// Build a flood wall or bank along `points`, `crest_mm` above the
    /// ground (SYS-13 part 4). Public works.
    BuildFloodDefence {
        kind: crate::defences::DefenceKind,
        points: Vec<PosMm>,
        crest_mm: u32,
    },
    /// Take a flood defence down (nothing refunded).
    RemoveFloodDefence {
        defence: u32,
    },
    /// Fit flood guards (door guards and airbrick covers) to a building's
    /// ground floor. Public works (the parish's flood resilience grant).
    FitFloodGuards {
        building: BuildingId,
    },
    /// Winter roads (SYS-13 part 5): ice and snow on the roads and
    /// pavements slow people down, deep snow closes roads.
    SetWinterRoads {
        on: bool,
    },
    /// Put a road on (or take it off) the parish gritting route.
    GritRoad {
        road: RoadId,
        on: bool,
    },
    /// Creative: keep the untreated roads' surface until let go (None).
    HoldRoads {
        surface: Option<crate::winter::Surface>,
    },
    /// Found a new village (SYS-01): a name and a centre on the same map,
    /// with its own parish council or looked after by the first village's.
    FoundVillage {
        name: String,
        centre: PosMm,
        own_council: bool,
    },
    /// Rename a village (its id and history stay).
    RenameVillage {
        village: VillageId,
        name: String,
    },
    /// Draw a road, building or zoned frontage on the masterplan: in a
    /// group (0: a new one) and a phase (Section 67). Nothing is built.
    PlanWork {
        group: u32,
        phase: u32,
        work: Box<Command>,
    },
    /// Keep land: green belt, land kept free or a conservation area.
    Reserve {
        kind: crate::masterplan::ReserveKind,
        name: String,
        area: Vec<PosMm>,
    },
    /// Lift kept land (its record stays).
    LiftReserve {
        reserve: u32,
    },
    /// Move, turn, copy, rephase, name or remove a group of drafts; undo
    /// or redo plan edits.
    EditPlan {
        edit: crate::masterplan::PlanEdit,
    },
    /// Build a phase of the plan now, all or nothing.
    BuildPhase {
        phase: u32,
    },
    /// Build a phase on a day (0: no longer).
    SchedulePhase {
        phase: u32,
        day: u64,
    },
    /// Put a market or fête on the community calendar (Section 68): at
    /// `venue` (a fête at `wet_venue` in the rain), from `day`, once or
    /// every week, `starts` to `ends` (times of day), `admission_p` a
    /// grown-up (fêtes), `capacity` people at once (0: the venue's room).
    ScheduleEvent {
        kind: crate::calendar::Kind,
        name: String,
        venue: PlaceId,
        wet_venue: Option<PlaceId>,
        day: u64,
        weekly: bool,
        starts: Tick,
        ends: Tick,
        admission_p: i64,
        capacity: u32,
    },
    /// Call off a listing on `day`, or every day to come (`day` 0).
    CancelEvent {
        listing: u32,
        day: u64,
    },
    /// Name villages that have grown into one built-up area (Section 66);
    /// an empty name takes the name off.
    NameConurbation {
        conurbation: u32,
        name: String,
    },
    /// Keep places at a school for another village's children, paid for
    /// by its council each week (T-08). `charge_p` per place a week; None
    /// for the usual charge.
    ShareSchool {
        school: PlaceId,
        partner: VillageId,
        seats: u32,
        charge_p: Option<i64>,
    },
    /// Propose more places at a school; `partner_seats` of them kept for
    /// the partner village, whose council must agree and pays its share.
    ProposeSchoolExpansion {
        school: PlaceId,
        seats: u32,
        partner: Option<VillageId>,
        partner_seats: u32,
    },
    /// The partner council's answer to a waiting expansion.
    DecideSchoolExpansion {
        expansion: u32,
        approve: bool,
    },
    /// Turn on (or off) homes catching fire (Section 33). Off in older
    /// worlds and the frozen fixtures.
    SetFires {
        on: bool,
    },
    /// Have the fire station at `station` cover `partner`'s council's
    /// villages, that council paying `share_pct` of its crew's pay each
    /// week (T-08); 0 ends the cover.
    ShareStation {
        station: PlaceId,
        partner: VillageId,
        share_pct: u32,
    },
    /// Turn on (or off) villagers being taken ill and calling 999
    /// (Section 34). Off in older worlds and the frozen fixtures.
    SetMedical {
        on: bool,
    },
    /// Start (or wind up) a community first responder scheme run by
    /// `village`'s council.
    SetFirstResponders {
        village: VillageId,
        on: bool,
    },
    /// Have the first responder scheme run by `village`'s council cover
    /// `partner`'s council's villages, that council paying `share_pct` of
    /// what it spends each week (T-08); 0 ends it.
    ShareResponders {
        village: VillageId,
        partner: VillageId,
        share_pct: u32,
    },
    /// Extend the railway from its end (or from the main line at the map's
    /// edge) to `to` (Section 35). `raised` carries it on a bridge.
    BuildRailway {
        to: PosMm,
        bend: Option<PosMm>,
        raised: bool,
    },
    /// Cancel the train leaving the towns at `leaves`, or (not `cancel`)
    /// run it with one car instead of two.
    DisruptTrain {
        leaves: Tick,
        cancel: bool,
    },
    /// A metro or tram line through `stops` in order (Section 46).
    BuildLine {
        mode: crate::lines::LineMode,
        name: String,
        stops: Vec<PlaceId>,
    },
    /// Stop a line for `minutes` from now (0: restart it now).
    SuspendLine {
        line: u32,
        minutes: u32,
    },
    /// Government grants toward public works (GP-040): school places,
    /// flood defences, flood guards and bus shelters, with conditions.
    SetGrants {
        on: bool,
    },
    /// Who owns the homes (GP-044 part 1): council homes, homes bought
    /// with a mortgage or outright, and homes let by landlords.
    SetTenure {
        on: bool,
    },
    /// The council buys a building's empty market homes to let at social
    /// rent.
    BuyCouncilHomes {
        building: BuildingId,
    },
    /// The county road keeps books of what crosses it (T-25 part 1).
    SetGateways {
        on: bool,
    },
    /// The county road is shut beyond the boundary for `hours` (0: open it
    /// again now).
    ShutCountyRoad {
        hours: u32,
    },
    /// Friends and relatives come from the towns for the day (T-25 part 2).
    SetVisitors {
        on: bool,
    },
    /// Water, sewers, power, gas and broadband under the streets (T-22 G2,
    /// SYS-07).
    SetUtilities {
        on: bool,
    },
    /// A water main bursts or a power cable fails on a street, now.
    BreakMain {
        utility: crate::utilities::Utility,
        edge: EdgeId,
    },
    /// Pin a person at full detail (T-16).
    Watch {
        resident: ResidentId,
    },
    /// Back to their itinerary alone.
    Unwatch {
        resident: ResidentId,
    },
    /// Use a content pack, or a newer version of one in use (T-13). The
    /// pack's whole text travels with the command.
    UsePack {
        text: String,
    },
    /// Stop using a content pack nothing stands from or needs.
    DropPack {
        pack: String,
    },
    /// Foxes, badgers, hedgehogs and roe deer live on the map (T-34).
    SetWildlife {
        on: bool,
    },
    /// Name (or rename) a wild animal, adding it to the journal.
    NameAnimal {
        animal: AnimalId,
        name: String,
    },
    /// Follow a wild animal in the journal, or stop following it.
    TrackAnimal {
        animal: AnimalId,
        on: bool,
    },
    /// Take a wild animal out of the journal (it lives on).
    ForgetAnimal {
        animal: AnimalId,
    },
    /// Notes on journal animals' births, deaths and comings and goings.
    SetWildNotes {
        on: bool,
    },
    /// Benefits, possession for arrears and the councils' homelessness
    /// duty (GP-044 part 2, Section 48). Needs tenure; acts in Management.
    SetHousingSupport {
        on: bool,
    },
    /// Let `village`'s council's homes at Affordable Rent (80% of the
    /// market rent) or social rent, on new lets.
    SetRentRule {
        village: VillageId,
        affordable: bool,
    },
    /// Run (or close) `village`'s council's homelessness prevention
    /// service.
    SetPrevention {
        village: VillageId,
        on: bool,
    },
    /// Hand a village's council to a delegate (Section 49), with its own
    /// assignment or (None) the region's defaults; `on: false` takes it
    /// back.
    SetDelegate {
        village: VillageId,
        on: bool,
        assignment: Option<crate::delegation::Assignment>,
    },
    /// The region's defaults for delegates with no assignment of their own.
    SetDelegateDefaults {
        assignment: crate::delegation::Assignment,
    },
    /// Approve or decline a delegate's request.
    DecideDelegateRequest {
        request: u32,
        approve: bool,
    },
}

impl Persist for Command {
    fn save(&self, e: &mut Enc) {
        match self {
            Command::PlaceTemporaryAccess { a, b } => {
                e.tag("place_temp");
                e.put(a);
                e.put(b)
            }
            Command::RemoveTemporaryAccess { edge } => {
                e.tag("remove_temp");
                e.put(edge)
            }
            Command::CancelDeliveryAttempt { shipment } => {
                e.tag("cancel");
                e.put(shipment)
            }
            Command::RetryDelivery { shipment } => {
                e.tag("retry");
                e.put(shipment)
            }
            Command::ConfirmMotion {
                shipment,
                phase,
                attempt,
            } => {
                e.tag("confirm");
                e.put(shipment);
                e.put(phase);
                e.u32(*attempt)
            }
            Command::BuildRoad {
                a,
                b,
                kind,
                bend,
                raised,
            } => {
                e.tag("road2");
                e.put(a);
                e.put(b);
                e.u32(kind.code());
                e.opt(bend);
                e.bool(*raised)
            }
            Command::PlaceBuilding { def, front, rot } => {
                e.tag("building");
                e.str(def);
                e.put(front);
                e.u32(*rot)
            }
            Command::PlaceBuildingAt {
                def,
                front,
                face_x,
                face_y,
            } => {
                e.tag("buildingat");
                e.str(def);
                e.put(front);
                e.i64(*face_x);
                e.i64(*face_y)
            }
            Command::PlaceBuildingFree {
                def,
                front,
                face_x,
                face_y,
            } => {
                e.tag("buildingfree");
                e.str(def);
                e.put(front);
                e.i64(*face_x);
                e.i64(*face_y)
            }
            Command::ZoneFrontage { a, b, left, kind } => {
                e.tag("zone");
                e.put(a);
                e.put(b);
                e.bool(*left);
                e.put(kind)
            }
            Command::DevelopPlot { zone, plot } => {
                e.tag("developplot");
                e.u32(*zone);
                e.u32(*plot)
            }
            Command::DevelopZone { zone } => {
                e.tag("developzone");
                e.u32(*zone)
            }
            Command::SplitPlot { zone, plot, at_mm } => {
                e.tag("splitplot");
                e.u32(*zone);
                e.u32(*plot);
                e.i64(*at_mm)
            }
            Command::JoinPlots { zone, plot, other } => {
                e.tag("joinplots");
                e.u32(*zone);
                e.u32(*plot);
                e.u32(*other)
            }
            Command::StartProject { ask } => {
                e.tag("project");
                e.put(ask)
            }
            Command::PauseProject {
                project,
                on,
                delegate,
            } => {
                e.tag("pauseproject");
                e.u32(*project);
                e.bool(*on);
                e.bool(*delegate)
            }
            Command::CancelProject { project, delegate } => {
                e.tag("cancelproject");
                e.u32(*project);
                e.bool(*delegate)
            }
            Command::SetZoneAuto { zone, on } => {
                e.tag("zoneauto");
                e.u32(*zone);
                e.bool(*on)
            }
            Command::Unzone { zone } => {
                e.tag("unzone");
                e.u32(*zone)
            }
            Command::NameStreet { road, name } => {
                e.tag("namestreet");
                e.put(road);
                e.str(name)
            }
            Command::SetFloorRaise { building, mm } => {
                e.tag("floorraise");
                e.put(building);
                e.i64(*mm)
            }
            Command::PaintBuilding {
                building,
                part,
                colour,
                force,
            } => {
                e.tag("paint");
                e.put(building);
                e.put(part);
                e.u32(*colour);
                e.bool(*force)
            }
            Command::ProtectBuilding { building, on } => {
                e.tag("protect");
                e.put(building);
                e.bool(*on)
            }
            Command::Demolish { building } => {
                e.tag("demolish");
                e.put(building)
            }
            Command::ClearArea { a, b, pick } => {
                e.tag("clear");
                e.put(a);
                e.put(b);
                e.u32(*pick)
            }
            Command::PlaceProp {
                kind,
                at,
                face_x,
                face_y,
            } => {
                e.tag("prop");
                e.u32(*kind);
                e.put(at);
                e.put(face_x);
                e.put(face_y)
            }
            Command::MoveProp {
                prop,
                at,
                face_x,
                face_y,
            } => {
                e.tag("moveprop");
                e.u32(*prop);
                e.put(at);
                e.put(face_x);
                e.put(face_y)
            }
            Command::RemoveProp { prop } => {
                e.tag("unprop");
                e.u32(*prop)
            }
            Command::PropLine {
                kind,
                a,
                b,
                bend,
                spacing_mm,
            } => {
                e.tag("propline");
                e.u32(*kind);
                e.put(a);
                e.put(b);
                e.put(bend);
                e.put(spacing_mm)
            }
            Command::HedgehogGap { prop, on } => {
                e.tag("hoggap");
                e.u32(*prop);
                e.put(on)
            }
            Command::FenceGardens { zone, gaps } => {
                e.tag("gardenfence");
                e.u32(*zone);
                e.put(gaps)
            }
            Command::FinishProject { project } => {
                e.tag("finishnow");
                e.u32(*project)
            }
            Command::AddModule { building } => {
                e.tag("module");
                e.put(building)
            }
            Command::RemoveModule { building } => {
                e.tag("unmodule");
                e.put(building)
            }
            Command::PaintGround {
                mat,
                a,
                b,
                width_mm,
                boxed,
            } => {
                e.tag("groundpaint");
                e.u32(*mat);
                e.put(a);
                e.put(b);
                e.put(width_mm);
                e.put(boxed)
            }
            Command::DesignRoad { road, section } => {
                e.tag("roaddesign");
                e.put(road);
                e.put(section)
            }
            Command::ReplaceBuildings { from, to, a, b } => {
                e.tag("replace");
                e.str(from);
                e.str(to);
                e.put(a);
                e.put(b)
            }
            Command::RemoveRoad { road } => {
                e.tag("unroad");
                e.put(road)
            }
            Command::SetApproachSign { approach, sign } => {
                e.tag("sign");
                e.put(approach);
                e.put(sign)
            }
            Command::SetCrossing { crossing, kind } => {
                e.tag("xing");
                e.put(crossing);
                e.put(kind)
            }
            Command::ResetJunction { junction } => {
                e.tag("jreset");
                e.put(junction)
            }
            Command::SetJunctionLights { junction, on } => {
                e.tag("jlights");
                e.put(junction);
                e.bool(*on)
            }
            Command::SetTurnAllowed { movement, allowed } => {
                e.tag("turn");
                e.put(movement);
                e.bool(*allowed)
            }
            Command::SetSignalPlan {
                junction,
                min_green,
                max_green,
            } => {
                e.tag("jplan");
                e.put(junction);
                e.u32(*min_green);
                e.u32(*max_green)
            }
            Command::EditJunction { plan } => {
                e.tag("jedit");
                e.put(plan)
            }
            Command::BuildCastle { design } => {
                e.tag("castle");
                e.put(design)
            }
            Command::AddCastlePiece { castle, piece } => {
                e.tag("castlepiece");
                e.u32(*castle);
                e.put(piece)
            }
            Command::FoundRuin { at } => {
                e.tag("ruin");
                e.put(at)
            }
            Command::RestoreCastle { plan } => {
                e.tag("restore");
                e.put(plan)
            }
            Command::ReopenCastle {
                castle,
                opening,
                admission_p,
            } => {
                e.tag("reopen");
                e.u32(*castle);
                e.put(opening);
                e.i64(*admission_p)
            }
            Command::SetSettlement {
                enabled,
                max_households,
            } => {
                e.tag("settlement");
                e.bool(*enabled);
                e.u32(*max_households)
            }
            Command::InviteHousehold {
                home,
                surname,
                members,
                kin,
            } => {
                e.tag("invite");
                e.put(home);
                e.put(surname);
                e.put(members);
                e.put(kin)
            }
            Command::ScheduleWorks {
                edge,
                minutes,
                label,
            } => {
                e.tag("works");
                e.put(edge);
                e.u32(*minutes);
                e.str(label)
            }
            Command::SetDistricts { metres } => {
                e.tag("districts");
                e.u32(*metres)
            }
            Command::SetHealthcare { on } => {
                e.tag("healthcare");
                e.bool(*on)
            }
            Command::SetHarm { on } => {
                e.tag("harm");
                e.bool(*on)
            }
            Command::SetLapses { per_million } => {
                e.tag("lapses");
                e.u32(*per_million)
            }
            Command::SetWeather { on } => {
                e.tag("weather");
                e.bool(*on)
            }
            Command::HoldWeather { sky } => {
                e.tag("wxhold");
                e.put(sky)
            }
            Command::ShapeLand { from, to, relief_m } => {
                e.tag("land");
                e.put(from);
                e.put(to);
                e.u32(*relief_m)
            }
            Command::ShapeGround {
                kind,
                at,
                radius_m,
                amount_mm,
            } => {
                e.tag("ground");
                e.put(kind);
                e.put(at);
                e.u32(*radius_m);
                e.u32(*amount_mm)
            }
            Command::AddBrook {
                name,
                points,
                width_mm,
                bank_mm,
                meadow_mm,
                catchment_ha,
                fall_mm_per_km,
            } => {
                e.tag("brook");
                e.put(name);
                e.put(points);
                e.u32(*width_mm);
                e.u32(*bank_mm);
                e.u32(*meadow_mm);
                e.u32(*catchment_ha);
                e.u32(*fall_mm_per_km)
            }
            Command::SetFloodHarm { on } => {
                e.tag("floodharm");
                e.bool(*on)
            }
            Command::AddField {
                name,
                corners,
                farm,
            } => {
                e.tag("field");
                e.put(name);
                e.put(corners);
                e.put(farm)
            }
            Command::SetFieldUse { field, pasture } => {
                e.tag("fielduse");
                e.u32(*field);
                e.bool(*pasture)
            }
            Command::BuyFlock { farm, ewes } => {
                e.tag("buyflock");
                e.put(farm);
                e.u32(*ewes)
            }
            Command::MoveFlock { farm, to } => {
                e.tag("moveflock");
                e.put(farm);
                e.u32(*to)
            }
            Command::SetPublicWorks { mode, grant_p } => {
                e.tag("publicworks");
                e.put(mode);
                e.i64(*grant_p)
            }
            Command::SetRegionalEconomy { on } => {
                e.tag("regional");
                e.bool(*on)
            }
            Command::SetFunerals { on } => {
                e.tag("funerals");
                e.bool(*on)
            }
            Command::SetCalendar { start_year, mode } => {
                e.tag("calendar");
                e.put(start_year);
                e.put(mode)
            }
            Command::SetUnlocks { mode } => {
                e.tag("unlocks");
                e.put(mode)
            }
            Command::SetBuildSpeed { speed } => {
                e.tag("buildspeed");
                e.put(speed)
            }
            Command::SetBuildingCondition { on, parish_repairs } => {
                e.tag("condition");
                e.bool(*on);
                e.bool(*parish_repairs)
            }
            Command::BuildFloodDefence {
                kind,
                points,
                crest_mm,
            } => {
                e.tag("defence");
                e.put(kind);
                e.put(points);
                e.u32(*crest_mm)
            }
            Command::RemoveFloodDefence { defence } => {
                e.tag("rmdefence");
                e.u32(*defence)
            }
            Command::FitFloodGuards { building } => {
                e.tag("floodguards");
                e.put(building)
            }
            Command::SetWinterRoads { on } => {
                e.tag("winter");
                e.bool(*on)
            }
            Command::GritRoad { road, on } => {
                e.tag("grit");
                e.put(road);
                e.bool(*on)
            }
            Command::HoldRoads { surface } => {
                e.tag("roadhold");
                e.put(surface)
            }
            Command::FoundVillage {
                name,
                centre,
                own_council,
            } => {
                e.tag("found");
                e.put(name);
                e.put(centre);
                e.bool(*own_council)
            }
            Command::RenameVillage { village, name } => {
                e.tag("rename");
                e.put(village);
                e.put(name)
            }
            Command::NameConurbation { conurbation, name } => {
                e.tag("metroname");
                e.put(conurbation);
                e.put(name)
            }
            Command::PlanWork { group, phase, work } => {
                e.tag("plan");
                e.u32(*group);
                e.u32(*phase);
                e.put(&**work)
            }
            Command::Reserve { kind, name, area } => {
                e.tag("reserve");
                e.put(kind);
                e.put(name);
                e.put(area)
            }
            Command::LiftReserve { reserve } => {
                e.tag("unreserve");
                e.u32(*reserve)
            }
            Command::EditPlan { edit } => {
                e.tag("planedit");
                e.put(edit)
            }
            Command::BuildPhase { phase } => {
                e.tag("buildphase");
                e.u32(*phase)
            }
            Command::SchedulePhase { phase, day } => {
                e.tag("phaseday");
                e.u32(*phase);
                e.u64(*day)
            }
            Command::ScheduleEvent {
                kind,
                name,
                venue,
                wet_venue,
                day,
                weekly,
                starts,
                ends,
                admission_p,
                capacity,
            } => {
                e.tag("event");
                e.put(kind);
                e.put(name);
                e.put(venue);
                e.put(wet_venue);
                e.u64(*day);
                e.bool(*weekly);
                e.u64(*starts);
                e.u64(*ends);
                e.put(admission_p);
                e.u32(*capacity)
            }
            Command::CancelEvent { listing, day } => {
                e.tag("cancelevent");
                e.u32(*listing);
                e.u64(*day)
            }
            Command::ShareSchool {
                school,
                partner,
                seats,
                charge_p,
            } => {
                e.tag("shareschool");
                e.put(school);
                e.put(partner);
                e.put(seats);
                e.put(charge_p)
            }
            Command::ProposeSchoolExpansion {
                school,
                seats,
                partner,
                partner_seats,
            } => {
                e.tag("expand");
                e.put(school);
                e.put(seats);
                e.put(partner);
                e.put(partner_seats)
            }
            Command::DecideSchoolExpansion { expansion, approve } => {
                e.tag("decide");
                e.put(expansion);
                e.bool(*approve)
            }
            Command::SetFires { on } => {
                e.tag("fires");
                e.bool(*on)
            }
            Command::ShareStation {
                station,
                partner,
                share_pct,
            } => {
                e.tag("sharestation");
                e.put(station);
                e.put(partner);
                e.put(share_pct)
            }
            Command::SetMedical { on } => {
                e.tag("medical");
                e.bool(*on)
            }
            Command::SetFirstResponders { village, on } => {
                e.tag("cfr");
                e.put(village);
                e.bool(*on)
            }
            Command::ShareResponders {
                village,
                partner,
                share_pct,
            } => {
                e.tag("sharecfr");
                e.put(village);
                e.put(partner);
                e.put(share_pct)
            }
            Command::BuildRailway { to, bend, raised } => {
                e.tag("railway");
                e.put(to);
                e.put(bend);
                e.bool(*raised)
            }
            Command::DisruptTrain { leaves, cancel } => {
                e.tag("disrupt");
                e.u64(*leaves);
                e.bool(*cancel)
            }
            Command::BuildLine { mode, name, stops } => {
                e.tag("line");
                e.put(mode);
                e.str(name);
                e.put(stops)
            }
            Command::SuspendLine { line, minutes } => {
                e.tag("suspendline");
                e.u32(*line);
                e.u32(*minutes)
            }
            Command::SetGrants { on } => {
                e.tag("grants");
                e.bool(*on)
            }
            Command::SetTenure { on } => {
                e.tag("tenure");
                e.bool(*on)
            }
            Command::BuyCouncilHomes { building } => {
                e.tag("councilhomes");
                e.put(building)
            }
            Command::SetGateways { on } => {
                e.tag("gateways");
                e.bool(*on)
            }
            Command::ShutCountyRoad { hours } => {
                e.tag("shutroad");
                e.u32(*hours)
            }
            Command::SetVisitors { on } => {
                e.tag("visitors");
                e.bool(*on)
            }
            Command::SetUtilities { on } => {
                e.tag("utilities");
                e.bool(*on)
            }
            Command::BreakMain { utility, edge } => {
                e.tag("breakmain");
                e.put(utility);
                e.put(edge)
            }
            Command::Watch { resident } => {
                e.tag("watch");
                e.put(resident)
            }
            Command::Unwatch { resident } => {
                e.tag("unwatch");
                e.put(resident)
            }
            Command::UsePack { text } => {
                e.tag("usepack");
                e.put(text)
            }
            Command::DropPack { pack } => {
                e.tag("droppack");
                e.put(pack)
            }
            Command::SetWildlife { on } => {
                e.tag("wildlife");
                e.bool(*on)
            }
            Command::NameAnimal { animal, name } => {
                e.tag("nameanimal");
                e.put(animal);
                e.put(name)
            }
            Command::TrackAnimal { animal, on } => {
                e.tag("trackanimal");
                e.put(animal);
                e.bool(*on)
            }
            Command::ForgetAnimal { animal } => {
                e.tag("forgetanimal");
                e.put(animal)
            }
            Command::SetWildNotes { on } => {
                e.tag("wildnotes");
                e.bool(*on)
            }
            Command::SetHousingSupport { on } => {
                e.tag("housingsupport");
                e.bool(*on)
            }
            Command::SetRentRule {
                village,
                affordable,
            } => {
                e.tag("rentrule");
                e.put(village);
                e.bool(*affordable)
            }
            Command::SetPrevention { village, on } => {
                e.tag("prevention");
                e.put(village);
                e.bool(*on)
            }
            Command::SetDelegate {
                village,
                on,
                assignment,
            } => {
                e.tag("delegate");
                e.put(village);
                e.bool(*on);
                e.put(assignment)
            }
            Command::SetDelegateDefaults { assignment } => {
                e.tag("delegatedefaults");
                e.put(assignment)
            }
            Command::DecideDelegateRequest { request, approve } => {
                e.tag("delegaterequest");
                e.u32(*request);
                e.bool(*approve)
            }
        }
    }
    fn load(d: &mut Dec) -> Result<Self, DecodeError> {
        Ok(match d.tag()? {
            "place_temp" => Command::PlaceTemporaryAccess {
                a: d.get()?,
                b: d.get()?,
            },
            "remove_temp" => Command::RemoveTemporaryAccess { edge: d.get()? },
            "cancel" => Command::CancelDeliveryAttempt { shipment: d.get()? },
            "retry" => Command::RetryDelivery { shipment: d.get()? },
            "confirm" => Command::ConfirmMotion {
                shipment: d.get()?,
                phase: d.get()?,
                attempt: d.u32()?,
            },
            "road" => Command::BuildRoad {
                a: d.get()?,
                b: d.get()?,
                kind: EdgeKind::from_code(d.u32()?)?,
                bend: None,
                raised: false,
            },
            "road2" => Command::BuildRoad {
                a: d.get()?,
                b: d.get()?,
                kind: EdgeKind::from_code(d.u32()?)?,
                bend: d.opt()?,
                raised: d.bool()?,
            },
            "building" => Command::PlaceBuilding {
                def: d.str()?,
                front: d.get()?,
                rot: d.u32()?,
            },
            "buildingat" => Command::PlaceBuildingAt {
                def: d.str()?,
                front: d.get()?,
                face_x: d.i64()?,
                face_y: d.i64()?,
            },
            "buildingfree" => Command::PlaceBuildingFree {
                def: d.str()?,
                front: d.get()?,
                face_x: d.i64()?,
                face_y: d.i64()?,
            },
            "zone" => Command::ZoneFrontage {
                a: d.get()?,
                b: d.get()?,
                left: d.bool()?,
                kind: d.get()?,
            },
            "developplot" => Command::DevelopPlot {
                zone: d.u32()?,
                plot: d.u32()?,
            },
            "developzone" => Command::DevelopZone { zone: d.u32()? },
            "splitplot" => Command::SplitPlot {
                zone: d.u32()?,
                plot: d.u32()?,
                at_mm: d.i64()?,
            },
            "joinplots" => Command::JoinPlots {
                zone: d.u32()?,
                plot: d.u32()?,
                other: d.u32()?,
            },
            "project" => Command::StartProject { ask: d.get()? },
            "pauseproject" => Command::PauseProject {
                project: d.u32()?,
                on: d.bool()?,
                delegate: d.bool()?,
            },
            "cancelproject" => Command::CancelProject {
                project: d.u32()?,
                delegate: d.bool()?,
            },
            "zoneauto" => Command::SetZoneAuto {
                zone: d.u32()?,
                on: d.bool()?,
            },
            "unzone" => Command::Unzone { zone: d.u32()? },
            "namestreet" => Command::NameStreet {
                road: d.get()?,
                name: d.str()?,
            },
            "floorraise" => Command::SetFloorRaise {
                building: d.get()?,
                mm: d.i64()?,
            },
            "paint" => Command::PaintBuilding {
                building: d.get()?,
                part: d.get()?,
                colour: d.u32()?,
                force: d.bool()?,
            },
            "protect" => Command::ProtectBuilding {
                building: d.get()?,
                on: d.bool()?,
            },
            "unroad" => Command::RemoveRoad { road: d.get()? },
            "demolish" => Command::Demolish { building: d.get()? },
            "clear" => Command::ClearArea {
                a: d.get()?,
                b: d.get()?,
                pick: d.u32()?,
            },
            "prop" => Command::PlaceProp {
                kind: d.u32()?,
                at: d.get()?,
                face_x: d.get()?,
                face_y: d.get()?,
            },
            "moveprop" => Command::MoveProp {
                prop: d.u32()?,
                at: d.get()?,
                face_x: d.get()?,
                face_y: d.get()?,
            },
            "unprop" => Command::RemoveProp { prop: d.u32()? },
            "propline" => Command::PropLine {
                kind: d.u32()?,
                a: d.get()?,
                b: d.get()?,
                bend: d.get()?,
                spacing_mm: d.get()?,
            },
            "finishnow" => Command::FinishProject { project: d.u32()? },
            "hoggap" => Command::HedgehogGap {
                prop: d.u32()?,
                on: d.get()?,
            },
            "gardenfence" => Command::FenceGardens {
                zone: d.u32()?,
                gaps: d.get()?,
            },
            "module" => Command::AddModule { building: d.get()? },
            "unmodule" => Command::RemoveModule { building: d.get()? },
            "groundpaint" => Command::PaintGround {
                mat: d.u32()?,
                a: d.get()?,
                b: d.get()?,
                width_mm: d.get()?,
                boxed: d.get()?,
            },
            "roaddesign" => Command::DesignRoad {
                road: d.get()?,
                section: d.get()?,
            },
            "replace" => Command::ReplaceBuildings {
                from: d.str()?,
                to: d.str()?,
                a: d.get()?,
                b: d.get()?,
            },
            "sign" => Command::SetApproachSign {
                approach: d.get()?,
                sign: d.get()?,
            },
            "xing" => Command::SetCrossing {
                crossing: d.get()?,
                kind: d.get()?,
            },
            "jreset" => Command::ResetJunction { junction: d.get()? },
            "jlights" => Command::SetJunctionLights {
                junction: d.get()?,
                on: d.bool()?,
            },
            "turn" => Command::SetTurnAllowed {
                movement: d.get()?,
                allowed: d.bool()?,
            },
            "jplan" => Command::SetSignalPlan {
                junction: d.get()?,
                min_green: d.u32()?,
                max_green: d.u32()?,
            },
            "jedit" => Command::EditJunction { plan: d.get()? },
            "castle" => Command::BuildCastle { design: d.get()? },
            "castlepiece" => Command::AddCastlePiece {
                castle: d.u32()?,
                piece: d.get()?,
            },
            "ruin" => Command::FoundRuin { at: d.get()? },
            "restore" => Command::RestoreCastle { plan: d.get()? },
            "reopen" => Command::ReopenCastle {
                castle: d.u32()?,
                opening: d.get()?,
                admission_p: d.i64()?,
            },
            "settlement" => Command::SetSettlement {
                enabled: d.bool()?,
                max_households: d.u32()?,
            },
            "invite" => Command::InviteHousehold {
                home: d.get()?,
                surname: d.get()?,
                members: d.get()?,
                kin: d.get()?,
            },
            "works" => Command::ScheduleWorks {
                edge: d.get()?,
                minutes: d.u32()?,
                label: d.str()?,
            },
            "districts" => Command::SetDistricts { metres: d.u32()? },
            "healthcare" => Command::SetHealthcare { on: d.bool()? },
            "harm" => Command::SetHarm { on: d.bool()? },
            "lapses" => Command::SetLapses {
                per_million: d.u32()?,
            },
            "weather" => Command::SetWeather { on: d.bool()? },
            "wxhold" => Command::HoldWeather { sky: d.get()? },
            "land" => Command::ShapeLand {
                from: d.get()?,
                to: d.get()?,
                relief_m: d.u32()?,
            },
            "ground" => Command::ShapeGround {
                kind: d.get()?,
                at: d.get()?,
                radius_m: d.u32()?,
                amount_mm: d.u32()?,
            },
            "brook" => Command::AddBrook {
                name: d.get()?,
                points: d.get()?,
                width_mm: d.u32()?,
                bank_mm: d.u32()?,
                meadow_mm: d.u32()?,
                catchment_ha: d.u32()?,
                fall_mm_per_km: d.u32()?,
            },
            "floodharm" => Command::SetFloodHarm { on: d.bool()? },
            "field" => Command::AddField {
                name: d.get()?,
                corners: d.get()?,
                farm: d.get()?,
            },
            "fielduse" => Command::SetFieldUse {
                field: d.u32()?,
                pasture: d.bool()?,
            },
            "buyflock" => Command::BuyFlock {
                farm: d.get()?,
                ewes: d.u32()?,
            },
            "moveflock" => Command::MoveFlock {
                farm: d.get()?,
                to: d.u32()?,
            },
            "publicworks" => Command::SetPublicWorks {
                mode: d.get()?,
                grant_p: d.i64()?,
            },
            "regional" => Command::SetRegionalEconomy { on: d.bool()? },
            "funerals" => Command::SetFunerals { on: d.bool()? },
            "condition" => Command::SetBuildingCondition {
                on: d.bool()?,
                parish_repairs: d.bool()?,
            },
            "defence" => Command::BuildFloodDefence {
                kind: d.get()?,
                points: d.get()?,
                crest_mm: d.u32()?,
            },
            "rmdefence" => Command::RemoveFloodDefence { defence: d.u32()? },
            "floodguards" => Command::FitFloodGuards { building: d.get()? },
            "winter" => Command::SetWinterRoads { on: d.bool()? },
            "grit" => Command::GritRoad {
                road: d.get()?,
                on: d.bool()?,
            },
            "roadhold" => Command::HoldRoads { surface: d.get()? },
            "found" => Command::FoundVillage {
                name: d.get()?,
                centre: d.get()?,
                own_council: d.bool()?,
            },
            "rename" => Command::RenameVillage {
                village: d.get()?,
                name: d.get()?,
            },
            "metroname" => Command::NameConurbation {
                conurbation: d.get()?,
                name: d.get()?,
            },
            "plan" => Command::PlanWork {
                group: d.u32()?,
                phase: d.u32()?,
                work: Box::new(d.get()?),
            },
            "reserve" => Command::Reserve {
                kind: d.get()?,
                name: d.get()?,
                area: d.get()?,
            },
            "unreserve" => Command::LiftReserve { reserve: d.u32()? },
            "planedit" => Command::EditPlan { edit: d.get()? },
            "buildphase" => Command::BuildPhase { phase: d.u32()? },
            "phaseday" => Command::SchedulePhase {
                phase: d.u32()?,
                day: d.u64()?,
            },
            "event" => Command::ScheduleEvent {
                kind: d.get()?,
                name: d.get()?,
                venue: d.get()?,
                wet_venue: d.get()?,
                day: d.u64()?,
                weekly: d.bool()?,
                starts: d.u64()?,
                ends: d.u64()?,
                admission_p: d.get()?,
                capacity: d.u32()?,
            },
            "cancelevent" => Command::CancelEvent {
                listing: d.u32()?,
                day: d.u64()?,
            },
            "shareschool" => Command::ShareSchool {
                school: d.get()?,
                partner: d.get()?,
                seats: d.get()?,
                charge_p: d.get()?,
            },
            "expand" => Command::ProposeSchoolExpansion {
                school: d.get()?,
                seats: d.get()?,
                partner: d.get()?,
                partner_seats: d.get()?,
            },
            "decide" => Command::DecideSchoolExpansion {
                expansion: d.get()?,
                approve: d.bool()?,
            },
            "fires" => Command::SetFires { on: d.bool()? },
            "sharestation" => Command::ShareStation {
                station: d.get()?,
                partner: d.get()?,
                share_pct: d.get()?,
            },
            "medical" => Command::SetMedical { on: d.bool()? },
            "cfr" => Command::SetFirstResponders {
                village: d.get()?,
                on: d.bool()?,
            },
            "sharecfr" => Command::ShareResponders {
                village: d.get()?,
                partner: d.get()?,
                share_pct: d.get()?,
            },
            "railway" => Command::BuildRailway {
                to: d.get()?,
                bend: d.get()?,
                raised: d.bool()?,
            },
            "disrupt" => Command::DisruptTrain {
                leaves: d.u64()?,
                cancel: d.bool()?,
            },
            "line" => Command::BuildLine {
                mode: d.get()?,
                name: d.str()?,
                stops: d.get()?,
            },
            "suspendline" => Command::SuspendLine {
                line: d.u32()?,
                minutes: d.u32()?,
            },
            "grants" => Command::SetGrants { on: d.bool()? },
            "tenure" => Command::SetTenure { on: d.bool()? },
            "councilhomes" => Command::BuyCouncilHomes { building: d.get()? },
            "gateways" => Command::SetGateways { on: d.bool()? },
            "shutroad" => Command::ShutCountyRoad { hours: d.u32()? },
            "visitors" => Command::SetVisitors { on: d.bool()? },
            "utilities" => Command::SetUtilities { on: d.bool()? },
            "breakmain" => Command::BreakMain {
                utility: d.get()?,
                edge: d.get()?,
            },
            "watch" => Command::Watch { resident: d.get()? },
            "unwatch" => Command::Unwatch { resident: d.get()? },
            "usepack" => Command::UsePack { text: d.get()? },
            "droppack" => Command::DropPack { pack: d.get()? },
            "wildlife" => Command::SetWildlife { on: d.bool()? },
            "nameanimal" => Command::NameAnimal {
                animal: d.get()?,
                name: d.get()?,
            },
            "trackanimal" => Command::TrackAnimal {
                animal: d.get()?,
                on: d.bool()?,
            },
            "forgetanimal" => Command::ForgetAnimal { animal: d.get()? },
            "wildnotes" => Command::SetWildNotes { on: d.bool()? },
            "housingsupport" => Command::SetHousingSupport { on: d.bool()? },
            "rentrule" => Command::SetRentRule {
                village: d.get()?,
                affordable: d.bool()?,
            },
            "prevention" => Command::SetPrevention {
                village: d.get()?,
                on: d.bool()?,
            },
            "delegate" => Command::SetDelegate {
                village: d.get()?,
                on: d.bool()?,
                assignment: d.get()?,
            },
            "delegatedefaults" => Command::SetDelegateDefaults {
                assignment: d.get()?,
            },
            "delegaterequest" => Command::DecideDelegateRequest {
                request: d.u32()?,
                approve: d.bool()?,
            },
            "calendar" => Command::SetCalendar {
                start_year: d.get()?,
                mode: d.get()?,
            },
            "unlocks" => Command::SetUnlocks { mode: d.get()? },
            "buildspeed" => Command::SetBuildSpeed { speed: d.get()? },
            t => return Err(DecodeError(format!("bad command `{t}`"))),
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JournalEntry {
    pub id: CommandId,
    pub tick: Tick,
    pub command: Command,
    pub accepted: bool,
    pub message: String,
}
ec_sim_core::persist_struct!(JournalEntry {
    id,
    tick,
    command,
    accepted,
    message
});

#[derive(Clone, Debug)]
pub struct World {
    pub seed: u64,
    pub tick: Tick,
    pub motion: MotionAuthority,
    pub graph: Graph,
    pub buildings: Vec<Building>,
    /// Catalogue definition each building was placed from, by building index.
    pub building_defs: Vec<String>,
    pub units: Vec<Unit>,
    pub accesses: Vec<AccessPoint>,
    pub places: Vec<Place>,
    pub shops: Vec<Shop>,
    pub households: Vec<Household>,
    pub residents: Vec<Resident>,
    pub jobs: Vec<Job>,
    pub carts: Vec<Cart>,
    pub payloads: Vec<Payload>,
    pub shipments: Vec<Shipment>,
    pub repairs: Vec<Repair>,
    pub depot_stock: i64,
    pub ledger: Vec<LedgerEntry>,
    pub journal: Vec<JournalEntry>,
    /// Pending events keyed by (due tick, insertion sequence).
    pub events: BTreeMap<(Tick, u64), Event>,
    pub event_seq: u64,
    pub settlement: Settlement,
    /// Roads as the player drew them.
    pub roads: Vec<Road>,
    /// Junction, approach, movement and crossing records.
    pub junctions: Junctions,
    /// Businesses, orders, the parish and household budgets (SYS-09).
    pub finance: ec_sim_economy::finance::Finance,
    /// Births, partnerships, leaving home, deaths and the archive.
    pub life: ec_sim_folk::life::Lifecycle,
    /// Cars and work in the wider region (SYS-10). Off in the frozen fixture.
    pub transport: Transport,
    /// The county bus (SYS-10 part 2): runs once the village has a bus stop.
    pub bus: BusService,
    /// Cars and buses under junction control (SYS-10 part 2b).
    pub traffic: Traffic,
    /// People on foot at junction crossings. Empty until crossings matter.
    pub walkers: Walkers,
    /// Bodies in the road and contacts with vehicles (SYS-27). Empty until
    /// vehicles are on the roads.
    pub contact: Contact,
    /// Household dogs (SYS-08 basic animals).
    pub dogs: Vec<Dog>,
    /// Districts and who is in each (T-28). Off (no chunk) until a world
    /// asks for them.
    pub partitions: crate::partition::Partitions,
    /// GP surgeries, requests for appointments and visits (SYS-11). Off (no
    /// chunk) until a world turns it on.
    pub health: crate::health::Health,
    /// Injuries, 999 calls and the county's emergency vehicles (SYS-27
    /// COL-02/03). Off (no chunk) until a world turns harm on.
    pub emergency: crate::emergency::Emergency,
    /// Investigations, arrests and seized cars after collisions (SYS-27
    /// COL-04). Empty until the police attend one.
    pub police: crate::police::Police,
    /// Help from the next county (SYS-27 COL-03). Empty until asked.
    pub aid: crate::aid::Aid,
    /// Drivers who went round a collision (SYS-27 COL-03).
    pub detours: crate::detours::Detours,
    /// Drivers ignoring traffic controls, and what they went through
    /// (SYS-27 COL-04). Empty unless a fixture hook says so.
    pub controls: crate::controls::Controls,
    /// The weather, the ground and the seasons' daylight (SYS-13). Off (no
    /// chunk) until a world turns it on.
    pub weather: crate::weather::Weather,
    /// Brooks, their water and floods (SYS-13). None until a brook is
    /// added (no `water` chunk).
    pub water: crate::water::Water,
    /// Ways near the brooks (derived from the map; never saved).
    pub water_ways: Vec<crate::water::Exposure>,
    /// Fields, their crops and the farm work (SYS-12). None until a field
    /// is drawn (no `farm` chunk).
    pub farm: crate::farm::Farms,
    /// Pastures and sheep (SYS-12). None until a field is put down to
    /// grass (no `sheep` chunk).
    pub sheep: crate::sheep::Sheepfold,
    /// Buildings flood water got into, and their repairs (SYS-13). None
    /// until water gets into one (no `damage` chunk).
    pub damage: crate::damage::Damage,
    /// Public works and what they cost the parish (SYS-09/SYS-16). Off (no
    /// `works` chunk) until a world turns it on.
    pub works: crate::works::Works,
    /// The regional economy (G1 decisions 5, 7, 9). Off (no `regional`
    /// chunk) until a world turns it on.
    pub regional: crate::regional::Regional,
    /// Funerals and graves (heritage, G1 decision 6). Off (no `funerals`
    /// chunk) until a world turns it on.
    pub funerals: crate::funerals::Funerals,
    /// The calendar: years, eras and money of the day (heritage part 2).
    /// Off (no `calendar` chunk) until a world sets one.
    pub calendar: crate::eras::Calendar,
    /// Building records: history, wear and upkeep (heritage, SYS-14).
    pub condition: crate::condition::Condition,
    /// Flood walls and banks, and flood guards (SYS-13 part 4). None (no
    /// `defences` chunk) until one is built.
    pub defences: crate::defences::Defences,
    /// Ice and snow on the roads, and the gritting route (SYS-13 part 5).
    /// Off (no `winter` chunk) until a world turns it on.
    pub winter: crate::winter::Winter,
    /// The villages and their councils (SYS-01). One village (no `region`
    /// chunk) until a second is founded.
    pub region: crate::region::Region,
    /// Schools shared between councils (T-08). None (no `shared` chunk)
    /// until an agreement or expansion.
    pub shared: crate::shared::Shared,
    /// Fires in homes and the fire service (Section 33).
    pub fires: crate::fire::Fires,
    /// Medical emergencies, the ambulance service and first responders
    /// (Section 34).
    pub medical: crate::medical::Medical,
    /// The railway and its trains (Section 35).
    pub rail: crate::rail::Rail,
    /// Government grants and their conditions (GP-040). Off, with none (no
    /// `grants` chunk), until a world turns them on.
    pub grants: crate::grants::Grants,
    /// Who owns the homes (GP-044 part 1). Off, with nothing recorded (no
    /// `tenure` chunk), until a world turns it on.
    pub tenure: crate::tenure::Tenure,
    /// The county road's contract (T-25 part 1). Off, with nothing
    /// recorded (no `gateway` chunk), until a world turns it on.
    pub gateway: crate::gateway::Gateway,
    /// Visitors from the towns (T-25 part 2). Off, with nothing recorded
    /// (no `visitors` chunk), until a world turns them on.
    pub visitors: crate::visitors::Visitors,
    /// Water, sewers, power, gas and broadband (T-22 G2 part 1). Off, with
    /// nothing recorded (no `utilities` chunk), until a world turns them on.
    pub utilities: crate::utilities::Utilities,
    /// Who is watched at full detail (T-16). Nobody, with nothing recorded
    /// (no `fidelity` chunk), until someone is.
    pub fidelity: crate::fidelity::Fidelity,
    /// Content packs in use (T-13). None, with nothing recorded (no
    /// `packs` chunk), until a pack is used.
    pub packs: crate::packs::Packs,
    /// Wild animals (T-34). None, with nothing recorded (no `wildlife`
    /// chunk), until a world turns them on.
    pub wildlife: crate::wildlife::Wildlife,
    /// The player's wildlife journal (its own `wildjournal` chunk).
    pub wild_journal: crate::wildlife::WildJournal,
    /// Benefits, possession and homelessness (Section 48). Off, with
    /// nothing recorded (no `housing` chunk), until a world turns it on.
    pub housing: crate::housing::Housing,
    /// Delegates who run councils (Section 49). None, with nothing
    /// recorded (no `delegation` chunk), until a world hands one over.
    pub delegation: crate::delegation::Delegation,
    /// Where buildings placed at any angle stand (SYS-03).
    pub placement: crate::placement::Placement,
    /// Plots zoned along streets, and raised floors (Section 51).
    pub zoning: crate::zoning::Zoning,
    /// Junctions edited as a whole, what needs a look after road edits, and
    /// what was seen before and after each edit (Section 53).
    pub jedits: crate::jedit::JEdits,
    /// Building works on lived-in houses, and divided or joined plots
    /// (Section 54).
    pub redevelop: crate::redevelop::Redevelop,
    /// Castles: built from pieces, or the map's ruin (Section 58).
    pub castles: crate::castle::Castles,
    /// Castles reopened to visitors, and their visitors (Section 59).
    pub landmarks: crate::landmark::Landmarks,
    /// Wet roads and puddles (Section 60).
    pub surface: crate::surface::Surface,
    /// Villages grown into one another (Section 66).
    pub conurbs: crate::conurbation::Conurbations,
    /// The masterplan and land kept (Section 67).
    pub masterplan: crate::masterplan::Masterplan,
    /// Markets and fêtes on the community calendar (Section 68).
    pub community: crate::calendar::Community,
    /// Everyday lapses on foot (Section 70).
    pub safety: crate::safety::Safety,
    /// The land's height (Section 73).
    pub terrain: crate::terrain::Terrain,
    /// Buildings painted, protected or built mirrored (Section 74).
    pub looks: crate::looks::Looks,
    /// Buildings demolished (Section 76).
    pub demolition: crate::demolition::Demolition,
    /// Water standing in hollows (Section 77).
    pub ponds: crate::ponds::Ponds,
    /// Streets with a designed cross-section (GP-002, Section 79).
    pub road_design: crate::road_design::RoadDesign,
    /// Props placed one at a time (GP-003, Section 80).
    pub props: crate::props::Props,
    /// Painted ground (Section 82).
    pub ground_paint: crate::ground_paint::GroundPaint,
    /// Modules built onto public buildings (Section 83).
    pub modules: crate::modules::Modules,
    /// Hedgehog gaps cut in fence panels (Section 85).
    pub hog_gaps: crate::hog_ways::HogGaps,
    /// Unlock setting and fictional choices (Section 92).
    pub unlocks: crate::unlocks::Unlocks,
    /// Construction speed (Section 93).
    pub speeds: crate::build_speed::Speeds,
    /// Carers for children whose family are in hospital (Section 100).
    pub carers: crate::carers::Carers,
    /// How the water sees the land (derived from the ground; never saved).
    pub lie: crate::ponds::Lie,
    /// Transient human-readable trace. Not part of saved state or the hash.
    pub trace: Vec<String>,
    pub trace_enabled: bool,
    /// Transient count of rejected or duplicate motion confirmations.
    pub rejected_motion: u64,
    /// Transient cache: walking component of every graph node. Cleared on
    /// every network change; never saved or hashed.
    pub(crate) walk_comp: std::sync::OnceLock<std::sync::Arc<Vec<u32>>>,
    /// The same over every way built, closed or not (Section 33).
    pub(crate) walk_comp_built: std::sync::OnceLock<std::sync::Arc<Vec<u32>>>,
    /// Transient cache of found walking routes, cleared on every network
    /// change; never saved or hashed. A route is a pure function of the
    /// network, so a hit returns exactly what a fresh search would.
    pub(crate) walk_routes: BTreeMap<(NodeId, NodeId), ec_sim_core::Route>,
    /// Transient cache of where each walk crosses roads (kerbs), by route.
    /// Cleared whenever the roads or junctions may change (every command,
    /// every junction refresh); never saved or hashed. A layout is a pure
    /// function of the route, the roads and the junctions, so a hit returns
    /// exactly what laying the walk out again would (checked in debug
    /// builds).
    /// Transient index: dog ids by household. Reset whenever a dog joins;
    /// never saved or hashed.
    pub(crate) dog_index: std::sync::OnceLock<std::sync::Arc<BTreeMap<HouseholdId, Vec<DogId>>>>,
    pub(crate) walk_kerb_cache:
        BTreeMap<(NodeId, Vec<EdgeId>), Vec<ec_sim_logistics::walkers::Kerb>>,
    /// Transient index: place ids by kind. Cleared on every network change.
    pub(crate) places_by_kind: std::sync::OnceLock<std::sync::Arc<Vec<Vec<PlaceId>>>>,
    /// Transient: the utility networks as built. Cleared on every network
    /// change.
    pub(crate) utility_net: std::sync::OnceLock<std::sync::Arc<crate::utilities::Network>>,
    /// Transient: pupils on each school's roll, kept in step with
    /// `Resident::school`; rebuilt from residents when absent.
    pub(crate) school_roll: Option<BTreeMap<PlaceId, u32>>,
    /// Transient index: job ids by workplace. Cleared on every network change
    /// (jobs only appear when buildings are placed).
    pub(crate) jobs_at: std::sync::OnceLock<std::sync::Arc<BTreeMap<PlaceId, Vec<JobId>>>>,
    /// Transient: the bus timetable's shape (stops in calling order and their
    /// times after leaving the towns). Cleared on every network change.
    pub(crate) bus_times: std::sync::OnceLock<std::sync::Arc<crate::bus::BusTimes>>,
    /// Transient: the railway laid out and its timetable's shape. Cleared
    /// on every network change and when the line is extended.
    pub(crate) rail_times: std::sync::OnceLock<std::sync::Arc<crate::rail::RailTimes>>,
    /// Metro and tram lines, their trains and trams, and those using them
    /// (Section 46). Nothing recorded (no `lines` chunk) until one is built.
    pub lines: crate::lines::Lines,
    /// Transient: the lines laid out, walks to their stops and the
    /// interchanges. Cleared on every network change and when a line is
    /// built.
    pub(crate) lines_cache: std::sync::OnceLock<std::sync::Arc<crate::lines::LinesCache>>,
    /// Transient: the ground in 20 m squares for the wild animals, worked
    /// out again whenever the map has changed.
    pub(crate) wild_ground: std::sync::OnceLock<std::sync::Arc<crate::wildlife::Ground>>,
    /// Transient: when set, `step` times its work by kind (T-15 scale
    /// report). Never saved or hashed; changes nothing the world does.
    pub profile: Option<Box<crate::scale::Profile>>,
    /// Transient index: the latest contact incident of each (vehicle,
    /// body) pair, kept in step with `contact.incidents`; built from them
    /// when absent (after a load).
    pub(crate) incident_of_pair: Option<
        BTreeMap<
            (
                ec_sim_logistics::traffic::MoverId,
                ec_sim_logistics::contact::Actor,
            ),
            usize,
        >,
    >,
}

/// Which graph nodes can be reached on foot from one place. Index it by
/// node index like a `Vec<bool>`.
#[derive(Clone, Debug)]
pub struct Reach {
    comp: std::sync::Arc<Vec<u32>>,
    mine: u32,
}

impl Reach {
    pub(crate) fn new(comp: std::sync::Arc<Vec<u32>>, from: NodeId) -> Reach {
        let mine = comp[from.index()];
        Reach { comp, mine }
    }
}

impl std::ops::Index<usize> for Reach {
    type Output = bool;
    fn index(&self, node: usize) -> &bool {
        if self.comp[node] == self.mine {
            &true
        } else {
            &false
        }
    }
}

impl World {
    pub fn schedule(&mut self, at: Tick, ev: Event) {
        let at = at.max(self.tick);
        self.event_seq += 1;
        self.events.insert((at, self.event_seq), ev);
    }

    pub fn log(&mut self, msg: impl Into<String>) {
        if self.trace_enabled {
            let line = format!("{} {}", ec_sim_core::time::fmt_tick(self.tick), msg.into());
            self.trace.push(line);
        }
    }

    pub fn transfer(
        &mut self,
        ledger: Ledger,
        from: Account,
        to: Account,
        amount: i64,
        reason: &str,
        reference: Option<ShipmentId>,
    ) {
        self.ledger.push(LedgerEntry {
            tick: self.tick,
            ledger,
            from,
            to,
            amount,
            reason: reason.to_string(),
            reference,
        });
    }

    /// Advance exactly one tick: process every event due at the current tick in
    /// insertion order, then move the clock forward.
    pub fn step(&mut self) {
        if self.profile.is_some() {
            return self.step_profiled();
        }
        // Bodies moved since the last events: check them for contact first,
        // and bring the districts up to date.
        self.contact_sweep(self.tick);
        self.partition_sweep(self.tick);
        loop {
            let key = match self.events.keys().next() {
                Some(&k) if k.0 <= self.tick => k,
                _ => break,
            };
            let ev = self.events.remove(&key).unwrap();
            self.handle(ev);
        }
        self.tick += 1;
        // And up to the new tick, as running to it would.
        self.contact_sweep(self.tick);
        self.partition_sweep(self.tick);
    }

    /// As `step`, timing each part by kind into `profile`.
    fn step_profiled(&mut self) {
        self.contact_sweep_timed(self.tick);
        self.partition_sweep_timed(self.tick);
        loop {
            let key = match self.events.keys().next() {
                Some(&k) if k.0 <= self.tick => k,
                _ => break,
            };
            let ev = self.events.remove(&key).unwrap();
            let name = ev.name();
            let t = std::time::Instant::now();
            self.handle(ev);
            let ns = t.elapsed().as_nanos();
            if let Some(p) = self.profile.as_mut() {
                p.add(name, ns);
            }
        }
        self.tick += 1;
        self.contact_sweep_timed(self.tick);
        self.partition_sweep_timed(self.tick);
    }

    /// Step until (but not including) `target` tick.
    pub fn run_until(&mut self, target: Tick) {
        while self.tick < target {
            // Fast-forward over empty ticks; results are identical to stepping.
            // With harm on and someone in the road near a vehicle, a tick at
            // a time: an impact sets things off at the end of its own tick.
            let next = match self.events.keys().next() {
                Some(&(t, _)) if t > self.tick => t.min(target),
                None => target,
                _ => {
                    self.step();
                    continue;
                }
            };
            if self.harm_watch() {
                self.tick += 1;
                self.contact_sweep_timed(self.tick);
            } else {
                self.tick = next;
            }
        }
        self.contact_sweep_timed(target);
        self.partition_sweep_timed(target);
    }

    /// `contact_sweep`, timed into `profile` when profiling.
    fn contact_sweep_timed(&mut self, at: Tick) {
        if self.profile.is_none() {
            return self.contact_sweep(at);
        }
        let t = std::time::Instant::now();
        self.contact_sweep(at);
        let ns = t.elapsed().as_nanos();
        if let Some(p) = self.profile.as_mut() {
            p.add("contact sweep", ns);
        }
    }

    /// `partition_sweep`, timed into `profile` when profiling.
    fn partition_sweep_timed(&mut self, at: Tick) {
        if self.profile.is_none() {
            return self.partition_sweep(at);
        }
        let t = std::time::Instant::now();
        self.partition_sweep(at);
        let ns = t.elapsed().as_nanos();
        if let Some(p) = self.profile.as_mut() {
            p.add("district sweep", ns);
        }
    }

    fn handle(&mut self, ev: Event) {
        match ev {
            Event::PlanDay { day } => self.plan_day(day),
            Event::PlanHousehold { household, day } => self.on_plan_household(household, day),
            Event::Replan { household } => self.on_replan(household),
            Event::Depart {
                resident,
                stamp,
                idx,
            } => self.on_depart(resident, stamp, idx),
            Event::Arrive { resident, seq } => self.on_arrive(resident, seq),
            Event::ShipmentDue { shipment } => self.try_dispatch(shipment),
            Event::MotionDone {
                shipment,
                phase,
                attempt,
            } => {
                let _ = self.complete_motion_step(shipment, phase, attempt, "stand-in");
            }
            Event::CartNode { cart, seq } => self.on_cart_node(cart, seq),
            Event::RepairStart { repair } => self.on_repair_start(repair),
            Event::RepairEnd { repair } => self.on_repair_end(repair),
            Event::SettlementTick => self.on_settlement_tick(),
            Event::EconomyDay { day } => self.on_economy_day(day),
            Event::Payday { day } => self.on_payday(day),
            Event::ConsignmentDue { order } => self.on_consignment_due(order),
            Event::LifeDay { day } => self.on_life_day(day),
            Event::LifeHomes { day } => self.on_life_homes(day),
            Event::BusLeave { day, hour } => self.on_bus_leave(day, hour),
            Event::BusStep { run, step } => self.on_bus_step(run, step),
            Event::BusWait { resident, since } => self.on_bus_wait(resident, since),
            Event::TrafficStep { mover, step } => self.on_traffic_step(mover, step),
            Event::LightsStep { junction, step } => self.on_lights_step(junction, step),
            Event::WalkStep { resident, step } => self.on_walk_step(resident, step),
            Event::PelicanStep { junction, step } => self.on_pelican_step(junction, step),
            Event::GpList { day } => self.on_gp_list(day),
            Event::Consult { request } => self.on_consult(request),
            Event::Funeral { id } => self.on_funeral(id),
            Event::Upkeep { day } => self.on_upkeep(day),
            Event::RoadOpen { at } => self.on_road_open(at),
            Event::GrainCollect { at } => self.on_grain_collect(at),
            Event::VisitorsDraw { at } => self.on_visitors_draw(at),
            Event::UtilityDraw { day } => self.on_utility_draw(day),
            Event::UtilityMorning { day } => self.on_utility_morning(day),
            Event::UtilityBreak { utility, edge } => self.on_utility_break(utility, edge),
            Event::UtilityStep { fault, step } => self.on_utility_step(fault, step),
            Event::VisitStep { visit, step } => self.on_visit_step(visit, step),
            Event::WildDay { day } => self.on_wild_day(day),
            Event::ZoneDay { day } => self.on_zone_day(day),
            Event::MasterplanDay { day } => self.on_plan_day(day),
            Event::CalendarDay { day } => self.on_calendar_day(day),
            Event::CalendarStep {
                listing,
                day,
                stage,
            } => self.on_calendar_step(listing, day, stage),
            Event::StallStep { stall, step } => self.on_stall_step(stall, step),
            Event::ProjectDay { day } => self.on_project_day(day),
            Event::CastleDay { day } => self.on_castle_day(day),
            Event::LandmarkDraw { at } => self.on_landmark_draw(at),
            Event::LandmarkStep { visit, step } => self.on_landmark_step(visit, step),
            Event::FireStart { place } => self.on_fire_start(place),
            Event::FireStep { fire, step } => self.on_fire_step(fire, step),
            Event::FireDraw { day } => self.on_fire_draw(day),
            Event::MedicalStart { resident } => self.on_medical_start(resident),
            Event::MedicalStep { call, step } => self.on_call_step(call, step),
            Event::MedicalDraw { day } => self.on_medical_draw(day),
            Event::TrainLeave { leaves } => self.on_train_leave(leaves),
            Event::TrainStep { run, step } => self.on_train_step(run, step),
            Event::RailWait { resident, since } => self.on_rail_wait(resident, since),
            Event::LineLeave { line, dir, leaves } => self.on_line_leave(line, dir, leaves),
            Event::LineStep { run, step } => self.on_line_step(run, step),
            Event::LineWait { resident, since } => self.on_line_wait(resident, since),
            Event::LineResume { line, at } => self.on_line_resume(line, at),
            Event::CaseStep { case, step } => self.on_case_step(case, step),
            Event::ResponderStep { unit, step } => self.on_responder_step(unit, step),
            Event::WeatherStep { step } => self.on_weather_step(step),
            Event::WaterStep { step } => self.on_water_step(step),
            Event::FarmStep { step } => self.on_farm_step(step),
        }
    }

    /// Apply a command at the current tick boundary. Journaled whether or not it
    /// is accepted, so replays reproduce rejections too.
    pub fn submit(&mut self, command: Command) -> Result<String, String> {
        let id = CommandId(self.journal.len() as u32);
        let result = self.act(&command);
        let (accepted, message) = match &result {
            Ok(m) => (true, m.clone()),
            Err(m) => (false, m.clone()),
        };
        self.log(format!(
            "{id} {} -> {}",
            command_label(&command),
            if accepted { "accepted" } else { "rejected" }
        ));
        self.journal.push(JournalEntry {
            id,
            tick: self.tick,
            command,
            accepted,
            message,
        });
        result
    }

    /// Validate and apply a command, atomically: the player's (through
    /// `submit`, which journals it) or a delegate's (Section 49: run
    /// inside the simulation, so replays reproduce it without a journal
    /// entry).
    pub(crate) fn act(&mut self, command: &Command) -> Result<String, String> {
        // Drawing on the masterplan changes nothing on the map: no price,
        // no village, nothing grown (Section 67).
        if matches!(
            command,
            Command::PlanWork { .. }
                | Command::Reserve { .. }
                | Command::LiftReserve { .. }
                | Command::EditPlan { .. }
                | Command::SchedulePhase { .. }
                | Command::ScheduleEvent { .. }
                | Command::CancelEvent { .. }
        ) {
            return self.run_command(command);
        }
        // Nothing more is done to a demolished building (Section 76).
        let on_building = match command {
            Command::PaintBuilding { building, .. }
            | Command::ProtectBuilding { building, .. }
            | Command::FitFloodGuards { building }
            | Command::SetFloorRaise { building, .. }
            | Command::BuyCouncilHomes { building } => Some(*building),
            Command::StartProject { ask } => Some(ask.building),
            _ => None,
        };
        if let Some(b) = on_building.filter(|b| self.demolished(*b)) {
            return Err(format!("{} was demolished", self.buildings[b.index()].name));
        }
        // Any command may change roads or junctions.
        self.walk_kerb_cache.clear();
        // Public works are priced first and refused whole if the parish
        // cannot pay (G1 decision 3): then nothing is built and no money
        // moves.
        let quote = self.works_quote(command);
        // What it builds, asked before it runs (Section 92).
        let unlock_defs = self.unlock_defs(command);
        // Nothing is built before its time (heritage part 2, SYS-15).
        let refusal = self
            .era_refusal(command)
            .or_else(|| self.unlock_refusal(command))
            .or_else(|| self.reserve_refusal(command))
            .or_else(|| self.works_refusal(&quote));
        // What the conurbations' history gains, for the message (naming
        // says so itself, and so does each draft of a phase).
        let lens = match command {
            Command::NameConurbation { .. } | Command::BuildPhase { .. } => None,
            _ => Some(self.conurb_log_lens()),
        };
        let result = match refusal {
            Some(why) => Err(why),
            None => self.run_command(command),
        };
        result.map(|m| {
            // The unlock peak, and fictional choices (Section 92).
            self.unlocks_after(unlock_defs);
            // New buildings and roads take their village before they are
            // paid for.
            self.region_catch_up();
            // Villages that have grown into one another (Section 66).
            self.conurb_catch_up();
            let grown = lens.map_or(String::new(), |l| self.conurb_news(&l));
            // Wild animals keep clear of new buildings.
            self.wild_after_build();
            let note = self.works_settle(command, quote);
            let held = match command {
                Command::ZoneFrontage { .. } => self.zone_held_note(),
                _ => String::new(),
            };
            m + &note + &grown + &held
        })
    }

    fn run_command(&mut self, command: &Command) -> Result<String, String> {
        match command {
            Command::PlaceTemporaryAccess { a, b } => self.cmd_place_temp_access(*a, *b),
            Command::RemoveTemporaryAccess { edge } => self.cmd_remove_temp_access(*edge),
            Command::CancelDeliveryAttempt { shipment } => self.cmd_cancel(*shipment),
            Command::RetryDelivery { shipment } => self.cmd_retry(*shipment),
            Command::ConfirmMotion {
                shipment,
                phase,
                attempt,
            } => {
                if self.motion != MotionAuthority::External {
                    Err("motion is driven by the deterministic stand-in; external confirmations are not mapped".into())
                } else {
                    self.complete_motion_step(*shipment, *phase, *attempt, "external")
                }
            }
            Command::BuildRoad {
                a,
                b,
                kind,
                bend,
                raised,
            } => self.cmd_build_road(*a, *b, *kind, *bend, *raised),
            Command::ZoneFrontage { a, b, left, kind } => {
                self.cmd_zone_frontage(*a, *b, *left, *kind)
            }
            Command::DevelopPlot { zone, plot } => self.cmd_develop_plot(*zone, *plot),
            Command::DevelopZone { zone } => self.cmd_develop_zone(*zone),
            Command::SplitPlot { zone, plot, at_mm } => self.cmd_split_plot(*zone, *plot, *at_mm),
            Command::JoinPlots { zone, plot, other } => self.cmd_join_plots(*zone, *plot, *other),
            Command::StartProject { ask } => self.cmd_start_project(ask),
            Command::PauseProject {
                project,
                on,
                delegate,
            } => self.cmd_pause_project(*project, *on, *delegate),
            Command::CancelProject { project, delegate } => {
                self.cmd_cancel_project(*project, *delegate)
            }
            Command::SetZoneAuto { zone, on } => self.cmd_zone_auto(*zone, *on),
            Command::Unzone { zone } => self.cmd_unzone(*zone),
            Command::NameStreet { road, name } => self.cmd_name_street(*road, name),
            Command::SetFloorRaise { building, mm } => self.cmd_floor_raise(*building, *mm),
            Command::PaintBuilding {
                building,
                part,
                colour,
                force,
            } => self.cmd_paint_building(*building, *part, *colour, *force),
            Command::ProtectBuilding { building, on } => self.cmd_protect(*building, *on),
            Command::Demolish { building } => self.cmd_demolish(*building),
            Command::ClearArea { a, b, pick } => self.cmd_clear_area(*a, *b, *pick),
            Command::ReplaceBuildings { from, to, a, b } => self.cmd_replace(from, to, *a, *b),
            Command::DesignRoad { road, section } => self.cmd_design_road(*road, *section),
            Command::PlaceProp {
                kind,
                at,
                face_x,
                face_y,
            } => self.cmd_place_prop(*kind, *at, *face_x, *face_y),
            Command::MoveProp {
                prop,
                at,
                face_x,
                face_y,
            } => self.cmd_move_prop(*prop, *at, *face_x, *face_y),
            Command::RemoveProp { prop } => self.cmd_remove_prop(*prop),
            Command::PropLine {
                kind,
                a,
                b,
                bend,
                spacing_mm,
            } => self.cmd_prop_line(*kind, *a, *b, *bend, *spacing_mm),
            Command::PaintGround {
                mat,
                a,
                b,
                width_mm,
                boxed,
            } => self.cmd_paint_ground(*mat, *a, *b, *width_mm, *boxed),
            Command::AddModule { building } => self.cmd_add_module(*building),
            Command::FinishProject { project } => self.cmd_finish_project(*project),
            Command::HedgehogGap { prop, on } => self.cmd_hog_gap(*prop, *on),
            Command::FenceGardens { zone, gaps } => self.cmd_fence_gardens(*zone, *gaps),
            Command::RemoveModule { building } => self.cmd_remove_module(*building),
            Command::PlaceBuilding { .. }
            | Command::PlaceBuildingAt { .. }
            | Command::PlaceBuildingFree { .. } => self.cmd_place_building(command),
            Command::RemoveRoad { road } => self.cmd_remove_road(*road),
            Command::SetApproachSign { approach, sign } => {
                let r = self.junctions.set_sign(*approach, *sign);
                if r.is_ok() {
                    let j = self.junctions.approach(*approach).junction;
                    self.jedit_touched(j, "a sign changed on its own");
                }
                r
            }
            Command::SetCrossing { crossing, kind } => {
                let r = self.junctions.set_crossing(*crossing, *kind);
                if r.is_ok() {
                    let j = self.junctions.crossings[crossing.index()].junction;
                    self.crossings_changed(j);
                    self.jedit_touched(j, "a crossing changed on its own");
                }
                r
            }
            Command::ResetJunction { junction } => {
                let r = self.junctions.reset(*junction);
                if r.is_ok() {
                    self.lights_off(*junction);
                    self.sync_turn_bans();
                    self.crossings_changed(*junction);
                    self.jedit_reset(*junction);
                }
                r
            }
            Command::EditJunction { plan } => self.cmd_edit_junction(plan),
            Command::BuildCastle { design } => self.cmd_build_castle(design),
            Command::AddCastlePiece { castle, piece } => self.cmd_add_castle_piece(*castle, piece),
            Command::FoundRuin { at } => self.cmd_found_ruin(*at),
            Command::RestoreCastle { plan } => self.cmd_restore_castle(plan),
            Command::ReopenCastle {
                castle,
                opening,
                admission_p,
            } => self.cmd_reopen_castle(*castle, *opening, *admission_p),
            Command::SetJunctionLights { junction, on } => {
                let r = self.cmd_set_lights(*junction, *on);
                if r.is_ok() {
                    self.crossings_changed(*junction);
                    self.jedit_touched(*junction, "the lights changed on their own");
                }
                r
            }
            Command::SetTurnAllowed { movement, allowed } => {
                let r = self.cmd_set_turn(*movement, *allowed);
                if r.is_ok() {
                    let j = self.junctions.movements[movement.index()].junction;
                    self.jedit_touched(j, "a turn changed on its own");
                }
                r
            }
            Command::SetSignalPlan {
                junction,
                min_green,
                max_green,
            } => {
                let r = self.cmd_set_plan(*junction, *min_green as Tick, *max_green as Tick);
                if r.is_ok() {
                    self.jedit_touched(*junction, "the signal plan changed on its own");
                }
                r
            }
            Command::SetSettlement {
                enabled,
                max_households,
            } => self.cmd_set_settlement(*enabled, *max_households),
            Command::InviteHousehold {
                home,
                surname,
                members,
                kin,
            } => {
                let (surname, members, kin) = (surname.clone(), members.clone(), *kin);
                self.cmd_invite_household(*home, &surname, &members, kin)
            }
            Command::ScheduleWorks {
                edge,
                minutes,
                label,
            } => {
                let label = label.clone();
                self.cmd_schedule_works(*edge, *minutes, &label)
            }
            Command::SetDistricts { metres } => self.cmd_set_districts(*metres),
            Command::SetHealthcare { on } => self.cmd_set_healthcare(*on),
            Command::SetHarm { on } => self.cmd_set_harm(*on),
            Command::SetLapses { per_million } => self.cmd_set_lapses(*per_million),
            Command::SetWeather { on } => self.cmd_set_weather(*on),
            Command::HoldWeather { sky } => self.cmd_hold_weather(*sky),
            Command::ShapeLand { from, to, relief_m } => self.cmd_shape_land(*from, *to, *relief_m),
            Command::ShapeGround {
                kind,
                at,
                radius_m,
                amount_mm,
            } => self.cmd_shape_ground(*kind, *at, *radius_m, *amount_mm),
            Command::AddBrook {
                name,
                points,
                width_mm,
                bank_mm,
                meadow_mm,
                catchment_ha,
                fall_mm_per_km,
            } => {
                let (name, points) = (name.clone(), points.clone());
                self.cmd_add_brook(
                    &name,
                    &points,
                    *width_mm,
                    *bank_mm,
                    *meadow_mm,
                    *catchment_ha,
                    *fall_mm_per_km,
                )
            }
            Command::SetFloodHarm { on } => self.cmd_set_flood_harm(*on),
            Command::AddField {
                name,
                corners,
                farm,
            } => {
                let (name, corners) = (name.clone(), corners.clone());
                self.cmd_add_field(&name, &corners, *farm)
            }
            Command::SetFieldUse { field, pasture } => self.cmd_set_field_use(*field, *pasture),
            Command::BuyFlock { farm, ewes } => self.cmd_buy_flock(*farm, *ewes),
            Command::MoveFlock { farm, to } => self.cmd_move_flock(*farm, *to),
            Command::SetPublicWorks { mode, grant_p } => self.cmd_set_public_works(*mode, *grant_p),
            Command::SetRegionalEconomy { on } => self.cmd_set_regional_economy(*on),
            Command::SetFunerals { on } => self.cmd_set_funerals(*on),
            Command::SetCalendar { start_year, mode } => self.cmd_set_calendar(*start_year, *mode),
            Command::SetUnlocks { mode } => self.cmd_set_unlocks(*mode),
            Command::SetBuildSpeed { speed } => self.cmd_set_build_speed(*speed),
            Command::SetBuildingCondition { on, parish_repairs } => {
                self.cmd_set_condition(*on, *parish_repairs)
            }
            Command::BuildFloodDefence {
                kind,
                points,
                crest_mm,
            } => {
                let points = points.clone();
                self.cmd_build_defence(*kind, &points, *crest_mm)
            }
            Command::RemoveFloodDefence { defence } => self.cmd_remove_defence(*defence),
            Command::FitFloodGuards { building } => self.cmd_fit_guards(*building),
            Command::SetWinterRoads { on } => self.cmd_set_winter_roads(*on),
            Command::GritRoad { road, on } => self.cmd_grit_road(*road, *on),
            Command::HoldRoads { surface } => self.cmd_hold_roads(*surface),
            Command::FoundVillage {
                name,
                centre,
                own_council,
            } => self.cmd_found_village(name, *centre, *own_council),
            Command::RenameVillage { village, name } => self.cmd_rename_village(*village, name),
            Command::PlanWork { group, phase, work } => self.cmd_plan_work(*group, *phase, work),
            Command::Reserve { kind, name, area } => self.cmd_reserve(*kind, name, area),
            Command::LiftReserve { reserve } => self.cmd_lift_reserve(*reserve),
            Command::EditPlan { edit } => self.cmd_edit_plan(edit),
            Command::BuildPhase { phase } => self.build_phase(*phase, false),
            Command::SchedulePhase { phase, day } => self.cmd_schedule_phase(*phase, *day),
            Command::ScheduleEvent {
                kind,
                name,
                venue,
                wet_venue,
                day,
                weekly,
                starts,
                ends,
                admission_p,
                capacity,
            } => self.cmd_schedule_event(
                *kind,
                name,
                *venue,
                *wet_venue,
                *day,
                *weekly,
                *starts,
                *ends,
                *admission_p,
                *capacity,
            ),
            Command::CancelEvent { listing, day } => self.cmd_cancel_event(*listing, *day),
            Command::NameConurbation { conurbation, name } => {
                self.cmd_name_conurbation(*conurbation, name)
            }
            Command::ShareSchool {
                school,
                partner,
                seats,
                charge_p,
            } => self.cmd_share_school(*school, *partner, *seats, *charge_p),
            Command::ProposeSchoolExpansion {
                school,
                seats,
                partner,
                partner_seats,
            } => self.cmd_propose_expansion(*school, *seats, *partner, *partner_seats),
            Command::DecideSchoolExpansion { expansion, approve } => {
                self.cmd_decide_expansion(*expansion, *approve)
            }
            Command::SetFires { on } => self.cmd_set_fires(*on),
            Command::ShareStation {
                station,
                partner,
                share_pct,
            } => self.cmd_share_station(*station, *partner, *share_pct),
            Command::SetMedical { on } => self.cmd_set_medical(*on),
            Command::SetFirstResponders { village, on } => {
                self.cmd_set_first_responders(*village, *on)
            }
            Command::ShareResponders {
                village,
                partner,
                share_pct,
            } => self.cmd_share_responders(*village, *partner, *share_pct),
            Command::BuildRailway { to, bend, raised } => {
                self.cmd_build_railway(*to, *bend, *raised)
            }
            Command::DisruptTrain { leaves, cancel } => self.cmd_disrupt_train(*leaves, *cancel),
            Command::BuildLine { mode, name, stops } => self.cmd_build_line(*mode, name, stops),
            Command::SuspendLine { line, minutes } => self.cmd_suspend_line(*line, *minutes),
            Command::SetGrants { on } => self.cmd_set_grants(*on),
            Command::SetTenure { on } => self.cmd_set_tenure(*on),
            Command::BuyCouncilHomes { building } => self.cmd_buy_council_homes(*building),
            Command::SetGateways { on } => self.cmd_set_gateways(*on),
            Command::ShutCountyRoad { hours } => self.cmd_shut_county_road(*hours),
            Command::SetVisitors { on } => self.cmd_set_visitors(*on),
            Command::SetUtilities { on } => self.cmd_set_utilities(*on),
            Command::BreakMain { utility, edge } => self.cmd_break_main(*utility, *edge),
            Command::Watch { resident } => self.cmd_watch(*resident),
            Command::Unwatch { resident } => self.cmd_unwatch(*resident),
            Command::UsePack { text } => self.cmd_use_pack(text),
            Command::DropPack { pack } => self.cmd_drop_pack(pack),
            Command::SetWildlife { on } => self.cmd_set_wildlife(*on),
            Command::NameAnimal { animal, name } => self.cmd_name_animal(*animal, name),
            Command::TrackAnimal { animal, on } => self.cmd_track_animal(*animal, *on),
            Command::ForgetAnimal { animal } => self.cmd_forget_animal(*animal),
            Command::SetWildNotes { on } => self.cmd_set_wild_notes(*on),
            Command::SetHousingSupport { on } => self.cmd_set_housing_support(*on),
            Command::SetRentRule {
                village,
                affordable,
            } => self.cmd_set_rent_rule(*village, *affordable),
            Command::SetPrevention { village, on } => self.cmd_set_prevention(*village, *on),
            Command::SetDelegate {
                village,
                on,
                assignment,
            } => self.cmd_set_delegate(*village, *on, *assignment),
            Command::SetDelegateDefaults { assignment } => {
                self.cmd_set_delegate_defaults(*assignment)
            }
            Command::DecideDelegateRequest { request, approve } => {
                self.cmd_decide_delegate_request(*request, *approve)
            }
        }
    }

    // ------------------------------------------------------------ persistence

    /// Loader for version 1 (single-stream) saves, kept for migration.
    pub(crate) fn load_v1(s: &str) -> Result<World, DecodeError> {
        let mut d = Dec::new(s);
        d.expect(SAVE_MAGIC)?;
        let v = d.u32()?;
        if v != 1 {
            return Err(DecodeError(format!("not a version 1 save: {v}")));
        }
        let seed = d.u64()?;
        let tick = d.u64()?;
        let motion = d.get()?;
        let depot_stock = d.i64()?;
        let event_seq = d.u64()?;
        let graph = d.get()?;
        macro_rules! section {
            ($n:literal) => {{
                d.expect($n)?;
                d.vec()?
            }};
        }
        let buildings = section!("buildings");
        let units = section!("units");
        let accesses = section!("accesses");
        let places = section!("places");
        let shops = section!("shops");
        let households = section!("households");
        let residents = section!("residents");
        let jobs = section!("jobs");
        let carts = section!("carts");
        let payloads = section!("payloads");
        let shipments = section!("shipments");
        let repairs = section!("repairs");
        let ledger = section!("ledger");
        let journal = section!("journal");
        d.expect("events")?;
        let n = d.u64()?;
        let mut events = BTreeMap::new();
        for _ in 0..n {
            let t = d.u64()?;
            let s = d.u64()?;
            let ev = d.get()?;
            events.insert((t, s), ev);
        }
        d.expect("end")?;
        let building_defs = vec!["ec.legacy".to_string(); buildings.len()];
        let mut w = World {
            seed,
            tick,
            motion,
            graph,
            buildings,
            building_defs,
            units,
            accesses,
            places,
            shops,
            households,
            residents,
            jobs,
            carts,
            payloads,
            shipments,
            repairs,
            depot_stock,
            ledger,
            journal,
            events,
            event_seq,
            settlement: Settlement::default(),
            roads: vec![],
            junctions: Junctions::default(),
            finance: Default::default(),
            life: Default::default(),
            transport: Default::default(),
            bus: Default::default(),
            traffic: Default::default(),
            walkers: Default::default(),
            contact: Default::default(),
            dogs: Vec::new(),
            partitions: Default::default(),
            health: Default::default(),
            emergency: Default::default(),
            police: Default::default(),
            aid: Default::default(),
            detours: Default::default(),
            controls: Default::default(),
            weather: Default::default(),
            water: Default::default(),
            water_ways: Vec::new(),
            farm: Default::default(),
            sheep: Default::default(),
            damage: Default::default(),
            works: Default::default(),
            regional: Default::default(),
            funerals: Default::default(),
            calendar: Default::default(),
            condition: Default::default(),
            defences: Default::default(),
            winter: Default::default(),
            region: Default::default(),
            shared: Default::default(),
            fires: Default::default(),
            medical: Default::default(),
            rail: Default::default(),
            grants: Default::default(),
            tenure: Default::default(),
            gateway: Default::default(),
            visitors: Default::default(),
            utilities: Default::default(),
            fidelity: Default::default(),
            packs: Default::default(),
            wildlife: Default::default(),
            wild_journal: Default::default(),
            housing: Default::default(),
            delegation: Default::default(),
            placement: Default::default(),
            zoning: Default::default(),
            jedits: Default::default(),
            redevelop: Default::default(),
            castles: Default::default(),
            landmarks: Default::default(),
            surface: Default::default(),
            conurbs: Default::default(),
            masterplan: Default::default(),
            community: Default::default(),
            safety: Default::default(),
            terrain: Default::default(),
            looks: Default::default(),
            demolition: Default::default(),
            ponds: Default::default(),
            road_design: Default::default(),
            props: Default::default(),
            ground_paint: Default::default(),
            modules: Default::default(),
            hog_gaps: Default::default(),
            unlocks: Default::default(),
            speeds: Default::default(),
            carers: Default::default(),
            lie: Default::default(),
            trace: Vec::new(),
            trace_enabled: false,
            rejected_motion: 0,
            walk_comp: Default::default(),
            walk_comp_built: Default::default(),
            walk_routes: Default::default(),
            walk_kerb_cache: Default::default(),
            dog_index: Default::default(),
            places_by_kind: Default::default(),
            utility_net: Default::default(),
            school_roll: None,
            jobs_at: Default::default(),
            bus_times: Default::default(),
            rail_times: Default::default(),
            lines: Default::default(),
            lines_cache: Default::default(),
            wild_ground: Default::default(),
            profile: None,
            incident_of_pair: None,
        };
        w.refresh_junctions();
        Ok(w)
    }

    /// Bring junction records in line with the network.
    pub fn refresh_junctions(&mut self) {
        self.walk_kerb_cache.clear();
        let mut j = std::mem::take(&mut self.junctions);
        j.refresh(&self.graph);
        self.junctions = j;
        self.sync_turn_bans();
    }

    /// Hash of the canonical save encoding. Equal hashes mean equal state.
    pub fn state_hash(&self) -> u64 {
        StateHasher::of(self.save_string().as_bytes())
    }

    // ------------------------------------------------------------ lookups

    pub fn place(&self, p: PlaceId) -> &Place {
        &self.places[p.index()]
    }
    pub fn shop(&self, s: ShopId) -> &Shop {
        &self.shops[s.index()]
    }
    pub fn access(&self, a: AccessId) -> &AccessPoint {
        &self.accesses[a.index()]
    }
    pub fn resident(&self, r: ResidentId) -> &Resident {
        &self.residents[r.index()]
    }
    pub fn shipment(&self, s: ShipmentId) -> &Shipment {
        &self.shipments[s.index()]
    }
    pub fn payload(&self, p: PayloadId) -> &Payload {
        &self.payloads[p.index()]
    }
    pub fn cart(&self, c: CartId) -> &Cart {
        &self.carts[c.index()]
    }
}

pub fn command_label(c: &Command) -> String {
    match c {
        Command::PlaceTemporaryAccess { a, b } => {
            format!("place temporary service access {a}..{b}")
        }
        Command::RemoveTemporaryAccess { edge } => {
            format!("remove temporary service access {edge}")
        }
        Command::CancelDeliveryAttempt { shipment } => {
            format!("cancel delivery attempt {shipment}")
        }
        Command::RetryDelivery { shipment } => format!("retry delivery {shipment}"),
        Command::ConfirmMotion {
            shipment,
            phase,
            attempt,
        } => {
            format!(
                "confirm motion {shipment} '{}' attempt {attempt}",
                phase.label()
            )
        }
        Command::BuildRoad {
            a,
            b,
            kind,
            bend,
            raised,
        } => format!(
            "build {}{}{} from ({:.1}, {:.1}) to ({:.1}, {:.1})",
            if *raised { "raised " } else { "" },
            if bend.is_some() { "curved " } else { "" },
            kind.label(),
            a.x as f64 / 1000.0,
            a.y as f64 / 1000.0,
            b.x as f64 / 1000.0,
            b.y as f64 / 1000.0
        ),
        Command::PlaceBuilding { def, front, rot } => format!(
            "place {def} at ({:.1}, {:.1}) turned {rot}",
            front.x as f64 / 1000.0,
            front.y as f64 / 1000.0
        ),
        Command::PlaceBuildingAt {
            def,
            front,
            face_x,
            face_y,
        } => format!(
            "place {def} at ({:.1}, {:.1}) facing ({face_x}, {face_y})",
            front.x as f64 / 1000.0,
            front.y as f64 / 1000.0
        ),
        Command::PlaceBuildingFree {
            def,
            front,
            face_x,
            face_y,
        } => format!(
            "place {def} freely at ({:.1}, {:.1}) facing ({face_x}, {face_y})",
            front.x as f64 / 1000.0,
            front.y as f64 / 1000.0
        ),
        Command::ZoneFrontage { a, b, left, kind } => format!(
            "zone {} along the street from ({:.1}, {:.1}) to ({:.1}, {:.1}), on its {}",
            crate::zoning::spec(*kind).name,
            a.x as f64 / 1000.0,
            a.y as f64 / 1000.0,
            b.x as f64 / 1000.0,
            b.y as f64 / 1000.0,
            if *left { "left" } else { "right" }
        ),
        Command::DevelopPlot { zone, plot } => format!("build plot {plot} of zone {zone}"),
        Command::DevelopZone { zone } => format!("build every free plot of zone {zone}"),
        Command::SplitPlot { zone, plot, at_mm } => format!(
            "divide plot {plot} of zone {zone} {:.1} m along its front",
            *at_mm as f64 / 1000.0
        ),
        Command::JoinPlots { zone, plot, other } => {
            format!("join plots {plot} and {other} of zone {zone}")
        }
        Command::StartProject { ask } => format!(
            "begin {} at {}{}",
            ask.work.label(),
            ask.building,
            if ask.delegate { " (the delegate)" } else { "" }
        ),
        Command::PauseProject {
            project,
            on,
            delegate,
        } => format!(
            "{} works {project}{}",
            if *on { "pause" } else { "resume" },
            if *delegate { " (the delegate)" } else { "" }
        ),
        Command::CancelProject { project, delegate } => format!(
            "cancel works {project}{}",
            if *delegate { " (the delegate)" } else { "" }
        ),
        Command::SetZoneAuto { zone, on: true } => {
            format!("let zone {zone} build as homes are wanted")
        }
        Command::SetZoneAuto { zone, on: false } => {
            format!("leave zone {zone} to be built by hand")
        }
        Command::Unzone { zone } => format!("unzone the free plots of zone {zone}"),
        Command::NameStreet { road, name } => format!("name street {road} {name}"),
        Command::SetFloorRaise { building, mm } => {
            format!("raise {building}'s ground floor to {mm} mm")
        }
        Command::PaintBuilding {
            building,
            part,
            colour,
            force,
        } => format!(
            "paint {building}'s {} {}{}",
            part.label(),
            crate::looks::COLOURS
                .get(*colour as usize)
                .map_or("?", |c| c.name),
            if *force {
                " (overriding its protection)"
            } else {
                ""
            }
        ),
        Command::ProtectBuilding { building, on: true } => format!("protect {building}"),
        Command::ProtectBuilding {
            building,
            on: false,
        } => {
            format!("lift the protection of {building}")
        }
        Command::RemoveRoad { road } => format!("remove road {road}"),
        Command::Demolish { building } => format!("demolish {building}"),
        Command::DesignRoad { road, section } => {
            format!("design road {road}: {}", section.describe())
        }
        Command::PlaceProp { kind, at, .. } => format!(
            "place a {} at ({:.1}, {:.1})",
            crate::props::KINDS
                .get(*kind as usize)
                .map_or("prop", |k| k.id),
            at.x as f64 / 1000.0,
            at.y as f64 / 1000.0
        ),
        Command::MoveProp { prop, at, .. } => format!(
            "move prop {} to ({:.1}, {:.1})",
            prop + 1,
            at.x as f64 / 1000.0,
            at.y as f64 / 1000.0
        ),
        Command::RemoveProp { prop } => format!("take away prop {}", prop + 1),
        Command::PropLine {
            kind,
            a,
            b,
            spacing_mm,
            ..
        } => format!(
            "a line of {}s every {:.1} m from ({:.1}, {:.1}) to ({:.1}, {:.1})",
            crate::props::KINDS
                .get(*kind as usize)
                .map_or("prop", |k| k.id),
            *spacing_mm as f64 / 1000.0,
            a.x as f64 / 1000.0,
            a.y as f64 / 1000.0,
            b.x as f64 / 1000.0,
            b.y as f64 / 1000.0
        ),
        Command::AddModule { building } => {
            format!("build a module behind building {}", building.0 + 1)
        }
        Command::FinishProject { project } => {
            format!("finish works {} at once", project + 1)
        }
        Command::HedgehogGap { prop, on: true } => {
            format!("cut a hedgehog gap in prop {}", prop + 1)
        }
        Command::HedgehogGap { prop, on: false } => {
            format!("fill in the hedgehog gap in prop {}", prop + 1)
        }
        Command::FenceGardens { zone, gaps } => format!(
            "fence the back gardens of frontage {}{}",
            zone + 1,
            if *gaps { " with hedgehog gaps" } else { "" }
        ),
        Command::RemoveModule { building } => {
            format!("take the last module off building {}", building.0 + 1)
        }
        Command::PaintGround {
            mat,
            a,
            b,
            width_mm,
            boxed,
        } => format!(
            "paint {} {} ({:.1}, {:.1}) to ({:.1}, {:.1}){}",
            crate::ground_paint::MATERIALS
                .get(*mat as usize)
                .map_or("ground", |m| m.id),
            if *boxed { "a box from" } else { "from" },
            a.x as f64 / 1000.0,
            a.y as f64 / 1000.0,
            b.x as f64 / 1000.0,
            b.y as f64 / 1000.0,
            if *boxed {
                String::new()
            } else {
                format!(", {:.1} m wide", *width_mm as f64 / 1000.0)
            }
        ),
        Command::ReplaceBuildings { from, to, a, b } => format!(
            "replace {from} with {to} from ({:.1}, {:.1}) to ({:.1}, {:.1})",
            a.x as f64 / 1000.0,
            a.y as f64 / 1000.0,
            b.x as f64 / 1000.0,
            b.y as f64 / 1000.0
        ),
        Command::ClearArea { a, b, pick } => format!(
            "clear {} from ({:.1}, {:.1}) to ({:.1}, {:.1})",
            crate::demolition::pick_label(*pick),
            a.x as f64 / 1000.0,
            a.y as f64 / 1000.0,
            b.x as f64 / 1000.0,
            b.y as f64 / 1000.0
        ),
        Command::SetApproachSign { approach, sign } => {
            format!("set {approach} to {}", sign.label())
        }
        Command::SetCrossing { crossing, kind } => format!("set {crossing} to {kind:?}"),
        Command::ResetJunction { junction } => format!("reset {junction}"),
        Command::SetTurnAllowed { movement, allowed } => {
            format!("{} {movement}", if *allowed { "allow" } else { "ban" })
        }
        Command::SetSignalPlan {
            junction,
            min_green,
            max_green,
        } => format!("signal plan at {junction}: green {min_green} to {max_green}s"),
        Command::EditJunction { plan } => format!("edit {}", plan.junction),
        Command::BuildCastle { design } => {
            format!("build {} ({} pieces)", design.name, design.pieces.len())
        }
        Command::AddCastlePiece { castle, piece } => {
            format!("add a {} to castle {castle}", piece.kind.label())
        }
        Command::FoundRuin { at } => format!(
            "put the ruined castle at ({:.1}, {:.1})",
            at.x as f64 / 1000.0,
            at.y as f64 / 1000.0
        ),
        Command::ReopenCastle {
            castle,
            opening,
            admission_p,
        } => format!(
            "reopen castle {castle} as {} at {}p",
            opening.label(),
            admission_p
        ),
        Command::RestoreCastle { plan } => format!(
            "restore castle {} ({} pieces worked{})",
            plan.castle,
            plan.jobs
                .iter()
                .filter(|j| j.work != crate::castle::Work::Leave)
                .count(),
            if plan.instant { ", at once" } else { "" }
        ),
        Command::SetJunctionLights { junction, on } => format!(
            "traffic lights {} at {junction}",
            if *on { "on" } else { "off" }
        ),
        Command::InviteHousehold {
            home,
            surname,
            members,
            ..
        } => format!(
            "invite the {surname} household ({} people) to {home}",
            members.len()
        ),
        Command::SetSettlement {
            enabled,
            max_households,
        } => {
            if *enabled {
                format!("welcome newcomers (up to {max_households} households)")
            } else {
                "stop newcomers".into()
            }
        }
        Command::ScheduleWorks {
            edge,
            minutes,
            label,
        } => format!("{label}: close {edge} for {minutes} minutes"),
        Command::SetDistricts { metres: 0 } => "no districts".into(),
        Command::SetDistricts { metres } => format!("districts {metres} m across"),
        Command::SetHealthcare { on: true } => "people see a GP".into(),
        Command::SetHealthcare { on: false } => "no GP visits".into(),
        Command::SetHarm { on: true } => "people and dogs can be hurt".into(),
        Command::SetHarm { on: false } => "nobody is hurt in collisions".into(),
        Command::SetLapses { per_million: 0 } => "people on foot always wait for a gap".into(),
        Command::SetLapses { per_million } => format!(
            "people on foot step out without looking at {} kerbs",
            crate::safety::odds(*per_million)
        ),
        Command::SetWeather { on: true } => "weather on".into(),
        Command::SetWeather { on: false } => "weather off".into(),
        Command::HoldWeather { sky: Some(s) } => format!("hold the sky: {}", s.label()),
        Command::HoldWeather { sky: None } => "let the weather carry on".into(),
        Command::AddBrook { name, .. } => format!("add {name}"),
        Command::ShapeLand { from, to, relief_m } => format!(
            "shape the land from ({}, {}) to ({}, {}) m, hills {relief_m} m",
            from.x / 1000,
            from.y / 1000,
            to.x / 1000,
            to.y / 1000
        ),
        Command::ShapeGround {
            kind,
            at,
            radius_m,
            amount_mm,
        } => format!(
            "{} the ground {radius_m} m around ({}, {}){}",
            kind.verb(),
            at.x / 1000,
            at.y / 1000,
            if kind.takes_amount() {
                format!(" by {:.2} m", *amount_mm as f64 / 1000.0)
            } else {
                String::new()
            }
        ),
        Command::SetFloodHarm { on: true } => "flood harm on".into(),
        Command::SetFloodHarm { on: false } => "flood harm off".into(),
        Command::AddField { name, .. } => format!("add field {name}"),
        Command::SetFieldUse {
            field,
            pasture: true,
        } => format!("put field {field} down to grass"),
        Command::SetFieldUse {
            field,
            pasture: false,
        } => format!("plough up field {field}"),
        Command::BuyFlock { ewes, .. } => format!("buy {ewes} ewes"),
        Command::MoveFlock { to, .. } => format!("move the flock to field {to}"),
        Command::SetPublicWorks { mode, .. } => format!("public works: {}", mode.label()),
        Command::SetRegionalEconomy { on: true } => "regional economy on".into(),
        Command::SetRegionalEconomy { on: false } => "regional economy off".into(),
        Command::SetFunerals { on: true } => "funerals on".into(),
        Command::SetFunerals { on: false } => "funerals off".into(),
        Command::SetCalendar { start_year, mode } => {
            format!("calendar from {start_year}, {}", mode.label())
        }
        Command::SetUnlocks { mode } => format!("unlocks: {}", mode.label()),
        Command::SetBuildSpeed { speed } => format!("building works: {}", speed.label()),
        Command::SetBuildingCondition { on: false, .. } => "building records off".into(),
        Command::SetBuildingCondition {
            on: true,
            parish_repairs: true,
        } => "building records on".into(),
        Command::SetBuildingCondition {
            on: true,
            parish_repairs: false,
        } => "building records on, the parish paying for no repairs".into(),
        Command::BuildFloodDefence { kind, crest_mm, .. } => {
            format!("build a {} {} mm high", kind.label(), crest_mm)
        }
        Command::RemoveFloodDefence { defence } => format!("take down flood defence {defence}"),
        Command::FitFloodGuards { building } => format!("fit flood guards to {building}"),
        Command::SetWinterRoads { on: true } => "winter roads on".into(),
        Command::SetWinterRoads { on: false } => "winter roads off".into(),
        Command::GritRoad { road, on: true } => format!("grit {road}"),
        Command::GritRoad { road, on: false } => format!("stop gritting {road}"),
        Command::HoldRoads { surface: Some(s) } => format!("hold the roads {}", s.label()),
        Command::HoldRoads { surface: None } => "let the roads follow the weather".into(),
        Command::FoundVillage {
            name,
            own_council: true,
            ..
        } => format!("found {name} with its own council"),
        Command::FoundVillage { name, .. } => format!("found {name}"),
        Command::RenameVillage { village, name } => format!("rename {village} {name}"),
        Command::PlanWork { phase, work, .. } => {
            format!("plan in phase {phase}: {}", command_label(work))
        }
        Command::Reserve { kind, name, .. } => format!("keep {name} as {}", kind.label()),
        Command::LiftReserve { reserve } => format!("lift kept land {reserve}"),
        Command::EditPlan { edit } => format!("plan edit: {edit:?}"),
        Command::BuildPhase { phase } => format!("build phase {phase} of the plan"),
        Command::SchedulePhase { phase, day: 0 } => format!("no day for phase {phase}"),
        Command::SchedulePhase { phase, day } => format!("build phase {phase} on day {day}"),
        Command::ScheduleEvent {
            kind, venue, day, ..
        } => format!("hold a {} at {venue} from day {day}", kind.label()),
        Command::CancelEvent { listing, day: 0 } => {
            format!("take listing {listing} off the calendar")
        }
        Command::CancelEvent { listing, day } => format!("call off listing {listing} on day {day}"),
        Command::NameConurbation { conurbation, name } if name.trim().is_empty() => {
            format!("take the name off conurbation {conurbation}")
        }
        Command::NameConurbation { conurbation, name } => {
            format!("name conurbation {conurbation} {name}")
        }
        Command::ShareSchool {
            school,
            partner,
            seats,
            ..
        } => format!("share {school} with {partner}: {seats} places"),
        Command::ProposeSchoolExpansion { school, seats, .. } => {
            format!("propose {seats} more places at {school}")
        }
        Command::DecideSchoolExpansion {
            expansion,
            approve: true,
        } => format!("agree expansion {expansion}"),
        Command::DecideSchoolExpansion { expansion, .. } => {
            format!("decline expansion {expansion}")
        }
        Command::SetFires { on: true } => "homes can catch fire".into(),
        Command::SetFires { on: false } => "no fires".into(),
        Command::ShareStation {
            station,
            partner,
            share_pct: 0,
        } => format!("end {station}'s cover of {partner}"),
        Command::ShareStation {
            station,
            partner,
            share_pct,
        } => format!("{station} covers {partner} for {share_pct}%"),
        Command::SetMedical { on: true } => "villagers can be taken ill".into(),
        Command::SetMedical { on: false } => "no medical emergencies".into(),
        Command::SetFirstResponders { village, on: true } => {
            format!("first responders for {village}")
        }
        Command::SetFirstResponders { village, .. } => {
            format!("wind up {village}'s first responders")
        }
        Command::ShareResponders {
            village,
            partner,
            share_pct: 0,
        } => format!("end {village}'s first responder cover of {partner}"),
        Command::ShareResponders {
            village,
            partner,
            share_pct,
        } => format!("{village}'s first responders cover {partner} for {share_pct}%"),
        Command::BuildRailway { to, raised, .. } => format!(
            "railway to ({:.1}, {:.1}) m{}",
            to.x as f64 / 1000.0,
            to.y as f64 / 1000.0,
            if *raised { " on a bridge" } else { "" }
        ),
        Command::DisruptTrain {
            leaves,
            cancel: true,
        } => {
            format!("cancel the {} train", ec_sim_core::time::fmt_clock(*leaves))
        }
        Command::DisruptTrain { leaves, .. } => format!(
            "run the {} train with one car",
            ec_sim_core::time::fmt_clock(*leaves)
        ),
        Command::BuildLine { mode, name, stops } => {
            format!("the {name} {} line, {} stops", mode.word(), stops.len())
        }
        Command::SuspendLine { line, minutes: 0 } => format!("restart line {line}"),
        Command::SuspendLine { line, minutes } => {
            format!("suspend line {line} for {minutes} minutes")
        }
        Command::SetGrants { on: true } => "grants on".into(),
        Command::SetGrants { on: false } => "grants off".into(),
        Command::SetTenure { on: true } => "homes have owners".into(),
        Command::SetTenure { on: false } => "homes have no owners".into(),
        Command::BuyCouncilHomes { building } => format!("council buys the homes at {building}"),
        Command::SetGateways { on: true } => "the county road keeps its books".into(),
        Command::SetGateways { on: false } => "the county road keeps no books".into(),
        Command::ShutCountyRoad { hours: 0 } => "the county road reopens".into(),
        Command::ShutCountyRoad { hours } => format!("the county road is shut for {hours} hours"),
        Command::SetVisitors { on: true } => "visitors come from the towns".into(),
        Command::SetVisitors { on: false } => "no visitors come from the towns".into(),
        Command::SetUtilities { on: true } => "water, sewers, power, gas and broadband".into(),
        Command::SetUtilities { on: false } => "no utilities".into(),
        Command::BreakMain { utility, edge } => {
            format!("a {} on {edge}", utility.fault_name())
        }
        Command::Watch { resident } => format!("watch {resident}"),
        Command::Unwatch { resident } => format!("stop watching {resident}"),
        Command::UsePack { text } => format!(
            "use content pack {}",
            crate::packs::declared_id(text).unwrap_or_else(|| "(no id)".into())
        ),
        Command::DropPack { pack } => format!("stop using content pack {pack}"),
        Command::SetWildlife { on: true } => "wild animals on the map".into(),
        Command::SetWildlife { on: false } => "no wild animals".into(),
        Command::NameAnimal { animal, name } => format!("name {animal} {name}"),
        Command::TrackAnimal { animal, on: true } => format!("follow {animal}"),
        Command::TrackAnimal { animal, on: false } => format!("stop following {animal}"),
        Command::ForgetAnimal { animal } => format!("take {animal} out of the journal"),
        Command::SetWildNotes { on: true } => "wildlife notes on".into(),
        Command::SetWildNotes { on: false } => "wildlife notes off".into(),
        Command::SetHousingSupport { on: true } => "housing support on".into(),
        Command::SetHousingSupport { on: false } => "housing support off".into(),
        Command::SetRentRule {
            village,
            affordable: true,
        } => format!(
            "Affordable Rent on new council lets in village {}",
            village.0
        ),
        Command::SetRentRule {
            village,
            affordable: false,
        } => format!("social rent on new council lets in village {}", village.0),
        Command::SetPrevention { village, on: true } => {
            format!("homelessness prevention service in village {}", village.0)
        }
        Command::SetPrevention { village, on: false } => {
            format!("no prevention service in village {}", village.0)
        }
        Command::SetDelegate {
            village, on: true, ..
        } => format!("a delegate runs village {}'s council", village.0),
        Command::SetDelegate {
            village, on: false, ..
        } => format!("run village {}'s council yourself", village.0),
        Command::SetDelegateDefaults { .. } => "the region's delegate defaults".into(),
        Command::DecideDelegateRequest {
            request,
            approve: true,
        } => format!("approve delegate request {request}"),
        Command::DecideDelegateRequest {
            request,
            approve: false,
        } => format!("decline delegate request {request}"),
    }
}
